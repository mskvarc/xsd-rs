//! The months and the seconds of a value, and their limits.

use crate::expectations::{assert_beyond, assert_literals_beyond, assert_no_value, read};
use std::{
    collections::HashSet,
    hash::{BuildHasher, RandomState},
};
use xsd_rs::{
    Datatype,
    Value,
    XsdType,
    error::{ErrorKind, Limit},
    numeric::Decimal,
    temporal::{DayTimeDuration, Duration, YearMonthDuration},
};

/// Asserts the months and the seconds of the duration that a literal denotes, and that a constructor makes the same value.
fn assert_value(literal: &str, months: i128, seconds: &str) {
    let duration = read::<Duration>(literal);
    assert_eq!((duration.total_months(), duration.total_seconds()), (months, read(seconds)), "{literal:?}");
    let built = Duration::from_months_and_seconds(months, read::<Decimal>(seconds)).unwrap();
    assert!(built.identical(&duration), "{literal:?}");
}

#[test]
fn dur_1_the_months_and_the_seconds_have_one_sign() {
    assert_value("P1Y2M", 14, "0");
    assert_value("P1DT2H3M4.5S", 0, "93784.5");
    assert_value("-P1M", -1, "0");
    assert_value("-P1Y2M3DT4H5M6.7S", -14, "-273906.7");
    assert_no_value(Duration::from_months_and_seconds(1, -1));
    assert_no_value(Duration::from_months_and_seconds(-1, 1));
    assert_no_value(Duration::from_months_and_seconds(i128::MAX, read::<Decimal>("-0.5")));
    assert_no_value(Duration::from_months_and_seconds(i128::MIN, read::<Decimal>("0.5")));
}

#[test]
fn dur_6_the_fields_add_up() {
    assert_value("P2Y3M4DT5H6M7.008S", 27, "363967.008");
    assert_value("P13M", 13, "0");
    assert_value("P0Y36M", 36, "0");
    assert_value("PT36H", 0, "129600");
    assert_value("P1DT25H61M61S", 0, "180121");
    assert_value("P001Y02MT003.0400S", 14, "3.04");
}

#[test]
fn dur_7_a_sign_changes_both_numbers_and_never_zero() {
    for (literal, months, seconds) in [("P1Y2M", 14, "0"), ("P3DT0.25S", 0, "259200.25"), ("P1M1D", 1, "86400")] {
        assert_value(literal, months, seconds);
        assert_value(&format!("-{literal}"), -months, &format!("-{seconds}"));
    }
    let zero = read::<Duration>("PT0S");
    for literal in ["-PT0S", "P0Y", "-P0Y0M0DT0H0M0.0S", "P0M"] {
        assert!(read::<Duration>(literal).identical(&zero), "{literal:?}");
    }
    assert_eq!((zero.total_months(), zero.total_seconds()), (0, Decimal::from(0)));
}

#[test]
fn dur_13_equal_durations_have_the_same_months_and_seconds() {
    let hashes = RandomState::new();
    for (literal, same) in [("P1Y", "P12M"), ("P1D", "PT24H"), ("PT60S", "PT1M"), ("-P1Y1D", "-P12MT1440M"), ("PT0S", "P0Y")] {
        let (duration, other) = (read::<Duration>(literal), read::<Duration>(same));
        assert!(duration == other && duration.identical(&other), "{literal} and {same}");
        assert_eq!(hashes.hash_one(duration), hashes.hash_one(other), "{literal} and {same}");
    }
    let different = ["P1M", "P30D", "P31D", "-P1M", "P12M", "P365D", "PT0S", "PT0.1S", "P400Y", "P146097D"];
    assert_eq!(different.map(read::<Duration>).into_iter().collect::<HashSet<_>>().len(), different.len());
}

#[test]
fn dur_17_the_months_and_the_seconds_have_a_limit() {
    // 12 × 1,537,228,672,809,129,301 + 3 is 2^64 − 1.
    for literal in [
        "P18446744073709551615M",
        "-P1537228672809129301Y3M",
        "P00000000000000000000000018446744073709551615M",
    ] {
        assert_eq!(read::<Duration>(literal).total_months().unsigned_abs(), u64::MAX.into(), "{literal:?}");
        assert_eq!(read::<YearMonthDuration>(literal).total_months().unsigned_abs(), u64::MAX.into(), "{literal:?}");
    }
    let months = [
        "P18446744073709551616M",
        "-P1537228672809129301Y4M",
        "P99999999999999999999999999999999999999999999Y",
    ];
    assert_literals_beyond::<Duration>(Limit::DurationMonths, &months);
    assert_literals_beyond::<YearMonthDuration>(Limit::DurationMonths, &months);
    let beyond = i128::from(u64::MAX) + 1;
    assert_beyond(Limit::DurationMonths, Duration::from_months_and_seconds(beyond, 0));
    assert_beyond(Limit::DurationMonths, YearMonthDuration::from_months(-beyond));

    let (most, more) = ("340282366920938463463374607431768211455", "340282366920938463463374607431768211456");
    let zeros = "0".repeat(37);
    let point = |digits: &str| {
        let (integer, fraction) = digits.split_at(1);
        format!("{integer}.{fraction}")
    };
    let held = [
        most.to_owned(),
        point(most),
        format!("0.{zeros}1"),
        format!("1.{zeros}00000"),
        format!("{zeros}{most}.0"),
    ];
    for seconds in held {
        let literal = format!("-PT{seconds}S");
        assert_eq!(read::<DayTimeDuration>(&literal).total_seconds(), read(&format!("-{seconds}")), "{literal:?}");
        assert_value(&literal, 0, &format!("-{seconds}"));
    }
    for seconds in [more.to_owned(), point(more), format!("0.{zeros}01"), format!("{most}.5")] {
        let literals = [format!("PT{seconds}S"), format!("-P0DT{seconds}S")];
        let literals = literals.each_ref().map(String::as_str);
        assert_literals_beyond::<Duration>(Limit::DurationSeconds, &literals);
        assert_literals_beyond::<DayTimeDuration>(Limit::DurationSeconds, &literals);
        assert_beyond(Limit::DurationSeconds, Duration::from_months_and_seconds(0, read::<Decimal>(&seconds)));
        assert_beyond(Limit::DurationSeconds, DayTimeDuration::from_seconds(read::<Decimal>(&seconds)));
    }
    // A day less is 86,400 seconds less.
    assert_eq!(read::<Duration>("P1DT340282366920938463463374607431768125055S").total_seconds(), read(most));
    assert_literals_beyond::<Duration>(Limit::DurationSeconds, &["P1DT340282366920938463463374607431768125056S", &format!("P{most}D")]);

    // Section 5.4 asks for these at least.
    for literal in ["P9999Y11M", "-P9999Y11M"] {
        assert_eq!(read::<Duration>(literal).total_months().abs(), 119_999, "{literal:?}");
    }
    assert_value("P366D", 0, "31622400");
    assert_value("-P365DT23H59M59.999S", 0, "-31622399.999");
    // The grammar comes first.
    let error = xsd_rs::parse::<Duration>("P99999999999999999999999Y1").unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(26)));
}

#[test]
fn ymd_1_a_value_is_a_duration_without_seconds() {
    assert_eq!(Datatype::YearMonthDuration.base_type(), Some(Datatype::Duration));
    for months in [i128::from(u64::MAX), 14, 0, -1] {
        let narrow = YearMonthDuration::from_months(months).unwrap();
        let duration = Duration::from(narrow);
        assert_eq!(
            (narrow.total_months(), duration.total_months(), duration.total_seconds()),
            (months, months, Decimal::from(0))
        );
        assert_eq!(YearMonthDuration::try_from(duration), Ok(narrow));
    }
    assert_no_value(YearMonthDuration::try_from(read::<Duration>("P1YT0.1S")));
    assert_no_value(YearMonthDuration::try_from(read::<Duration>("P1D")));
}

#[test]
fn ymd_3_the_value_is_that_of_the_same_duration() {
    for literal in ["P1Y", "P1Y2M", "P14M", "-P1M", "P0Y", "-P01Y13M"] {
        assert_eq!(Duration::from(read::<YearMonthDuration>(literal)), read(literal), "{literal:?}");
    }
}

#[test]
fn dtd_1_a_value_is_a_duration_without_months() {
    assert_eq!(Datatype::DayTimeDuration.base_type(), Some(Datatype::Duration));
    for seconds in ["340282366920938463463374607431768211455", "93784.5", "0", "-0.001"].map(read::<Decimal>) {
        let narrow = DayTimeDuration::from_seconds(seconds.clone()).unwrap();
        let duration = Duration::from(narrow);
        assert_eq!(
            (narrow.total_seconds(), duration.total_months(), duration.total_seconds()),
            (seconds.clone(), 0, seconds)
        );
        assert_eq!(DayTimeDuration::try_from(duration), Ok(narrow));
    }
    assert_no_value(DayTimeDuration::try_from(read::<Duration>("P1M1D")));
    assert_no_value(DayTimeDuration::try_from(read::<Duration>("-P1Y")));
}

#[test]
fn dtd_3_the_value_is_that_of_the_same_duration() {
    for literal in ["P1D", "PT1H", "P1DT1H1M1.5S", "-PT1S", "PT0S", "-P0D", "PT0000090M"] {
        assert_eq!(Duration::from(read::<DayTimeDuration>(literal)), read(literal), "{literal:?}");
    }
}

#[test]
fn dtd_7_both_narrower_datatypes_have_the_zero_duration() {
    let (months, seconds) = (read::<YearMonthDuration>("P0M"), read::<DayTimeDuration>("PT0S"));
    assert!(Duration::from(months).identical(&Duration::from(seconds)));
    assert!(YearMonthDuration::try_from(Duration::from(seconds)).is_ok_and(|zero| zero.identical(&months)));
    assert!(DayTimeDuration::try_from(Duration::from(months)).is_ok_and(|zero| zero.identical(&seconds)));
    let (months, seconds) = (Value::from(months), Value::from(seconds));
    assert!(months.identical(&seconds) && months == seconds);
    assert_eq!((months.identity_key(), months.equality_key()), (seconds.identity_key(), seconds.equality_key()));
}
