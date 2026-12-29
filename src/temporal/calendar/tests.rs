use crate::temporal::calendar::{CalendarDate, days_in_month};
use alloc::vec::Vec;

/// The date with these numbers.
fn date(year: i64, month: u8, day: u8) -> CalendarDate {
    CalendarDate { year, month, day }
}

/// The number of days from 1 January 1970 to a date.
fn since_1970(date: CalendarDate) -> i64 {
    date.day_number() - self::date(1970, 1, 1).day_number()
}

/// Asserts the number of a date, counted from 1 January 1970, in both directions.
fn assert_day(date: CalendarDate, expected: i64) {
    assert_eq!(since_1970(date), expected, "{date:?}");
    assert_eq!(CalendarDate::from_day_number(date.day_number().cast_unsigned()), date);
}

/// The day after a date, by the lengths of the months alone.
fn next(CalendarDate { year, month, day }: CalendarDate) -> CalendarDate {
    if day < days_in_month(year, month) {
        date(year, month, day + 1)
    } else if month < 12 {
        date(year, month + 1, 1)
    } else {
        date(year + 1, 1, 1)
    }
}

/// The day before a date, by the lengths of the months alone.
fn previous(CalendarDate { year, month, day }: CalendarDate) -> CalendarDate {
    if day > 1 {
        date(year, month, day - 1)
    } else if month > 1 {
        date(year, month - 1, days_in_month(year, month - 1))
    } else {
        date(year - 1, 12, 31)
    }
}

/// Day 0 of the modified Julian count, in days from 1 January 1970.
const MODIFIED_JULIAN: i64 = -40_587;

#[test]
fn known_days_have_their_numbers() {
    // 17 November 1858 is day 0 of the modified Julian count.
    assert_day(date(1858, 11, 17), MODIFIED_JULIAN);
    assert_day(date(1995, 9, 27), MODIFIED_JULIAN + 49_987);
    assert_day(date(1, 1, 1), MODIFIED_JULIAN - 678_575);
    assert_day(date(0, 1, 1), MODIFIED_JULIAN - 678_941);
    assert_day(date(-1, 12, 31), MODIFIED_JULIAN - 678_942);
    assert_day(date(1970, 1, 1), 0);
}

#[test]
fn days_far_from_1970_have_their_numbers() {
    // The first and the last day that `java.time` has.
    assert_day(date(999_999_999, 12, 31), 365_241_780_471);
    assert_day(date(-999_999_999, 1, 1), -365_243_219_162);
    // 5,368,709 cycles of 400 years and 47 years with 11 leap days lie between 31 December of these two years.
    assert_day(date(2_147_483_647, 12, 31), 5_368_709 * 146_097 + 47 * 365 + 11 + since_1970(date(0, 12, 31)));
    // The cycles before 1 January of the year −48, and 48 years with 12 leap days from there to the year 0.
    assert_day(date(-2_147_483_648, 1, 1), -5_368_709 * 146_097 - 48 * 365 - 12 + since_1970(date(0, 1, 1)));
}

#[test]
fn the_days_follow_each_other_without_a_gap() {
    let mut day = date(0, 1, 1);
    for number in since_1970(day)..700_000 {
        assert_day(day, number);
        day = next(day);
    }
    let mut day = date(0, 1, 1);
    for number in (-2_000_000..=since_1970(day)).rev() {
        assert_day(day, number);
        day = previous(day);
    }
}

#[test]
fn the_days_follow_each_other_at_the_ends_of_the_range() {
    for mut day in [
        date(-2_147_483_648, 1, 1),
        date(-1_000_000_000, 1, 1),
        date(1_000_000_000, 1, 1),
        date(2_147_482_800, 1, 1),
    ] {
        let first = since_1970(day);
        // 800 years have two leap days of a century, and six centuries without one.
        for number in first..first + 292_194 {
            assert_day(day, number);
            day = next(day);
        }
    }
}

#[test]
fn a_month_has_the_days_of_the_recommendation() {
    let days = |year| (1..=12).map(|month| days_in_month(year, month)).collect::<Vec<_>>();
    assert_eq!(days(2001), [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]);
    assert_eq!(days(2000), [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]);
    for leap_year in [-400, -4, 0, 4, 1972, 2400, 2_147_483_644] {
        assert_eq!(days_in_month(leap_year, 2), 29, "{leap_year}");
    }
    for common_year in [-100, -3, -1, 1, 1900, 2100, 2_147_483_647] {
        assert_eq!(days_in_month(common_year, 2), 28, "{common_year}");
    }
}
