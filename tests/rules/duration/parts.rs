//! The parts of a duration, and the durations of so many of one unit.

use crate::expectations::{assert_beyond, read};
use std::fmt::Debug;
use xsd_rs::{
    Error,
    XsdType,
    error::Limit,
    numeric::Decimal,
    temporal::{DayTimeDuration, Duration, YearMonthDuration},
};

/// Asserts the six parts of the duration that each literal denotes, and those that the derived datatypes give for one of theirs.
fn assert_parts(rows: &[(&str, [i128; 5], &str)]) {
    for (literal, [years, months, days, hours, minutes], seconds) in rows {
        let seconds: Decimal = read(seconds);
        let duration: Duration = read(literal);
        assert_eq!((duration.years(), duration.months()), (*years, *months), "{literal}");
        assert_eq!((duration.days(), duration.hours(), duration.minutes()), (*days, *hours, *minutes), "{literal}");
        assert_eq!(duration.seconds(), seconds, "{literal}");
        if let Ok(duration) = YearMonthDuration::try_from(duration) {
            assert_eq!((duration.years(), duration.months()), (*years, *months), "{literal}");
        }
        if let Ok(duration) = DayTimeDuration::try_from(duration) {
            assert_eq!((duration.days(), duration.hours(), duration.minutes()), (*days, *hours, *minutes), "{literal}");
            assert_eq!(duration.seconds(), seconds, "{literal}");
        }
    }
}

#[test]
fn dur_27_the_parts_are_those_of_the_functions_of_xpath() {
    assert_parts(&[
        // The examples of sections 10.5.1 to 10.5.6.
        ("P20Y15M", [21, 3, 0, 0, 0], "0"),
        ("-P15M", [-1, -3, 0, 0, 0], "0"),
        ("-P20Y18M", [-21, -6, 0, 0, 0], "0"),
        ("-P2DT15H", [0, 0, -2, -15, 0], "0"),
        ("P3DT10H", [0, 0, 3, 10, 0], "0"),
        ("P3DT55H", [0, 0, 5, 7, 0], "0"),
        ("P3Y5M", [3, 5, 0, 0, 0], "0"),
        ("P3DT12H32M12S", [0, 0, 3, 12, 32], "12"),
        ("PT123H", [0, 0, 5, 3, 0], "0"),
        ("-P5DT12H30M", [0, 0, -5, -12, -30], "0"),
        ("P3DT10H12.5S", [0, 0, 3, 10, 0], "12.5"),
        ("-PT256S", [0, 0, 0, 0, -4], "-16"),
        // Both numbers at once.
        ("P1Y2M3DT4H5M6.7S", [1, 2, 3, 4, 5], "6.7"),
        ("-P1Y2M3DT4H5M6.7S", [-1, -2, -3, -4, -5], "-6.7"),
        ("PT0S", [0; 5], "0"),
        ("PT59.999S", [0; 5], "59.999"),
        ("-PT0.001S", [0; 5], "-0.001"),
    ]);
}

#[test]
fn dur_27_the_parts_of_the_longest_durations_are_exact() {
    // 2^64 − 1 is 12 × 1,537,228,672,809,129,301 + 3.
    let years = 1_537_228_672_809_129_301;
    // 2^128 − 1 is 86,400 × 3,938,453,320,844,195,178,974,243,141,571,391 + 8 × 3,600 + 4 × 60 + 15.
    let days = 3_938_453_320_844_195_178_974_243_141_571_391;
    let least = format!("0.{}1", "0".repeat(37));
    assert_parts(&[
        ("P18446744073709551615M", [years, 3, 0, 0, 0], "0"),
        ("-P18446744073709551615M", [-years, -3, 0, 0, 0], "0"),
        ("PT340282366920938463463374607431768211455S", [0, 0, days, 8, 4], "15"),
        ("-PT340282366920938463463374607431768211455S", [0, 0, -days, -8, -4], "-15"),
        // The same digits with a point in several places, and the smallest duration.
        (
            "PT340.282366920938463463374607431768211455S",
            [0, 0, 0, 0, 5],
            "40.282366920938463463374607431768211455",
        ),
        (
            "PT3.40282366920938463463374607431768211455S",
            [0; 5],
            "3.40282366920938463463374607431768211455",
        ),
        (&format!("PT{least}S"), [0; 5], &least),
    ]);
}

/// Asserts that a constructor made the value of this literal.
fn assert_made<T: Debug + XsdType>(made: Result<T, Error>, literal: &str) {
    assert!(made.is_ok_and(|duration| duration.identical(&read(literal))), "{literal}");
}

#[test]
fn dur_28_a_duration_is_made_of_so_many_units() {
    assert_made(YearMonthDuration::from_years(2), "P24M");
    assert_made(YearMonthDuration::from_years(-1), "-P12M");
    assert_made(YearMonthDuration::from_years(0), "P0M");
    assert_made(DayTimeDuration::from_days(3), "PT259200S");
    assert_made(DayTimeDuration::from_days(-1), "-PT86400S");
    assert_made(DayTimeDuration::from_hours(36), "PT129600S");
    assert_made(DayTimeDuration::from_hours(-1), "-PT3600S");
    assert_made(DayTimeDuration::from_minutes(90), "PT5400S");
    assert_made(DayTimeDuration::from_minutes(0), "PT0S");
}

#[test]
fn dur_28_more_units_than_a_duration_holds_are_unsupported() {
    let years = 1_537_228_672_809_129_301_i128;
    assert_made(YearMonthDuration::from_years(years), "P1537228672809129301Y");
    for years in [years + 1, -years - 1, i128::MAX, i128::MIN] {
        assert_beyond(Limit::DurationMonths, YearMonthDuration::from_years(years));
    }
    // The whole days, hours and minutes in 2^128 − 1 seconds.
    let (days, hours, minutes) = (
        3_938_453_320_844_195_178_974_243_141_571_391_i128,
        94_522_879_700_260_684_295_381_835_397_713_392_i128,
        5_671_372_782_015_641_057_722_910_123_862_803_524_i128,
    );
    assert_made(DayTimeDuration::from_days(-days), &format!("-P{days}D"));
    assert_made(DayTimeDuration::from_hours(hours), &format!("PT{hours}H"));
    assert_made(DayTimeDuration::from_minutes(minutes), &format!("PT{minutes}M"));
    assert_beyond(Limit::DurationSeconds, DayTimeDuration::from_days(days + 1));
    assert_beyond(Limit::DurationSeconds, DayTimeDuration::from_hours(-hours - 1));
    assert_beyond(Limit::DurationSeconds, DayTimeDuration::from_minutes(minutes + 1));
    assert_beyond(Limit::DurationSeconds, DayTimeDuration::from_minutes(i128::MIN));
}
