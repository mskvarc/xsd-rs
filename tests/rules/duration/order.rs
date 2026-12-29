//! The partial order of all durations, and the total order of the two narrower datatypes.

use crate::expectations::{EQUAL, GREATER, INCOMPARABLE, LESS, assert_order, read};
use std::cmp::Ordering;
use xsd_rs::{
    Datatype,
    facet::Ordered,
    temporal::{DateTime, DayTimeDuration, Duration, YearMonthDuration},
};

/// The order of the four pairs of sums that section 3.3.6.1 asks for, when all of them have one.
fn order_of_sums(duration: Duration, other: Duration) -> Option<Ordering> {
    let dates = ["1696-09-01T00:00:00Z", "1697-02-01T00:00:00Z", "1903-03-01T00:00:00Z", "1903-07-01T00:00:00Z"];
    let [first, rest @ ..] = dates.map(|date| {
        let date = read::<DateTime>(date);
        let sums = (date.checked_add(duration).unwrap(), date.checked_add(other).unwrap());
        sums.0.partial_cmp(&sums.1)
    });
    first.filter(|_| rest.iter().all(|order| *order == first))
}

/// Durations of months, the longest number of days that is always shorter, and the shortest one that is always longer.
const MONTHS: [(&str, u32, u32); 7] = [
    // 28 to 31 days.
    ("P1M", 27, 32),
    // 59 to 62 days.
    ("P2M", 58, 63),
    // 150 to 153 days.
    ("P5M", 149, 154),
    // 365 and 366 days.
    ("P1Y", 364, 367),
    // 1,460 days across February 1700, and 1,461 days across February 1904.
    ("P4Y", 1459, 1462),
    // 36,524 and 36,525 days.
    ("P100Y", 36_523, 36_526),
    ("P400Y", 146_096, 146_098),
];

#[test]
fn dur_14_the_order_is_that_of_four_sums() {
    for (months, shorter, longer) in MONTHS {
        for days in shorter - 3..=longer + 3 {
            let order = if days <= shorter {
                GREATER
            } else if days >= longer {
                LESS
            } else {
                INCOMPARABLE
            };
            let days = format!("P{days}D");
            assert_order::<Duration>(&[(months, order, &days)]);
            assert_order::<Duration>(&[(&format!("-{months}"), order.map(Ordering::reverse), &format!("-{days}"))]);
            // 146,097 days reach the same dates as 400 years, and are no equal duration.
            let sums = order_of_sums(read(months), read(&days));
            assert_eq!(sums.filter(|order| order.is_ne()), order, "{months} and {days}");
        }
    }
    assert_order::<Duration>(&[
        ("P400Y", INCOMPARABLE, "P146097D"),
        ("P1Y2M3DT4H5M6S", LESS, "P1Y2M3DT4H5M6.1S"),
        ("P1M", GREATER, "P27DT23H59M59.999S"),
        ("P1MT1S", INCOMPARABLE, "P31DT1S"),
        ("P1MT1S", GREATER, "P28D"),
        ("-P1M", LESS, "PT0S"),
        ("-P1D", LESS, "P1M"),
        ("P12M", EQUAL, "P1Y"),
        ("PT0S", EQUAL, "-P0Y"),
    ]);
}

#[test]
fn dur_15_a_month_is_neither_30_nor_31_days() {
    assert_order::<Duration>(&[("P1M", INCOMPARABLE, "P30D"), ("P1M", INCOMPARABLE, "P31D")]);
}

#[test]
fn dur_24_durations_of_any_size_are_compared_and_added() {
    let (months, seconds) = ("P18446744073709551615M", "PT340282366920938463463374607431768211455S");
    assert_order::<Duration>(&[
        ("PT9223372036854775807S", LESS, "P768614336404564650Y"),
        (months, LESS, seconds),
        (&format!("-{months}"), GREATER, &format!("-{seconds}")),
        (&format!("-{months}"), LESS, seconds),
        (months, GREATER, "P18446744073709551614M"),
        // These months are 3,843,071,682,022,823 cycles of 400 years, each of 146,097 days.
        ("P18446744073709550400M", INCOMPARABLE, "P561461243528488371831D"),
        ("P18446744073709550400M", GREATER, "P561461243528488371830D"),
        ("P18446744073709550400M", LESS, "P561461243528488371832D"),
    ]);
    // An addition is as quick as a comparison, and its sums are in another test.
    let start = read::<DateTime>("2000-01-01T00:00:00Z");
    for duration in [months, seconds, "PT9223372036854775807S", "P768614336404564650Y"] {
        assert!(start.checked_add(read::<Duration>(duration)).is_err(), "{duration}");
        assert!(start.checked_add(read::<Duration>(&format!("-{duration}"))).is_err(), "-{duration}");
    }
}

#[test]
fn ymd_6_every_two_values_are_ordered_by_their_months() {
    let sorted = ["-P1537228672809129301Y3M", "-P1Y1M", "-P1Y", "-P11M", "P0M", "P1M", "P11M", "P1Y", "P2Y"];
    let mut durations = sorted.map(read::<YearMonthDuration>);
    durations.reverse();
    durations.sort();
    assert_eq!(durations.map(|duration| duration.to_string()), sorted);
    assert_order::<YearMonthDuration>(&[("P1Y", LESS, "P13M"), ("P12M", EQUAL, "P1Y"), ("-P1M", LESS, "P0M")]);
    assert_eq!(Datatype::YearMonthDuration.ordered(), Some(Ordered::Partial));
}

#[test]
fn dtd_5_every_two_values_are_ordered_by_their_seconds() {
    let sorted = ["-P2D", "-PT1.5S", "-PT1S", "-PT0.999S", "PT0S", "PT0.5S", "PT0.51S", "P1D", "P1DT1H"];
    let mut durations = sorted.map(read::<DayTimeDuration>);
    durations.reverse();
    durations.sort();
    assert_eq!(durations.map(|duration| duration.to_string()), sorted);
    assert_order::<DayTimeDuration>(&[("P1D", LESS, "PT25H"), ("PT24H", EQUAL, "P1D"), ("-PT1S", LESS, "PT0S")]);
    assert_eq!(Datatype::DayTimeDuration.ordered(), Some(Ordered::Partial));
}
