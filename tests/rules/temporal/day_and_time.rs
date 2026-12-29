//! `xs:date` and `xs:time`.

use crate::expectations::{EQUAL, GREATER, INCOMPARABLE, LESS, assert_canonical, assert_literals, assert_no_value, assert_order, assert_refused, read};
use xsd_rs::{
    XsdType,
    temporal::{Date, Time, TimezoneOffset},
};

#[test]
fn date_1_a_date_has_a_year_a_month_and_a_day() {
    let date: Date = read("2002-10-11+13:00");
    assert_eq!((date.year(), date.month(), date.day()), (2002, 10, 11));
    assert_eq!(date.timezone_offset(), TimezoneOffset::from_minutes(780));
    assert_eq!(read::<Date>("2002-10-11").timezone_offset(), None);
}

#[test]
fn date_2_a_literal_is_a_year_a_month_and_a_day_with_perhaps_an_offset() {
    assert_literals::<Date>(&[
        "2002-10-10",
        "2002-10-10Z",
        "2002-10-10+13:00",
        "-0044-03-15",
        "0000-02-29",
        "12345-12-31-14:00",
    ]);
    assert_refused::<Date>(&[
        ("2002-10-10T00:00:00", 10),
        ("2002-10", 7),
        ("02-10-10", 2),
        ("2001-02-29", 9),
        ("2002-10-10 Z", 10),
        ("2002-10-10+14:30", 14),
        ("2002-10-1", 9),
        ("--10-10", 1),
        ("", 0),
    ]);
}

#[test]
fn date_3_the_value_has_the_numbers_of_the_fragments() {
    assert!(Date::new(2002, 10, 10).unwrap().identical(&read("2002-10-10")));
    let utc = Date::new(-44, 3, 15).unwrap().replace_timezone_offset(TimezoneOffset::UTC);
    assert!(utc.identical(&read("-0044-03-15Z")));
}

#[test]
fn date_4_the_canonical_representation_is_the_date_with_its_offset() {
    assert_canonical::<Date>(&[
        ("2002-10-10+00:00", "2002-10-10Z"),
        ("2002-10-10", "2002-10-10"),
        ("-0000-01-01+14:00", "0000-01-01+14:00"),
    ]);
}

#[test]
fn date_5_a_date_lies_at_its_first_moment() {
    assert_order::<Date>(&[
        ("2000-01-01+13:00", EQUAL, "1999-12-31-11:00"),
        ("2000-01-01", LESS, "2000-01-02"),
        ("2000-01-01", INCOMPARABLE, "2000-01-01Z"),
        ("2000-01-01", LESS, "2000-01-02Z"),
        ("2000-01-01", INCOMPARABLE, "2000-01-01-14:00"),
        ("2000-01-01", INCOMPARABLE, "2000-01-01-13:59"),
        ("2000-01-01", GREATER, "1999-12-31Z"),
        ("2000-01-01-14:00", GREATER, "2000-01-02+14:00"),
        ("-0001-12-31", LESS, "0000-01-01"),
    ]);
    assert!(!read::<Date>("2000-01-01+13:00").identical(&read("1999-12-31-11:00")));
}

#[test]
fn date_6_no_date_has_a_day_that_its_month_does_not_have() {
    assert!(Date::new(2000, 2, 29).is_ok());
    for (year, month, day) in [
        (2001, 2, 29),
        (1900, 2, 29),
        (2002, 6, 31),
        (2002, 1, 0),
        (2002, 1, 32),
        (2002, 0, 1),
        (2002, 13, 1),
    ] {
        assert_no_value(Date::new(year, month, day));
    }
}

#[test]
fn time_1_a_time_has_an_hour_a_minute_and_a_second() {
    let time: Time = read("12:13:14.15-05:00");
    assert_eq!((time.hour(), time.minute(), time.second(), time.nanosecond()), (12, 13, 14, 150_000_000));
    assert_eq!(time.timezone_offset(), TimezoneOffset::from_minutes(-300));
    assert_eq!(read::<Time>("12:13:14").timezone_offset(), None);
}

#[test]
fn time_2_a_literal_is_a_time_of_day_with_perhaps_an_offset() {
    assert_literals::<Time>(&[
        "12:00:00",
        "12:00:00.123456789",
        "00:00:00Z",
        "24:00:00",
        "24:00:00.0-05:00",
        "23:59:59.999+14:00",
    ]);
    assert_refused::<Time>(&[
        ("12:00", 5),
        ("12:00:00.", 9),
        ("24:00:01", 7),
        ("24:01:00", 4),
        ("1:00:00", 1),
        ("12:00:60", 6),
        ("T12:00:00", 0),
        ("12:00:00 Z", 8),
        ("", 0),
    ]);
}

#[test]
fn time_3_the_value_has_the_numbers_of_the_fragments() {
    let built = Time::new(23, 59, 58).and_then(|time| time.with_nanosecond(1)).unwrap();
    assert!(built.identical(&read("23:59:58.000000001")));
    for (hour, minute, second) in [(24, 0, 0), (0, 60, 0), (0, 0, 60)] {
        assert_no_value(Time::new(hour, minute, second));
    }
}

#[test]
fn time_4_the_end_of_the_day_is_its_midnight() {
    for offset in ["", "Z", "+14:00", "-14:00"] {
        assert!(read::<Time>(&format!("24:00:00{offset}")).identical(&read(&format!("00:00:00{offset}"))));
    }
    assert_order::<Time>(&[("24:00:00", LESS, "00:00:00.000000001"), ("23:59:59", GREATER, "24:00:00")]);
}

#[test]
fn time_5_the_canonical_representation_is_the_time_with_its_offset() {
    assert_canonical::<Time>(&[("24:00:00", "00:00:00"), ("12:00:00.50", "12:00:00.5"), ("12:00:00+00:00", "12:00:00Z")]);
}

#[test]
fn time_6_times_are_compared_as_instants_of_one_day() {
    assert_order::<Time>(&[
        ("05:00:00-03:00", EQUAL, "10:00:00+02:00"),
        ("23:00:00-03:00", GREATER, "02:00:00Z"),
        ("08:00:00+09:00", LESS, "17:00:00-06:00"),
        ("12:00:00", LESS, "12:00:00.1"),
    ]);
    assert!(!read::<Time>("05:00:00-03:00").identical(&read("10:00:00+02:00")));
}

#[test]
fn time_7_a_time_without_an_offset_is_incomparable_within_28_hours() {
    assert_order::<Time>(&[
        ("12:00:00", INCOMPARABLE, "12:00:00Z"),
        ("00:00:00", INCOMPARABLE, "14:00:00Z"),
        ("00:00:00", LESS, "14:00:01Z"),
        ("23:00:00", INCOMPARABLE, "09:00:00Z"),
        ("23:00:00", GREATER, "08:59:59Z"),
        // Some value with an offset is always comparable, at one end of the 52 hours or at the other.
        ("12:00:00", LESS, "23:59:59-14:00"),
        ("12:00:01", GREATER, "00:00:00+12:00"),
    ]);
}
