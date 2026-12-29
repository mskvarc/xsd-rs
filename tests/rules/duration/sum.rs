//! A duration added to a date or a time.

use crate::{
    expectations::{assert_beyond, read},
    plus_duration::PlusDuration,
};
use core::{fmt::Debug, time};
use xsd_rs::{
    error::Limit,
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, GYear, GYearMonth, Time, YearMonthDuration},
};

/// Asserts for each start and each duration which value of `T` the sum is.
fn assert_sums<T: Debug + PlusDuration>(sums: &[(&str, &str, &str)]) {
    for (start, duration, expected) in sums {
        let sum = read::<T>(start)
            .plus_duration(read(duration))
            .unwrap_or_else(|error| panic!("{start} + {duration} is {error}"));
        assert!(sum.identical(&read(expected)), "{start} + {duration} is {sum}");
    }
}

/// Asserts that the sum of each start and each duration is beyond `limit`.
fn assert_sums_beyond<T: Debug + PlusDuration>(limit: Limit, sums: &[(&str, &str)]) {
    for (start, duration) in sums {
        assert_beyond(limit, read::<T>(start).plus_duration(read(duration)));
    }
}

#[test]
fn dur_18_the_months_come_first_and_the_seconds_after_them() {
    assert_sums::<DateTime>(&[
        ("2000-01-31T12:00:00", "P1M", "2000-02-29T12:00:00"),
        ("2001-01-31T12:00:00", "P1M", "2001-02-28T12:00:00"),
        ("2000-03-31T12:00:00", "-P1M", "2000-02-29T12:00:00"),
        ("2000-02-29T00:00:00", "P1Y", "2001-02-28T00:00:00"),
        ("2000-02-29T00:00:00", "P4Y", "2004-02-29T00:00:00"),
        ("2000-11-30T00:00:00", "P14M", "2002-01-30T00:00:00"),
        ("2000-01-15T00:00:00", "-P13M", "1998-12-15T00:00:00"),
        // The day is cut to the 28th before a day is added.
        ("2001-01-30T00:00:00", "P1M1D", "2001-03-01T00:00:00"),
        ("2000-03-31T00:00:00", "-P1M1D", "2000-02-28T00:00:00"),
        ("2000-12-31T23:59:59.5-14:00", "PT0.5S", "2001-01-01T00:00:00-14:00"),
        ("2000-12-31T23:59:59.5", "PT0.49S", "2000-12-31T23:59:59.99"),
        ("2000-01-01T00:00:00+14:00", "-PT0.000000001S", "1999-12-31T23:59:59.999999999+14:00"),
        ("0000-01-01T00:00:00Z", "-PT1S", "-0001-12-31T23:59:59Z"),
        ("2000-01-01T00:00:00.25", "-PT0.75S", "1999-12-31T23:59:59.5"),
        ("2000-01-01T00:00:00.75", "-PT0.5S", "2000-01-01T00:00:00.25"),
        ("2000-01-01T10:00:00", "PT0S", "2000-01-01T10:00:00"),
        ("2000-01-01T10:00:00", "P146097D", "2400-01-01T10:00:00"),
        ("2000-01-01T10:00:00", "-P1Y146097D", "1599-01-01T10:00:00"),
    ]);
    assert_sums::<DateTimeStamp>(&[
        ("2024-02-28T23:30:00Z", "PT1H", "2024-02-29T00:30:00Z"),
        ("2024-02-29T23:30:00+05:30", "P1Y", "2025-02-28T23:30:00+05:30"),
        ("2024-12-31T23:30:00-05:30", "PT30M", "2025-01-01T00:00:00-05:30"),
    ]);
}

#[test]
fn dur_19_a_minute_has_60_seconds() {
    // The last minute of 2016 had 61 seconds in UTC.
    for duration in ["PT1M", "PT60S"] {
        assert_sums::<DateTimeStamp>(&[("2016-12-31T23:59:00Z", duration, "2017-01-01T00:00:00Z")]);
    }
}

#[test]
fn dur_20_absent_properties_count_as_the_first_moment() {
    assert_sums::<Date>(&[
        ("2000-01-12", "PT23H59M59.9999999999999S", "2000-01-12"),
        ("2000-01-12", "PT24H", "2000-01-13"),
        ("2000-01-12+14:00", "-PT0.0000000000001S", "2000-01-11+14:00"),
        ("2000-01-12", "-PT24H", "2000-01-11"),
        ("2000-01-12", "-PT24H0.1S", "2000-01-10"),
        ("2000-01-31Z", "P1M", "2000-02-29Z"),
    ]);
    assert_sums::<GYearMonth>(&[
        ("2002-01", "P1D", "2002-01"),
        ("2000-02", "P28D", "2000-02"),
        ("2000-02", "P29D", "2000-03"),
        ("2001-02-05:00", "P28D", "2001-03-05:00"),
        ("2000-01", "-PT1S", "1999-12"),
        ("-0001-12", "P1M", "0000-01"),
    ]);
    assert_sums::<GYear>(&[
        ("2002", "P1D", "2002"),
        ("2000", "P11M", "2000"),
        ("2000", "P12M", "2001"),
        ("2000Z", "P365D", "2000Z"),
        ("2000Z", "P366D", "2001Z"),
        ("2001", "P365D", "2002"),
        ("0000", "-PT0.5S", "-0001"),
    ]);
    assert_sums::<Time>(&[
        ("22:00:00", "PT8H", "06:00:00"),
        ("00:00:00Z", "-PT0.5S", "23:59:59.5Z"),
        ("12:00:00.75", "P10DT0.25S", "12:00:01"),
        ("12:00:00-05:00", "-P1D", "12:00:00-05:00"),
    ]);
}

#[test]
fn dur_21_the_order_of_two_additions_matters() {
    let start: Date = read("2000-03-30");
    let (day, month) = (read::<DayTimeDuration>("P1D"), read::<YearMonthDuration>("P1M"));
    let sum = start.checked_add(day).and_then(|date| date.checked_add(month));
    assert_eq!(sum, Ok(read("2000-04-30")));
    let sum = start.checked_add(month).and_then(|date| date.checked_add(day));
    assert_eq!(sum, Ok(read("2000-05-01")));
}

#[test]
fn dur_22_the_examples_of_the_recommendation() {
    assert_sums::<DateTime>(&[("2000-01-12T12:13:14Z", "P1Y3M5DT7H10M3.3S", "2001-04-17T19:23:17.3Z")]);
    assert_sums::<GYearMonth>(&[("2000-01", "-P3M", "1999-10")]);
    assert_sums::<Date>(&[("2000-01-12", "PT33H", "2000-01-13")]);
}

#[test]
fn dur_23_a_sum_is_a_value_or_beyond_a_limit() {
    let days = [
        ("2147483647-12-31", "P1D"),
        ("2147483647-01-31", "P11M31D"),
        ("2147483647-12-01", "P1M"),
        ("-2147483648-01-01", "-PT0.00000000000000001S"),
        ("-2147483648-01-31", "-P1M"),
        ("-2147483648-01-01", "P4294967296Y"),
        ("2147483647-12-31", "-P4294967296Y"),
        ("0000-01-01", "P9223372036854775807M"),
        ("0000-01-01", "-P9223372036854775808M"),
    ];
    assert_sums_beyond::<Date>(Limit::Year, &days);
    for (day, duration) in days {
        assert_sums_beyond::<DateTime>(Limit::Year, &[(&format!("{day}T00:00:00"), duration)]);
    }
    assert_sums_beyond::<DateTimeStamp>(
        Limit::Year,
        &[("2147483647-12-31T23:59:59-14:00", "PT1S"), ("-2147483648-01-01T00:00:00+14:00", "-PT1S")],
    );
    assert_sums_beyond::<GYearMonth>(Limit::Year, &[("2147483647-12", "P31D"), ("-2147483648-01", "-PT1S")]);
    assert_sums_beyond::<GYear>(Limit::Year, &[("2147483647", "P1Y"), ("2147483647", "P365D"), ("-2147483648", "-PT1S")]);
    assert_sums::<Date>(&[
        ("2147483647-12-30Z", "P1D", "2147483647-12-31Z"),
        ("-2147483648-01-02", "-P1D", "-2147483648-01-01"),
        ("-2147483648-01-01", "P4294967295Y11M", "2147483647-12-01"),
        ("2147483647-12-31", "-P4294967295Y11M30D", "-2147483648-01-01"),
    ]);

    let fine = "PT0.0000000001S";
    assert_sums_beyond::<DateTime>(
        Limit::SecondFraction,
        &[
            ("2000-01-01T00:00:00", fine),
            ("2000-01-01T00:00:00.5", "-PT0.5000000001S"),
            // Both sums lie in the first year, and their second is the only thing that has no place.
            ("-2147483648-01-01T00:00:00.5", "-PT0.0000000001S"),
            ("-2147483648-01-01T00:00:01.5", "-PT1.4999999991S"),
        ],
    );
    assert_sums_beyond::<DateTimeStamp>(Limit::SecondFraction, &[("2000-01-01T00:00:00Z", fine)]);
    assert_sums_beyond::<Time>(
        Limit::SecondFraction,
        &[("00:00:00", fine), ("23:59:59", "PT0.99999999999999999999999999999999999999S")],
    );

    // The length of the standard library has whole nanoseconds, so it always leads from one time to another.
    let sum = read::<Time>("00:00:00").wrapping_add(time::Duration::MAX);
    assert_eq!(sum, Ok(read("07:00:15.999999999")));
}

#[test]
fn a_duration_of_any_size_leads_to_its_date_without_a_loop() {
    // 2^63 − 1 seconds after 1970-01-01T00:00:00Z it is 15:30:07 on 4 December 292277026596, and 2^63 seconds before it
    // 08:29:52 on 27 January −292277022657.
    let (later, before) = ("PT9223372036854775807S", "-PT9223372036854775808S");
    assert_sums::<Time>(&[("00:00:00", later, "15:30:07"), ("00:00:00", before, "08:29:52")]);

    // The longest durations, reduced by hand to what is left of whole days.
    let longest = "PT340282366920938463463374607431768211455S";
    assert_sums::<Time>(&[("00:00:00", longest, "08:04:15"), ("00:00:00", &format!("-{longest}"), "15:55:45")]);

    // 146,097 days are 400 years.
    assert_sums::<DateTime>(&[
        ("2000-02-29T01:02:03.4", "P765968308875D", "2097152000-02-29T01:02:03.4"),
        ("2000-02-29T01:02:03.4", "P2097150000Y", "2097152000-02-29T01:02:03.4"),
        ("2097152000-02-29T01:02:03.4", "-P765968308875D", "2000-02-29T01:02:03.4"),
    ]);
}
