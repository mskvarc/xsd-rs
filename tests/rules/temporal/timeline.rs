//! The order of the places on the timeline, and the relations that follow from it.

use crate::expectations::{EQUAL, GREATER, INCOMPARABLE, LESS, assert_order, read};
use std::{
    collections::HashSet,
    hash::{BuildHasher, BuildHasherDefault, DefaultHasher, Hash, RandomState},
};
use xsd_rs::{
    Datatype,
    Error,
    XsdType,
    error::ErrorKind,
    temporal::{Date, DateTime, DateTimeStamp, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, TimezoneOffset},
};

#[test]
fn tm_25_two_values_with_an_offset_or_two_without_are_ordered_by_their_places() {
    assert_order::<DateTime>(&[
        ("2000-01-15T00:00:00", LESS, "2000-02-15T00:00:00"),
        ("2000-01-15T12:00:00Z", GREATER, "2000-01-15T12:00:00+00:01"),
        ("2000-01-15T12:00:00.000000001Z", GREATER, "2000-01-15T12:00:00Z"),
        ("1999-12-31T23:59:59.999999999", LESS, "2000-01-01T00:00:00"),
        ("-0001-12-31T00:00:00", LESS, "0000-01-01T00:00:00"),
        ("0001-01-01T00:00:00", GREATER, "0000-12-31T23:59:59"),
        ("-2147483648-01-01T00:00:00+14:00", LESS, "2147483647-12-31T23:59:59-14:00"),
        ("2000-01-15T12:00:00", EQUAL, "2000-01-15T12:00:00.000"),
    ]);
    assert_order::<GYearMonth>(&[
        ("1999-12", LESS, "2000-01"),
        ("2000-01Z", GREATER, "2000-01+01:00"),
        ("0000-02", LESS, "0000-03"),
    ]);
    assert_order::<GYear>(&[("-0001", LESS, "0000"), ("2005-12:00", GREATER, "2005+12:00"), ("9999", LESS, "10000")]);
    assert_order::<GMonth>(&[("--01", LESS, "--12"), ("--05Z", EQUAL, "--05+00:00"), ("--12-14:00", GREATER, "--12+10:00")]);
}

#[test]
fn tm_26_a_value_without_an_offset_can_lie_14_hours_either_way() {
    assert_order::<DateTime>(&[
        // At +14:00 it is 22:00:00Z of the day before, and at -14:00 it is 02:00:00Z of the next day.
        ("2000-01-01T12:00:00", INCOMPARABLE, "1999-12-31T22:00:00Z"),
        ("2000-01-01T12:00:00", GREATER, "1999-12-31T21:59:59.999999999Z"),
        ("2000-01-01T12:00:00", INCOMPARABLE, "1999-12-31T22:00:00.000000001Z"),
        ("2000-01-01T12:00:00", INCOMPARABLE, "2000-01-01T12:00:00Z"),
        ("2000-01-01T12:00:00", INCOMPARABLE, "2000-01-02T01:59:59.999999999Z"),
        ("2000-01-01T12:00:00", INCOMPARABLE, "2000-01-02T02:00:00Z"),
        ("2000-01-01T12:00:00", LESS, "2000-01-02T02:00:00.000000001Z"),
        // The offset of the other value moves the same bounds.
        ("2000-01-01T12:00:00", INCOMPARABLE, "2000-01-01T12:00:00-14:00"),
        ("2000-01-01T12:00:00", LESS, "2000-01-01T12:00:00.000000001-14:00"),
        ("2000-01-01T12:00:00", INCOMPARABLE, "2000-01-01T12:00:00+14:00"),
        ("2000-01-01T12:00:00", GREATER, "2000-01-01T11:59:59.999999999+14:00"),
    ]);
}

#[test]
fn tm_27_one_instant_with_two_offsets_is_equal_and_not_identical() {
    /// Asserts that the two literals have equal values that are not identical.
    fn assert_equal<T: XsdType>(literal: &str, other: &str) {
        let (value, other) = (read::<T>(literal), read::<T>(other));
        assert!(value == other && !value.identical(&other), "{literal:?}");
    }
    assert_equal::<DateTime>("2000-01-01T00:00:00Z", "2000-01-01T01:00:00+01:00");
    assert_equal::<DateTimeStamp>("2000-01-01T00:00:00Z", "1999-12-31T10:00:00-14:00");
    assert_equal::<Date>("2000-01-01+13:00", "1999-12-31-11:00");
    assert_equal::<Time>("05:00:00-03:00", "10:00:00+02:00");
    assert_equal::<GMonthDay>("--12-25-14:00", "--12-26+10:00");
    assert_equal::<GDay>("---15-11:00", "---16+13:00");
}

#[test]
fn tm_28_identical_values_have_the_same_seven_properties() {
    let value: DateTime = read("2002-10-10T12:00:00.5+01:00");
    assert!(value.identical(&read("2002-10-10T12:00:00.500+01:00")));
    let others = [
        "2003-10-10T12:00:00.5+01:00",
        "2002-11-10T12:00:00.5+01:00",
        "2002-10-11T12:00:00.5+01:00",
        "2002-10-10T13:00:00.5+01:00",
        "2002-10-10T12:01:00.5+01:00",
        "2002-10-10T12:00:01.5+01:00",
        "2002-10-10T12:00:00.6+01:00",
        "2002-10-10T12:00:00.5+01:01",
        "2002-10-10T12:00:00.5",
    ];
    for other in others {
        assert!(!value.identical(&read(other)), "{other:?}");
    }
    assert!(read::<DateTime>("2002-10-10T12:00:00Z").identical(&read("2002-10-10T12:00:00-00:00")));
}

#[test]
fn tm_29_equal_values_have_one_hash() {
    /// Asserts that a set finds the value of one literal with that of the other one.
    fn assert_found<T: Eq + Hash + PartialOrd + XsdType>(literal: &str, other: &str) {
        let (value, other) = (read::<T>(literal), read::<T>(other));
        let state = RandomState::new();
        assert_eq!(state.hash_one(&value), state.hash_one(&other), "{literal:?}");
        assert!(HashSet::from([value]).contains(&other), "{literal:?}");
    }
    assert_found::<DateTime>("2000-01-01T00:00:00Z", "2000-01-01T01:00:00+01:00");
    assert_found::<DateTimeStamp>("2000-01-01T00:00:00Z", "2000-01-01T01:00:00+01:00");
    assert_found::<Date>("2000-01-01+13:00", "1999-12-31-11:00");
    assert_found::<Time>("24:00:00", "00:00:00");
    assert_found::<GYearMonth>("2000-01Z", "2000-01+00:00");
    assert_found::<GYear>("0000", "-0000");
    assert_found::<GMonthDay>("--12-25-14:00", "--12-26+10:00");
    assert_found::<GDay>("---15-11:00", "---16+13:00");
    assert_found::<GMonth>("--02Z", "--02-00:00");

    // Each part of a value goes into its hash.
    let state = BuildHasherDefault::<DefaultHasher>::default();
    let values = [
        "2000-01-01T00:00:00Z",
        "2000-01-01T00:00:00",
        "2000-01-01T00:00:01Z",
        "2000-01-01T00:00:00.000000001Z",
    ];
    let hashes = values.map(|literal| state.hash_one(read::<DateTime>(literal)));
    assert_eq!(HashSet::from(hashes).len(), 4);

    // Only the type whose values all have an offset is sorted as it is.
    let mut stamps = ["2000-01-01T00:00:00Z", "2000-01-01T00:00:00+14:00", "2000-01-01T00:00:00-14:00"].map(read::<DateTimeStamp>);
    stamps.sort();
    let offsets = stamps.map(|stamp| stamp.timezone_offset().minutes());
    assert_eq!(offsets, [840, 0, -840]);
    // A caller compares the two types as values of one of them.
    let stamp: DateTimeStamp = read("2000-01-01T00:00:00Z");
    assert_eq!(DateTime::from(stamp), read("2000-01-01T01:00:00+01:00"));
}

#[test]
fn tm_30_recurring_values_are_compared_on_the_same_day_of_their_own_offsets() {
    // In UTC the first one is at 02:00:00 of the next day.
    assert_order::<Time>(&[
        ("23:00:00-03:00", GREATER, "02:00:00Z"),
        ("00:30:00+01:00", LESS, "00:00:00Z"),
        ("00:00:00+14:00", LESS, "23:59:59-14:00"),
    ]);
    assert_order::<GDay>(&[("---01+13:00", LESS, "---31-13:00"), ("---31-14:00", GREATER, "---01+14:00")]);
    assert_order::<GMonthDay>(&[("--12-31-14:00", GREATER, "--01-01+14:00"), ("--02-29-10:00", EQUAL, "--03-01+14:00")]);
    assert_order::<GMonth>(&[("--12-14:00", GREATER, "--01+14:00")]);
}

#[test]
fn the_offset_alone_moves_a_value() {
    let noon: Time = read("12:00:00");
    let east = TimezoneOffset::from_minutes(60).unwrap();
    let moved = noon.replace_timezone_offset(east);
    assert_eq!((moved.hour(), moved.timezone_offset()), (12, Some(east)));
    assert!(moved < noon.replace_timezone_offset(TimezoneOffset::UTC));
    assert!(moved.without_timezone_offset().identical(&noon));
    let stamp: DateTimeStamp = read("2025-01-15T09:30:00Z");
    assert_eq!(stamp.replace_timezone_offset(east).to_string(), "2025-01-15T09:30:00+01:00");
}

#[test]
fn the_clock_moves_with_the_offset_and_the_instant_stays() {
    for (literal, minutes, expected) in [
        ("2025-01-15T09:30:00.25Z", 60, "2025-01-15T10:30:00.25+01:00"),
        ("2000-03-01T00:30:00+01:00", 0, "2000-02-29T23:30:00Z"),
        ("2000-01-01T00:00:00+14:00", -840, "1999-12-30T20:00:00-14:00"),
        ("2002-10-10T12:00:00-05:00", -300, "2002-10-10T12:00:00-05:00"),
    ] {
        let offset = TimezoneOffset::from_minutes(minutes).unwrap();
        let stamp: DateTimeStamp = read(literal);
        let moved = stamp.at_timezone_offset(offset).unwrap();
        assert_eq!((moved.to_string().as_str(), moved), (expected, stamp));
        assert!(DateTime::from(stamp).at_timezone_offset(offset).unwrap().identical(&moved.into()));
    }
    let last: DateTimeStamp = read("2147483647-12-31T23:30:00Z");
    let east = TimezoneOffset::from_minutes(60).unwrap();
    // The error names the datatype of the value that was moved.
    let named = |error: Error| (error.kind(), error.simple_type().nearest_built_in());
    assert_eq!(
        last.at_timezone_offset(east).map_err(named),
        Err((ErrorKind::Unsupported, Datatype::DateTimeStamp))
    );
    let moved = DateTime::from(last).at_timezone_offset(east);
    assert_eq!(moved.map_err(named), Err((ErrorKind::Unsupported, Datatype::DateTime)));
    let local: DateTime = read("2002-10-10T12:00:00");
    assert_eq!(local.at_timezone_offset(east).map_err(|error| error.kind()), Err(ErrorKind::NoCounterpart));
}
