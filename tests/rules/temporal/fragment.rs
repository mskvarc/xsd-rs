//! The lexical fragments and their values.

use crate::expectations::{assert_canonical, assert_literals, assert_refused, read};
use std::ops::RangeInclusive;
use xsd_rs::{
    Datatype,
    XsdType,
    error::ErrorKind,
    temporal::{Date, DateTime, DateTimeStamp, GDay, GMonth, GMonthDay, GYear, Time, TimezoneOffset},
};

#[test]
fn tm_9_a_year_has_four_digits_or_more_and_no_plus() {
    assert_literals::<GYear>(&["0000", "-0001", "0044", "2002", "9999", "10000", "-12345", "99999999999999999999"]);
    assert_refused::<GYear>(&[
        ("", 0),
        ("-", 1),
        ("200", 3),
        ("-200", 4),
        ("02000", 4),
        ("-00000", 5),
        ("+2000", 0),
        ("--2000", 1),
        ("2O02", 1),
        (" 2002", 0),
    ]);
}

#[test]
fn tm_10_a_year_is_read_as_an_integer() {
    for (literal, year) in [
        ("0000", 0),
        ("-0000", 0),
        ("0044", 44),
        ("-0044", -44),
        ("12345", 12_345),
        ("-2147483648", -2_147_483_648),
    ] {
        assert_eq!(read::<GYear>(literal).year(), year, "{literal:?}");
    }
    assert!(read::<GYear>("-0000").identical(&read("0000")));
}

#[test]
fn tm_11_a_month_a_day_an_hour_and_a_minute_have_two_digits() {
    let two_digits = |numbers: RangeInclusive<u8>| numbers.map(|number| format!("{number:02}"));
    for (month, text) in (1..=12).zip(two_digits(1..=12)) {
        assert_eq!(read::<GMonth>(&format!("--{text}")).month(), month);
    }
    for (day, text) in (1..=31).zip(two_digits(1..=31)) {
        assert_eq!(read::<GDay>(&format!("---{text}")).day(), day);
    }
    for (hour, text) in (0..=23).zip(two_digits(0..=23)) {
        assert_eq!(read::<Time>(&format!("{text}:00:00")).hour(), hour);
    }
    for (minute, text) in (0..=59).zip(two_digits(0..=59)) {
        assert_eq!(read::<Time>(&format!("00:{text}:00")).minute(), minute);
    }
    assert_refused::<GMonth>(&[("--00", 3), ("--13", 3), ("--20", 2), ("--1", 3), ("--001", 3)]);
    assert_refused::<GDay>(&[("---00", 4), ("---32", 4), ("---40", 3), ("---1", 4)]);
    assert_refused::<Time>(&[("25:00:00", 1), ("30:00:00", 0), ("1:00:00", 1), ("12:60:00", 3), ("12:0:00", 4)]);
}

#[test]
fn tm_12_a_second_has_two_digits_and_perhaps_a_fraction() {
    assert_literals::<Time>(&["00:00:00", "00:00:59", "00:00:00.0", "00:00:59.999", "00:00:00.12345678901234567890"]);
    assert_refused::<Time>(&[
        ("00:00:60", 6),
        ("00:00:5", 7),
        ("00:00:00.", 9),
        ("00:00:00.Z", 9),
        ("00:00:00,5", 8),
        ("00:00:.5", 6),
        ("00:00:00.5.5", 10),
    ]);
}

#[test]
fn tm_13_the_hour_24_has_zeros_alone() {
    for literal in ["24:00:00", "24:00:00.0", "24:00:00.0000000000000Z", "24:00:00-05:00"] {
        assert_eq!(read::<Time>(literal).hour(), 0, "{literal:?}");
    }
    assert_refused::<Time>(&[
        ("24:00:01", 7),
        ("24:01:00", 4),
        ("24:10:00", 3),
        ("24:00:00.1", 9),
        ("24:00:00.001", 11),
        ("24:00:00.", 9),
        ("24:00", 5),
    ]);
}

#[test]
fn tm_14_an_offset_is_z_or_hours_and_minutes_up_to_14() {
    assert_literals::<GYear>(&["2002Z", "2002+00:00", "2002-00:00", "2002+13:59", "2002-13:59", "2002+14:00", "2002-14:00"]);
    assert_refused::<GYear>(&[
        ("2002z", 4),
        ("2002+14:01", 9),
        ("2002+14:10", 8),
        ("2002+15:00", 6),
        ("2002+20:00", 5),
        ("2002+01:60", 8),
        ("2002+1:00", 6),
        ("2002+0100", 7),
        ("2002+01", 7),
        ("2002 Z", 4),
        ("2002ZZ", 5),
    ]);
}

#[test]
fn tm_15_an_offset_is_a_number_of_minutes() {
    let minutes = |literal| read::<GYear>(literal).timezone_offset().map(TimezoneOffset::minutes);
    let cases = [
        ("2002", None),
        ("2002Z", Some(0)),
        ("2002+00:00", Some(0)),
        ("2002-00:00", Some(0)),
        ("2002+05:30", Some(330)),
        ("2002-05:30", Some(-330)),
        ("2002+14:00", Some(840)),
        ("2002-13:59", Some(-839)),
    ];
    for (literal, expected) in cases {
        assert_eq!(minutes(literal), expected, "{literal:?}");
    }
    assert!(read::<GYear>("2002Z").identical(&read("2002+00:00")));
    assert!(read::<GYear>("2002Z").identical(&read("2002-00:00")));
    assert!(!read::<GYear>("2002Z").identical(&read("2002")));
}

#[test]
fn tm_16_a_second_is_an_exact_decimal() {
    let second = |literal| {
        let time: Time = read(literal);
        (time.second(), time.nanosecond())
    };
    assert_eq!(second("00:00:07"), (7, 0));
    assert_eq!(second("00:00:59.1"), (59, 100_000_000));
    assert_eq!(second("00:00:00.000000001"), (0, 1));
    assert_eq!(second("00:00:00.987654321"), (0, 987_654_321));
    assert_eq!(second("00:00:00.3000000000000"), (0, 300_000_000));
}

#[test]
fn tm_17_only_the_offset_and_the_fraction_have_several_spellings() {
    let same = ["12:00:00.5Z", "12:00:00.50Z", "12:00:00.500000000000+00:00", "12:00:00.5-00:00"];
    for literal in same {
        assert!(read::<Time>(literal).identical(&read("12:00:00.5Z")), "{literal:?}");
    }
    let other = ["12:00:00.5", "12:00:00.05Z", "12:00:00.5+00:01", "12:00:05Z", "12:05:00.5Z"];
    for literal in other {
        assert!(!read::<Time>(literal).identical(&read("12:00:00.5Z")), "{literal:?}");
    }
}

#[test]
fn tm_18_a_literal_has_no_day_that_its_month_does_not_have() {
    assert_literals::<Date>(&["2000-02-29", "0000-02-29", "-0004-02-29", "2002-04-30", "2002-12-31"]);
    assert_refused::<Date>(&[
        ("2001-02-29", 9),
        ("1900-02-29", 9),
        ("-0001-02-29", 10),
        ("2000-02-30", 8),
        ("2002-04-31", 9),
        ("2002-06-31", 9),
        ("2002-09-31", 9),
        ("2002-11-31", 9),
    ]);
    // `newDateTime` would carry the day into March, so the fragments are checked before.
    assert_refused::<DateTime>(&[("1999-02-29T24:00:00", 9), ("2001-02-29T12:00:00", 9)]);
    assert_refused::<DateTimeStamp>(&[("1999-02-29T24:00:00Z", 9)]);
    assert_refused::<GMonthDay>(&[("--02-30", 5), ("--04-31", 6)]);
    assert_canonical::<DateTime>(&[("2000-02-28T24:00:00", "2000-02-29T00:00:00")]);
}

#[test]
fn tm_40_an_offset_is_read_on_its_own() {
    for minutes in -840..=840 {
        let offset = TimezoneOffset::from_minutes(minutes).unwrap();
        assert_eq!(offset.to_string().parse(), Ok(offset));
        let (sign, minutes) = (if minutes < 0 { '-' } else { '+' }, minutes.unsigned_abs());
        assert_eq!(format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60).parse(), Ok(offset));
    }
    assert_eq!("-00:00".parse(), Ok(TimezoneOffset::UTC));
    for (text, position) in [
        ("", 0),
        ("z", 0),
        (" Z", 0),
        ("02:00", 0),
        ("GMT", 0),
        ("Z ", 1),
        ("ZZ", 1),
        ("+", 1),
        // No hour starts with a 2, and `+1` can go on as `+10:00`.
        ("+2:00", 1),
        ("+1:00", 2),
        ("+15:00", 2),
        ("-20:00", 1),
        ("+0200", 3),
        ("+02", 3),
        ("+01:60", 4),
        ("+14:01", 5),
        ("+02:00:00", 6),
        ("+02:00\n", 6),
    ] {
        let error = text.parse::<TimezoneOffset>().unwrap_err();
        assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(position)), "{text:?}");
        assert_eq!(*error.simple_type(), Datatype::DateTime);
    }
}
