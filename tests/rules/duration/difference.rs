//! The sums and the differences of two durations, and the time between two values.

use crate::expectations::{assert_beyond, assert_no_value, read};
use std::fmt::Debug;
use xsd_rs::{
    Datatype,
    Error,
    XsdType,
    error::{ErrorKind, Limit},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GYear, GYearMonth, Time, YearMonthDuration},
};

/// 2^128 − 1, the largest number of whole seconds.
const LARGEST: &str = "340282366920938463463374607431768211455";

/// Asserts that a result is the value of this literal.
fn assert_value<T: Debug + XsdType>(result: Result<T, Error>, expected: &str, what: &str) {
    let value = result.unwrap_or_else(|error| panic!("{what} is {error}"));
    assert!(value.identical(&read(expected)), "{what} is {value:?}");
}

/// Asserts the sum of each two durations in both orders, as a `DayTimeDuration` and as a `Duration`. The second one taken from the
/// sum gives the first one again.
fn assert_sums_of_seconds(sums: &[(&str, &str, &str)]) {
    for (left, right, sum) in sums {
        let what = format!("{left} + {right}");
        let (one, other) = (read::<DayTimeDuration>(left), read::<DayTimeDuration>(right));
        assert_value(one.checked_add(other), sum, &what);
        assert_value(other.checked_add(one), sum, &what);
        assert_value(read::<DayTimeDuration>(sum).checked_sub(other), left, &format!("{sum} - {right}"));
        let (one, other) = (Duration::from(one), Duration::from(other));
        assert_value(one.checked_add(other), sum, &what);
        assert_value(read::<Duration>(sum).checked_sub(other), left, &format!("{sum} - {right}"));
    }
}

#[test]
fn dur_25_the_seconds_of_two_durations_add_up() {
    let smallest = format!("PT0.{}1S", "0".repeat(37));
    assert_sums_of_seconds(&[
        ("PT0.5S", "PT0.5S", "PT1S"),
        ("PT0.1S", "PT0.2S", "PT0.3S"),
        ("P1DT12H", "PT36H", "P3D"),
        ("PT1M30.25S", "-PT0.75S", "PT1M29.5S"),
        ("PT2.1S", "-PT0.2S", "PT1.9S"),
        ("-PT1S", "PT0.25S", "-PT0.75S"),
        ("-PT1S", "-PT0.25S", "-PT1.25S"),
        ("PT1S", "-PT1S", "PT0S"),
        ("PT0S", "-P1D", "-P1D"),
        ("PT0S", "PT0S", "PT0S"),
        ("PT1S", &smallest, &format!("PT1.{}1S", "0".repeat(37))),
        (&smallest, &format!("-{smallest}"), "PT0S"),
    ]);
}

#[test]
fn dur_25_a_sum_that_a_duration_holds_never_overflows_on_the_way() {
    assert_sums_of_seconds(&[
        ("PT340282366920938463463374607431768211454S", "PT1S", &format!("PT{LARGEST}S")),
        (&format!("PT{LARGEST}S"), &format!("-PT{LARGEST}S"), "PT0S"),
        // Written with one fraction digit, the largest number of each row has the digits of 2^128 + 4.
        (
            "PT34028236692093846346337460743176821145.5S",
            "PT0.5S",
            "PT34028236692093846346337460743176821146S",
        ),
        (
            "PT34028236692093846346337460743176821146S",
            "-PT34028236692093846346337460743176821145.5S",
            "PT0.5S",
        ),
    ]);
}

#[test]
fn dur_25_a_sum_beyond_a_limit_is_unsupported() {
    let largest = format!("PT{LARGEST}S");
    for (left, right) in [
        (largest.as_str(), "PT1S"),
        // Each of these three needs a digit behind the point for which 128 bits have no room.
        (largest.as_str(), "PT0.5S"),
        (largest.as_str(), "-PT0.5S"),
        ("PT34028236692093846346337460743176821145.5S", "PT0.1S"),
        ("PT1000000000S", "PT0.000000000000000000000000000001S"),
    ] {
        let (one, other) = (read::<DayTimeDuration>(left), read::<DayTimeDuration>(right));
        assert_beyond(Limit::DurationSeconds, one.checked_add(other));
        assert_beyond(Limit::DurationSeconds, Duration::from(one).checked_add(other));
        // The same distance below zero.
        let zero = read::<DayTimeDuration>("PT0S");
        let (one, other) = (zero.checked_sub(one).unwrap(), zero.checked_sub(other).unwrap());
        assert_beyond(Limit::DurationSeconds, one.checked_add(other));
    }
    let months = read::<YearMonthDuration>("P18446744073709551615M");
    let month = read::<YearMonthDuration>("P1M");
    assert_beyond(Limit::DurationMonths, months.checked_add(month));
    assert_beyond(Limit::DurationMonths, read::<YearMonthDuration>("-P18446744073709551615M").checked_sub(month));
    assert_beyond(Limit::DurationMonths, Duration::from(months).checked_add(month));
    assert_value(months.checked_sub(months), "P0M", "the difference of a duration and itself");
}

#[test]
fn dur_25_months_and_seconds_are_added_apart() {
    for (left, right, sum) in [
        ("P1Y2M3DT4H", "P10M1DT20H", "P2Y5D"),
        ("P1M1D", "-P1M2D", "-P1D"),
        ("P1M1D", "-P2M1D", "-P1M"),
        ("-P1Y", "P12M", "PT0S"),
        ("P2Y11M", "P3Y3M", "P6Y2M"),
    ] {
        assert_value(read::<Duration>(left).checked_add(read::<Duration>(right)), sum, &format!("{left} + {right}"));
    }
    assert_value(read::<Duration>("P3Y").checked_sub(read::<YearMonthDuration>("P14M")), "P22M", "P3Y - P14M");
    // The examples of sections 10.6.1 and 10.6.2.
    let (one, other) = (read::<YearMonthDuration>("P2Y11M"), read::<YearMonthDuration>("P3Y3M"));
    assert_value(one.checked_add(other), "P6Y2M", "P2Y11M + P3Y3M");
    assert_value(one.checked_sub(other), "-P4M", "P2Y11M - P3Y3M");
}

#[test]
fn dur_25_a_sum_with_two_signs_is_no_value() {
    // The digits of the seconds in the last row do not fit, and no digit would make the sum a value.
    let smallest = format!("P3MT0.{}1S", "0".repeat(37));
    for (left, right) in [
        ("P1M", "-P1D"),
        ("-P1M", "P1D"),
        ("P1M1D", "-P2M"),
        ("P1M1D", "-P2D"),
        (smallest.as_str(), "-P1MT1000000000S"),
    ] {
        assert_no_value(read::<Duration>(left).checked_add(read::<Duration>(right)));
    }
    assert_no_value(read::<Duration>("P1M").checked_sub(read::<DayTimeDuration>("P1D")));
}

/// Asserts for each type what is left of a value after a duration is taken from it.
macro_rules! assert_back {
    ($($type:ident: |$start:ident, $duration:ident| $back:expr, $rows:expr;)*) => {
        $(
            for (start, duration, expected) in $rows {
                let ($start, $duration) = (read::<$type>(start), read::<Duration>(duration));
                assert_value($back, expected, &format!("{start} - {duration}"));
            }
        )*
    };
}

#[test]
fn dur_23_the_way_back_takes_the_months_first_too() {
    assert_back! {
        DateTime: |start, duration| start.checked_sub(duration), [
            ("2001-04-17T19:23:17.3Z", "P1Y3M5DT7H10M3.3S", "2000-01-12T12:13:14Z"),
            ("2000-01-01T00:00:00", "PT0.000000001S", "1999-12-31T23:59:59.999999999"),
            ("2000-03-31T12:00:00-05:00", "P1M", "2000-02-29T12:00:00-05:00"),
            ("2000-02-29T00:00:00", "-P1Y", "2001-02-28T00:00:00"),
        ];
        DateTimeStamp: |start, duration| start.checked_sub(duration), [("2024-03-01T00:30:00Z", "PT1H", "2024-02-29T23:30:00Z")];
        // The day is cut to the 29th before two days are taken.
        Date: |start, duration| start.checked_sub(duration), [("2000-03-31", "P1M2D", "2000-02-27"), ("2000-01-12", "PT0.5S", "2000-01-11")];
        GYearMonth: |start, duration| start.checked_sub(duration), [("2000-01", "P3M", "1999-10"), ("2000-03", "PT1S", "2000-02")];
        GYear: |start, duration| start.checked_sub(duration), [("2000", "P24M", "1998"), ("0000", "P1D", "-0001")];
    }
    for (start, duration, expected) in [("06:00:00", "PT8H", "22:00:00"), ("00:00:00Z", "P1DT0.5S", "23:59:59.5Z")] {
        let back = read::<Time>(start).wrapping_sub(read::<DayTimeDuration>(duration));
        assert_value(back, expected, &format!("{start} - {duration}"));
    }
    let month = read::<Duration>("P1M");
    assert_beyond(Limit::Year, read::<Date>("-2147483648-01-31").checked_sub(month));
    assert_beyond(
        Limit::SecondFraction,
        read::<Time>("00:00:00").wrapping_sub(read::<DayTimeDuration>("PT0.0000000001S")),
    );
}

/// Asserts the time from the second value of each row to the first one, and the time back.
macro_rules! assert_since {
    ($type:ident, $rows:expr) => {
        for (end, start, expected) in $rows {
            let (later, earlier) = (read::<$type>(end), read::<$type>(start));
            assert_value(later.since(earlier), expected, &format!("{end} - {start}"));
            let back = read::<DayTimeDuration>("PT0S").checked_sub(read::<DayTimeDuration>(expected));
            assert_eq!(earlier.since(later), back, "{start} - {end}");
        }
    };
}

#[test]
fn dur_26_the_time_between_two_values_is_exact() {
    // The first row of the dates and times and every row of the other two types are examples of sections 10.8.1 to 10.8.3. An
    // implicit time zone is written out.
    assert_since!(
        DateTime,
        [
            ("2000-10-30T06:12:00-05:00", "1999-11-28T09:00:00Z", "P337DT2H12M"),
            ("2000-01-01T00:00:00", "1999-12-31T23:59:59.999999999", "PT0.000000001S"),
            ("1999-12-31T23:59:59.5", "2000-01-01T00:00:00.25", "-PT0.75S"),
            ("2000-01-01T00:00:00.25Z", "2000-01-01T00:00:00.25+14:00", "PT14H"),
            ("2000-03-01T00:00:00", "2000-02-28T00:00:00", "P2D"),
            ("1900-03-01T00:00:00", "1900-02-28T00:00:00", "P1D"),
            ("2000-01-01T00:00:00", "2000-01-01T00:00:00", "PT0S"),
            // 2^32 years have 1,568,704,592,610 days.
            (
                "2147483647-12-31T23:59:59.999999999Z",
                "-2147483648-01-01T00:00:00Z",
                "P1568704592609DT23H59M59.999999999S",
            ),
        ]
    );
    assert_since!(
        Date,
        [
            ("2000-10-30", "1999-11-28", "P337D"),
            ("2000-10-30+05:00", "1999-11-28Z", "P336DT19H"),
            ("2000-10-15-05:00", "2000-10-10+02:00", "P5DT7H"),
        ]
    );
    assert_since!(
        Time,
        [
            ("11:12:00Z", "04:00:00-05:00", "PT2H12M"),
            ("11:00:00-05:00", "21:30:00+05:30", "PT0S"),
            ("17:00:00-06:00", "08:00:00+09:00", "P1D"),
            ("24:00:00", "23:59:59", "-PT23H59M59S"),
        ]
    );
    let stamp = read::<DateTimeStamp>;
    let first = stamp("2024-02-28T23:30:00Z");
    assert_eq!(stamp("2024-02-29T02:00:00.5+01:00").since(first), read("PT1H30M0.5S"));
    assert_eq!(first.since(stamp("2024-02-29T02:00:00.5+01:00")), read("-PT1H30M0.5S"));
}

#[test]
fn dur_26_the_time_to_a_value_with_another_kind_of_offset_is_no_value() {
    let refused = |datatype: Datatype, result: Result<DayTimeDuration, Error>| {
        let error = result.unwrap_err();
        assert_eq!((error.kind(), error.position(), error.is_violation()), (ErrorKind::NoCounterpart, None, false));
        assert_eq!(*error.simple_type(), datatype);
    };
    refused(Datatype::DateTime, read::<DateTime>("2000-01-01T00:00:00Z").since(read("1999-01-01T00:00:00")));
    refused(Datatype::DateTime, read::<DateTime>("2000-01-01T00:00:00").since(read("1999-01-01T00:00:00Z")));
    refused(Datatype::Date, read::<Date>("2000-01-01Z").since(read("1999-01-01")));
    refused(Datatype::Time, read::<Time>("12:00:00").since(read("11:00:00+01:00")));
}
