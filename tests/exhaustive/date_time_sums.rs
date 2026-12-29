//! Durations added to dates and times, against section E.3 of the Recommendation with its loops.

use crate::{
    date_time_pairs::Generator,
    date_time_type::DateTimeType,
    plus_duration::PlusDuration,
    seven_properties::{SECOND, SevenProperties},
    share::share,
};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use xsd_rs::{
    Error,
    error::Limit,
    temporal::{Date, DateTime, DateTimeStamp, Duration, GYear, GYearMonth, Time},
};

/// The random sums of one part, and the parts. Those of a debug build are a sample.
const SUMS: (u32, u32) = if cfg!(debug_assertions) { (100, 100) } else { (10_000, 1_000) };

/// The nanoseconds of a day.
const DAY: i128 = 86_400 * SECOND;

/// A duration, whose numbers have one sign.
struct Addend {
    /// The months.
    months: i128,
    /// The seconds in nanoseconds, rounded down.
    nanoseconds: i128,
    /// The duration of the crate.
    duration: Duration,
    /// Whether the seconds have more than nine fraction digits.
    is_finer: bool,
}

impl Addend {
    /// A duration of so many months and seconds that the loops of the section can finish.
    ///
    /// The section takes the months in one step and goes through the months that the seconds reach one by one. Most of the
    /// durations of seconds are therefore below some years, and few are above one cycle of the calendar.
    fn new(random: &mut Generator) -> Addend {
        let months = match random.below(8) {
            0 | 1 => 0,
            2 => i128::from(u64::MAX) - random.number(0..=100),
            3 => random.number(0..=12 << 32),
            4 => 4_800 * random.number(0..=3) + random.number(0..=2),
            _ => random.number(0..=30),
        };
        let days = match random.below(64) {
            0 => 146_097 + random.number(0..=100_000),
            1..=7 => random.number(0..=10_000),
            8..=23 => random.number(0..=800),
            24..=39 => random.number(0..=32),
            _ => 0,
        };
        let seconds = match random.below(4) {
            0 => 0,
            1 => random.number(0..=86_400),
            _ => random.number(0..=3),
        };
        let fraction = match random.below(4) {
            0 => random.number(0..=SECOND - 1),
            1 => 500_000_000,
            _ => 0,
        };
        let is_finer = random.below(16) == 0;
        Addend::of(random, months, days * DAY + seconds * SECOND + fraction, is_finer)
    }

    /// A duration of at most two seconds, whose second is often too fine.
    fn short(random: &mut Generator) -> Addend {
        let nanoseconds = random.number(0..=1) * SECOND + random.number(0..=SECOND);
        let is_finer = random.below(2) == 0;
        Addend::of(random, 0, nanoseconds, is_finer)
    }

    /// A duration of these numbers, either way.
    fn of(random: &mut Generator, months: i128, magnitude: i128, is_finer: bool) -> Addend {
        let is_negative = random.below(2) == 0;
        let (seconds, fraction) = (magnitude / SECOND, magnitude % SECOND);
        let finer = if is_finer { "0000001" } else { "" };
        let sign = if is_negative { "-" } else { "" };
        let literal = format!("{sign}P{months}MT{seconds}.{fraction:09}{finer}S");
        Addend {
            months: if is_negative { -months } else { months },
            nanoseconds: if is_negative { -magnitude - i128::from(is_finer) } else { magnitude },
            duration: xsd_rs::parse(&literal).unwrap(),
            is_finer,
        }
    }

    /// The sum of a value with these properties, or the limits of the crate that it is beyond.
    fn expected(&self, start: SevenProperties) -> Result<SevenProperties, Vec<Limit>> {
        let sum = start.plus_duration(self.months, self.nanoseconds);
        let mut limits = Vec::new();
        if sum.year.is_some_and(|year| i32::try_from(year).is_err()) {
            limits.push(Limit::Year);
        }
        if sum.second.is_some() && self.is_finer {
            limits.push(Limit::SecondFraction);
        }
        if limits.is_empty() { Ok(sum) } else { Err(limits) }
    }
}

/// Asserts that a sum is the expected one, or that its error names one of the limits that it is beyond. Returns the number of
/// these limits.
fn assert_sum<T: DateTimeType>(start: T, addend: &Addend, sum: &Result<T, Error>, expected: &Result<SevenProperties, Vec<Limit>>) -> usize {
    match (sum, expected) {
        (Ok(sum), Ok(expected)) => {
            assert_eq!(sum.properties(), *expected, "{start} + {}", addend.duration);
            // The value holds nothing that its properties do not show.
            assert!(xsd_rs::parse::<T>(&sum.to_string()).is_ok_and(|read| read.identical(sum)), "{sum}");
            0
        }
        (Err(error), Err(limits)) => {
            assert!(
                error.limit().is_some_and(|limit| limits.contains(&limit)),
                "{start} + {} is {error}",
                addend.duration
            );
            limits.len()
        }
        (_, expected) => panic!("{start} + {} is {sum:?} and not {expected:?}", addend.duration),
    }
}

/// Asserts that the crate and the section agree on random sums of values of `T` and durations. `example` is a literal, which has
/// no offset when the datatype has values without one.
fn assert_sums<T: DateTimeType + PlusDuration>(example: &str) {
    let example = xsd_rs::parse::<T>(example).unwrap();
    let (count, parts) = SUMS;
    let beyond = AtomicU64::new(0);
    let taken = share(&format!("sums of {}", T::DATATYPE), parts, |part| {
        let mut generator = Generator::new(part, example);
        for _ in 0..count {
            let (start, properties) = loop {
                let fragments = generator.fragments();
                if let Some(start) = generator.read::<T>(fragments) {
                    break start;
                }
            };
            let addend = Addend::new(&mut generator);
            let sum = start.plus_duration(addend.duration);
            if assert_sum(start, &addend, &sum, &addend.expected(properties)) > 0 {
                beyond.fetch_add(1, Relaxed);
            }
        }
    });
    let (beyond, all) = (beyond.into_inner(), u64::from(count) * u64::from(taken));
    println!("sums of {}: {beyond} of {all} beyond a limit", T::DATATYPE);
    assert!(beyond < all / 2, "{beyond} of {all} sums of {} are beyond a limit", T::DATATYPE);
}

#[test]
fn sums_at_both_ends_of_the_years_agree_with_the_loops() {
    let example = xsd_rs::parse::<DateTime>("2000-01-01T00:00:00").unwrap();
    let mut random = Generator::new(0, example);
    let ends = ["-2147483648-01-01T00:00:00", "2147483647-12-31T23:59:58"].map(|end| xsd_rs::parse::<DateTime>(end).unwrap().properties());
    let mut found = [0; 3];
    for _ in 0..100_000 {
        // Within two seconds of the end.
        let end = ends[usize::from(random.below(2) == 0)];
        let nanoseconds = random.number(0..=1) * SECOND + random.number(0..=SECOND - 1);
        let properties = SevenProperties {
            second: end.second.map(|second| second + nanoseconds),
            ..end
        };
        let start = xsd_rs::parse::<DateTime>(&properties.canonical()).unwrap();
        let addend = Addend::short(&mut random);
        let sum = start.checked_add(addend.duration);
        found[assert_sum(start, &addend, &sum, &addend.expected(properties))] += 1;
    }
    assert!(found.iter().all(|count| *count > 1_000), "{found:?} sums, one limit and two limits");
}

#[test]
fn sums_of_date_time_agree_with_the_loops() {
    assert_sums::<DateTime>("2000-01-01T00:00:00");
}

#[test]
fn sums_of_date_time_stamp_agree_with_the_loops() {
    assert_sums::<DateTimeStamp>("2000-01-01T00:00:00Z");
}

#[test]
fn sums_of_date_agree_with_the_loops() {
    assert_sums::<Date>("2000-01-01");
}

#[test]
fn sums_of_time_agree_with_the_loops() {
    assert_sums::<Time>("00:00:00");
}

#[test]
fn sums_of_g_year_month_agree_with_the_loops() {
    assert_sums::<GYearMonth>("2000-01");
}

#[test]
fn sums_of_g_year_agree_with_the_loops() {
    assert_sums::<GYear>("2000");
}
