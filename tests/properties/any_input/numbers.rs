//! The constructors and the sums of the dates, times, durations and decimals, at the ends of every number.

use std::{fmt::Display, hint::black_box};
use xsd_rs::{
    Error,
    numeric::{Decimal, Double, Float, Integer},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, TimezoneOffset, YearMonthDuration},
};

/// The ends of the numbers that a year is given as and is held as, and years around them.
const YEARS: [i64; 12] = [
    i64::MIN,
    i64::MIN + 1,
    -2_147_483_649,
    -2_147_483_648,
    -1,
    0,
    1,
    2_000,
    2_147_483_647,
    2_147_483_648,
    i64::MAX - 1,
    i64::MAX,
];

/// Parts of a date or a time, on both sides of what a calendar and a clock have.
const PARTS: [u8; 9] = [0, 1, 2, 12, 13, 24, 31, 60, 255];

/// Every offset, and none.
fn offsets() -> Vec<Option<TimezoneOffset>> {
    [i16::MIN, -841, -840, -1, 0, 1, 840, 841, i16::MAX].map(TimezoneOffset::from_minutes).to_vec()
}

/// Gives a value the offset, or takes its own away for `None`. The types have no trait in common, so this is no function.
macro_rules! at_offset {
    ($value:expr, $offset:expr) => {
        match $offset {
            Some(offset) => $value.replace_timezone_offset(offset),
            None => $value.without_timezone_offset(),
        }
    };
}

/// The longest durations of both signs, short ones, and none.
fn durations() -> Vec<Duration> {
    let months = [i128::MIN, -i128::from(u64::MAX), -1, 0, 1, i128::from(u64::MAX), i128::MAX];
    let seconds = [i128::MIN, i128::MIN + 1, -86_400, -1, 0, 1, 86_400, i128::MAX - 1, i128::MAX];
    let pairs = months.into_iter().flat_map(|months| seconds.map(|seconds| (months, seconds)));
    let fractions = pairs.flat_map(|(months, seconds)| [0, 9, 38, 100_000, u32::MAX].map(|scale| (months, Decimal::new(seconds, scale))));
    fractions
        .filter_map(|(months, seconds)| Duration::from_months_and_seconds(months, seconds.ok()?).ok())
        .collect()
}

/// Writes the value, or the error, and keeps the value.
fn written<T: Copy + Display>(value: Result<T, Error>) -> Option<T> {
    black_box(value.as_ref().map_or_else(ToString::to_string, ToString::to_string));
    value.ok()
}

#[test]
fn cost_8_no_number_makes_a_constructor_or_a_sum_panic() {
    let (offsets, durations) = (offsets(), durations());
    assert!(durations.len() > 20, "only {} durations", durations.len());
    let mut sums = 0;
    for (index, year) in YEARS.into_iter().enumerate() {
        for month in PARTS {
            for day in PARTS {
                let offset = offsets[(index + usize::from(day)) % offsets.len()];
                let dates = written(Date::new(year, month, day)).map(|date| at_offset!(date, offset));
                let instant = DateTime::new(year, month, day, month, day, day).and_then(|instant| instant.with_nanosecond(u32::from(day) << 24));
                let stamp = DateTimeStamp::new(year, month, day, day, month, month, offset.unwrap_or(TimezoneOffset::UTC));
                let instants = [
                    written(instant).map(|instant| at_offset!(instant, offset)),
                    written(DateTime::new(year, month, day, 24, 0, 0)),
                ];
                let months = written(GYearMonth::new(year, month)).map(|month| at_offset!(month, offset));
                let years = written(GYear::new(year)).map(|year| at_offset!(year, offset));
                let stamp = written(stamp);
                for duration in &durations {
                    let found = [
                        dates.and_then(|date| written(date.checked_add(*duration))).is_some(),
                        instants.into_iter().flatten().any(|instant| written(instant.checked_add(*duration)).is_some()),
                        stamp.and_then(|stamp| written(stamp.checked_add(*duration))).is_some(),
                        months.and_then(|month| written(month.checked_add(*duration))).is_some(),
                        years.and_then(|year| written(year.checked_add(*duration))).is_some(),
                    ];
                    sums += found.into_iter().filter(|found| *found).count();
                    black_box((
                        dates.and_then(|date| written(date.checked_sub(*duration))),
                        instants.into_iter().flatten().any(|instant| written(instant.checked_sub(*duration)).is_some()),
                        stamp.and_then(|stamp| written(stamp.checked_sub(*duration))),
                        months.and_then(|month| written(month.checked_sub(*duration))),
                        years.and_then(|year| written(year.checked_sub(*duration))),
                    ));
                }
            }
        }
    }
    assert!(sums > 10_000, "only {sums} sums");
}

#[test]
fn cost_8_no_number_makes_a_part_of_a_calendar_or_a_clock_panic() {
    // A time takes the durations without months.
    let durations = durations()
        .into_iter()
        .filter_map(|duration| DayTimeDuration::try_from(duration).ok())
        .collect::<Vec<_>>();
    assert!(durations.len() > 5, "only {} durations", durations.len());
    for (index, first) in PARTS.into_iter().enumerate() {
        for second in PARTS {
            let offset = offsets()[(index + usize::from(second)) % 9];
            let time = written(Time::new(first, second, second)).map(|time| at_offset!(time, offset));
            black_box(time.and_then(|time| written(time.with_nanosecond(u32::MAX))));
            black_box(written(GDay::new(first)).map(|day| at_offset!(day, offset)));
            black_box(written(GMonth::new(first)).map(|month| at_offset!(month, offset)));
            black_box(written(GMonthDay::new(first, second)).map(|day| at_offset!(day, offset)));
            for duration in &durations {
                black_box(time.map(|time| (written(time.wrapping_add(*duration)), written(time.wrapping_sub(*duration)))));
            }
        }
    }
}

#[test]
fn cost_8_no_number_makes_a_conversion_panic() {
    for number in [i128::MIN, i128::MIN + 1, -1, 0, 1, i128::MAX] {
        black_box(YearMonthDuration::from_months(number).map(|duration| duration.to_string()).is_ok());
        for scale in [0, 1, 38, 39, 131_072, u32::MAX] {
            let Ok(decimal) = Decimal::new(number, scale) else { continue };
            black_box(DayTimeDuration::from_seconds(decimal.clone()).map(|duration| duration.to_string()).is_ok());
            black_box((decimal.to_string(), Integer::try_from(decimal.clone()).is_ok(), decimal));
        }
    }
    for bits in [0, 1, 0x7fff_ffff, 0x7f80_0000, 0x7f80_0001, 0x7f7f_ffff, 0x8000_0000, u32::MAX] {
        black_box(Float::from(f32::from_bits(bits)).to_string());
        let double = f64::from_bits(u64::from(bits) << 32 | u64::from(bits));
        black_box(Double::from(double).to_string());
    }
}

#[test]
fn cost_8_no_two_durations_and_no_two_dates_make_a_difference_panic() {
    let durations = durations();
    let mut sums = 0;
    for one in &durations {
        for other in &durations {
            sums += usize::from(written(one.checked_add(*other)).is_some());
            sums += usize::from(written(one.checked_sub(*other)).is_some());
        }
    }
    assert!(sums > durations.len(), "only {sums} sums");
    let ends = [i64::from(i32::MIN), -1, 0, 1, i64::from(i32::MAX)];
    let instants = ends.into_iter().filter_map(|year| written(DateTime::new(year, 1, 1, 0, 0, 0)));
    // The first of two values can have the smaller fraction and the larger one, and the seconds can be the same.
    let instants = instants.flat_map(|instant| {
        [0, 1, 999_999_999]
            .into_iter()
            .filter_map(move |fraction| written(instant.with_nanosecond(fraction)))
    });
    let instants = instants.flat_map(|instant| offsets().into_iter().map(move |offset| at_offset!(instant, offset)));
    let instants = instants.collect::<Vec<_>>();
    let mut differences = 0;
    for one in &instants {
        for other in &instants {
            differences += usize::from(written(one.since(*other)).is_some());
            black_box((written(one.date().since(other.date())), written(one.time().since(other.time()))));
        }
    }
    assert!(differences > instants.len(), "only {differences} differences");
}
