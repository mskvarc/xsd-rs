//! `xs:dateTime` and `xs:dateTimeStamp`.

use crate::expectations::{
    EQUAL,
    GREATER,
    INCOMPARABLE,
    LESS,
    assert_canonical,
    assert_literals,
    assert_literals_beyond,
    assert_no_value,
    assert_order,
    assert_refused,
    read,
};
use xsd_rs::{
    Datatype,
    XsdType,
    error::{ErrorKind, Limit},
    facet::Ordered,
    temporal::{Date, DateTime, DateTimeStamp, TimezoneOffset},
};

/// The literals of the Recommendation and of the rules, without an offset.
const LITERALS: [&str; 9] = [
    "2002-10-10T12:00:00",
    "2002-10-10T12:00:00.5",
    "0000-01-01T00:00:00",
    "-0001-12-31T23:59:59.999",
    "12345-01-01T00:00:00",
    "2000-02-29T00:00:00",
    "0000-02-29T00:00:00",
    "1999-12-31T24:00:00",
    "1999-12-31T24:00:00.000",
];

/// Texts that are no literals of either datatype, with the byte at which they stop being the start of one.
const REFUSED: [(&str, usize); 29] = [
    ("2002-10-10", 10),
    ("2002-10-10T12:00", 16),
    ("2002-10-10 12:00:00", 10),
    ("2002-10-10t12:00:00", 10),
    ("2002-1-10T12:00:00", 6),
    ("02002-10-10T12:00:00", 4),
    ("200-10-10T12:00:00", 3),
    ("+2002-10-10T12:00:00", 0),
    ("2002-13-10T12:00:00", 6),
    ("2002-00-10T12:00:00", 6),
    ("2002-10-32T12:00:00", 9),
    ("2002-10-00T12:00:00", 9),
    ("2001-02-29T12:00:00", 9),
    ("1900-02-29T12:00:00", 9),
    ("2002-04-31T12:00:00", 9),
    ("2002-10-10T24:00:01", 18),
    ("2002-10-10T24:00:00.1", 20),
    ("2002-10-10T25:00:00", 12),
    ("2002-10-10T12:60:00", 14),
    ("2002-10-10T12:00:60", 17),
    ("2002-10-10T12:00:00.", 20),
    ("2002-10-10T12:00:00z", 19),
    ("2002-10-10T12:00:00+14:01", 24),
    ("2002-10-10T12:00:00+15:00", 21),
    ("2002-10-10T12:00:00+5:00", 20),
    ("2002-10-10T12:00:00+0500", 22),
    ("2002-10-10T12:00:00 Z", 19),
    ("1999-02-29T24:00:00", 9),
    ("", 0),
];

#[test]
fn dt_1_a_date_time_has_a_date_a_time_and_perhaps_an_offset() {
    let value: DateTime = read("2002-10-11T12:13:14");
    assert_eq!((value.year(), value.month(), value.day()), (2002, 10, 11));
    assert_eq!((value.hour(), value.minute(), value.second(), value.nanosecond()), (12, 13, 14, 0));
    assert_eq!(value.timezone_offset(), None);
    assert_eq!(read::<DateTime>("2002-10-11T12:13:14Z").timezone_offset(), Some(TimezoneOffset::UTC));
}

#[test]
fn dt_2_a_literal_is_a_date_a_time_and_perhaps_an_offset() {
    for literal in LITERALS {
        for offset in ["", "Z", "-05:00", "+14:00"] {
            assert_literals::<DateTime>(&[&format!("{literal}{offset}")]);
        }
    }
    assert_refused::<DateTime>(&REFUSED);
}

#[test]
fn dt_3_the_separators_stand_between_whole_fields() {
    assert_refused::<DateTime>(&[
        // Eight digits are the start of a date in a later year.
        ("20021010T120000", 8),
        ("2002/10/10T12:00:00", 4),
        ("2002-10-10T12.00.00", 13),
        ("2002-10T12:00:00", 7),
        ("T12:00:00", 0),
        ("2002-10-10T", 11),
        ("2002-10-10T12:00:00T", 19),
        (" 2002-10-10T12:00:00", 0),
        ("2002-10-10T12:00:00 ", 19),
        ("2002-10-10\u{2009}12:00:00", 10),
    ]);
}

#[test]
fn dt_4_the_value_has_the_numbers_of_the_fragments() {
    let built = DateTime::new(-1, 12, 31, 23, 59, 58)
        .and_then(|value| value.with_nanosecond(999_000_000))
        .unwrap();
    assert!(built.identical(&read("-0001-12-31T23:59:58.999")));
    let offset = TimezoneOffset::from_minutes(-300).unwrap();
    assert!(built.replace_timezone_offset(offset).identical(&read("-0001-12-31T23:59:58.999-05:00")));
}

#[test]
fn dt_5_the_end_of_a_day_is_the_start_of_the_next_one() {
    for (end, start) in [
        ("1999-12-31T24:00:00", "2000-01-01T00:00:00"),
        ("2002-04-30T24:00:00.00Z", "2002-05-01T00:00:00Z"),
        ("2000-02-28T24:00:00-14:00", "2000-02-29T00:00:00-14:00"),
        ("2001-02-28T24:00:00+14:00", "2001-03-01T00:00:00+14:00"),
        ("2147483646-12-31T24:00:00", "2147483647-01-01T00:00:00"),
    ] {
        assert!(read::<DateTime>(end).identical(&read(start)), "{end:?}");
    }
}

#[test]
fn dt_6_the_canonical_representation_has_the_shortest_fragments() {
    assert_canonical::<DateTime>(&[
        ("2002-10-10T12:00:00+00:00", "2002-10-10T12:00:00Z"),
        ("2002-10-10T12:00:00-00:00", "2002-10-10T12:00:00Z"),
        ("2002-10-10T12:00:00-05:00", "2002-10-10T12:00:00-05:00"),
        ("1999-12-31T24:00:00", "2000-01-01T00:00:00"),
        ("2002-10-10T12:00:00.500", "2002-10-10T12:00:00.5"),
        ("2002-10-10T12:00:00.0", "2002-10-10T12:00:00"),
        ("-0000-01-01T00:00:00", "0000-01-01T00:00:00"),
    ]);
}

#[test]
fn dt_7_the_order_is_that_of_the_instants() {
    assert_order::<DateTime>(&[
        ("2000-01-01T12:00:00", INCOMPARABLE, "2000-01-01T12:00:00Z"),
        ("2000-01-01T12:00:00", LESS, "2000-01-02T02:00:01Z"),
        ("2000-01-01T12:00:00", INCOMPARABLE, "2000-01-02T02:00:00Z"),
        ("2000-01-01T12:00:00", GREATER, "1999-12-31T21:59:59Z"),
        ("2000-01-01T12:00:00", INCOMPARABLE, "1999-12-31T22:00:00Z"),
        ("2000-01-01T00:00:00Z", EQUAL, "2000-01-01T01:00:00+01:00"),
    ]);
}

#[test]
fn dt_8_noon_in_the_east_of_america_is_five_hours_after_noon_in_utc() {
    assert_order::<DateTime>(&[
        ("2002-10-10T12:00:00-05:00", EQUAL, "2002-10-10T17:00:00Z"),
        ("2002-10-10T12:00:00-05:00", GREATER, "2002-10-10T12:00:00Z"),
        ("2002-10-10T12:00:00-05:00", GREATER, "2002-10-10T16:59:59.999999999Z"),
        ("2002-10-10T12:00:00-05:00", LESS, "2002-10-10T17:00:00.000000001Z"),
    ]);
}

#[test]
fn dt_10_the_year_and_the_second_have_a_limit() {
    assert_literals_beyond::<DateTime>(Limit::Year, &["2147483648-01-01T00:00:00", "2147483647-12-31T24:00:00"]);
    assert_literals_beyond::<DateTime>(Limit::SecondFraction, &["2000-01-01T00:00:00.0000000001"]);
    // Section 5.4 asks for the years 0 to 9999 and three digits.
    for literal in ["0000-01-01T00:00:00.001", "9999-12-31T23:59:59.999", "2000-01-01T00:00:00.1000000000"] {
        assert!(xsd_rs::parse::<DateTime>(literal).is_ok(), "{literal:?}");
    }
}

#[test]
fn every_date_time_stamp_has_an_offset() {
    assert_eq!(Datatype::DateTimeStamp.base_type(), Some(Datatype::DateTime));
    let error = DateTimeStamp::try_from(read::<DateTime>("2002-10-10T12:00:00")).unwrap_err();
    assert_eq!(
        (error.kind(), error.simple_type().nearest_built_in()),
        (ErrorKind::ValueSpace, Datatype::DateTimeStamp)
    );
    let agreed = read::<DateTime>("2002-10-10T12:00:00").assume_timezone_offset(TimezoneOffset::UTC);
    assert!(agreed.identical(&read("2002-10-10T12:00:00Z")));
    let own = read::<DateTime>("2002-10-10T12:00:00-05:00").assume_timezone_offset(TimezoneOffset::UTC);
    assert!(own.identical(&read("2002-10-10T12:00:00-05:00")));
}

#[test]
fn dts_2_a_literal_of_date_time_stamp_ends_in_an_offset() {
    for literal in LITERALS {
        for offset in ["Z", "-05:00", "+14:00"] {
            assert_literals::<DateTimeStamp>(&[&format!("{literal}{offset}")]);
        }
        assert_refused::<DateTimeStamp>(&[(literal, literal.len())]);
    }
    assert_refused::<DateTimeStamp>(&REFUSED);
}

#[test]
fn dts_3_the_two_mappings_are_those_of_date_time() {
    for literal in ["2002-10-10T12:00:00.50Z", "1999-12-31T24:00:00-14:00", "-0044-03-15T07:08:09-00:00"] {
        let (stamp, date_time) = (read::<DateTimeStamp>(literal), read::<DateTime>(literal));
        assert!(DateTime::from(stamp).identical(&date_time), "{literal:?}");
        assert_eq!(stamp.to_string(), date_time.to_string());
        assert_eq!(
            (
                stamp.year(),
                stamp.month(),
                stamp.day(),
                stamp.hour(),
                stamp.minute(),
                stamp.second(),
                stamp.nanosecond()
            ),
            (
                date_time.year(),
                date_time.month(),
                date_time.day(),
                date_time.hour(),
                date_time.minute(),
                date_time.second(),
                date_time.nanosecond()
            )
        );
        assert_eq!(Some(stamp.timezone_offset()), date_time.timezone_offset());
    }
    let built = DateTimeStamp::new(2002, 10, 10, 12, 0, 0, TimezoneOffset::UTC).and_then(|stamp| stamp.with_nanosecond(500_000_000));
    assert!(built.unwrap().identical(&read("2002-10-10T12:00:00.5Z")));
}

#[test]
fn dts_4_every_two_values_are_ordered() {
    let sorted = [
        "-2147483648-01-01T00:00:00+14:00",
        "2002-10-10T11:59:59.999999999Z",
        "2002-10-10T12:00:00Z",
        "2002-10-10T12:00:00.000000001Z",
        "2002-10-10T12:00:00-05:00",
        "2002-10-11T00:00:00+01:00",
        "2147483647-12-31T23:59:59-14:00",
    ];
    let mut stamps = sorted.map(read::<DateTimeStamp>);
    stamps.reverse();
    stamps.sort();
    assert_eq!(stamps.map(|stamp| stamp.to_string()), sorted);
    for (first, second) in sorted.iter().zip(&sorted[1..]) {
        assert_order::<DateTimeStamp>(&[(first, LESS, second)]);
    }
    assert_order::<DateTimeStamp>(&[("2002-10-10T12:00:00Z", EQUAL, "2002-10-10T13:00:00+01:00")]);
}

#[test]
fn dts_5_the_facet_ordered_is_that_of_date_time() {
    assert_eq!(Datatype::DateTimeStamp.ordered(), Some(Ordered::Partial));
}

#[test]
fn dts_7_a_date_time_stamp_is_a_date_time() {
    let stamp: DateTimeStamp = read("2002-10-10T12:00:00-05:00");
    let date_time = DateTime::from(stamp);
    assert_eq!(date_time, read("2002-10-10T17:00:00Z"));
    assert!(date_time.identical(&read("2002-10-10T12:00:00-05:00")));
    assert!(DateTimeStamp::try_from(date_time).is_ok_and(|again| again.identical(&stamp)));
}

#[test]
fn dt_11_the_date_and_the_time_keep_the_local_fields_and_the_offset() {
    for (date, time) in [
        ("2002-10-10", "22:30:00.000000001"),
        ("0000-02-29", "00:00:00"),
        ("-2147483648-01-01", "00:00:00"),
        ("2147483647-12-31", "23:59:59.999999999"),
    ] {
        for offset in ["", "Z", "-05:00", "+14:00", "-14:00"] {
            let literal = format!("{date}T{time}{offset}");
            let value: DateTime = read(&literal);
            assert!(value.date().identical(&read(&format!("{date}{offset}"))), "{literal}");
            assert!(value.time().identical(&read(&format!("{time}{offset}"))), "{literal}");
            if let Ok(stamp) = DateTimeStamp::try_from(value) {
                assert!(stamp.date().identical(&value.date()) && stamp.time().identical(&value.time()), "{literal}");
            }
        }
    }
    // The end of a day is the start of the next one.
    let midnight: DateTime = read("1999-12-31T24:00:00");
    assert_eq!((midnight.date(), midnight.time()), (read("2000-01-01"), read("00:00:00")));
}

#[test]
fn dt_12_a_date_and_a_time_are_joined_under_one_offset() {
    let at = |date: &str, time: &str| read::<Date>(date).at(read(time));
    for (date, time) in [
        // The first one is the example of section 5.2.
        ("1999-12-31", "12:00:00"),
        ("0000-02-29", "00:00:00.000000001"),
        ("-2147483648-01-01", "00:00:00"),
        ("2147483647-12-31", "23:59:59.999999999"),
    ] {
        assert!(
            at(date, time).is_ok_and(|joined| joined.identical(&read(&format!("{date}T{time}")))),
            "{date} at {time}"
        );
        for offset in ["Z", "-05:00", "+14:00", "-14:00"] {
            let expected: DateTime = read(&format!("{date}T{time}{offset}"));
            let (of_date, of_time) = (format!("{date}{offset}"), format!("{time}{offset}"));
            for joined in [at(&of_date, &of_time), at(&of_date, time), at(date, &of_time)] {
                assert!(joined.is_ok_and(|joined| joined.identical(&expected)), "{expected}");
            }
            assert_eq!(at(&expected.date().to_string(), &expected.time().to_string()), Ok(expected));
        }
    }
    // The hour 24 is a way to write the start of a day, and a time does not know of which one.
    assert_eq!(at("1999-12-31", "24:00:00"), Ok(read("1999-12-31T00:00:00")));
    for (date, time) in [
        ("1999-12-31Z", "12:00:00+01:00"),
        ("1999-12-31+14:00", "12:00:00-14:00"),
        ("1999-12-31-00:01", "12:00:00Z"),
    ] {
        assert_no_value(at(date, time));
    }
}
