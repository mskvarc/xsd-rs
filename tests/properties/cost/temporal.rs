//! The dates, the times and the durations.

use crate::cost::{assert_check, assert_linear, digits};
use xsd_rs::temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GYear, GYearMonth, Time, YearMonthDuration};

#[test]
fn checking_a_date_or_a_time_is_linear() {
    assert_check::<DateTime>(|length| format!("{0}-02-28T12:00:00.{0}Z", digits(length / 2)));
    assert_check::<DateTimeStamp>(|length| format!("-{0}-02-28T24:00:00.{1}-14:00", digits(length / 2), "0".repeat(length / 2)));
    assert_check::<Date>(|length| format!("{}-12-31", digits(length)));
    assert_check::<Time>(|length| format!("23:59:59.{}", digits(length)));
    assert_check::<GYear>(digits);
    assert_check::<GYearMonth>(|length| format!("{}-01", digits(length)));
    assert_check::<Duration>(|length| format!("P{0}YT{0}S", digits(length / 2)));
    assert_check::<YearMonthDuration>(|length| format!("P{}M", digits(length)));
    assert_check::<DayTimeDuration>(|length| format!("PT0.{}S", digits(length)));
}

#[test]
fn reading_a_date_or_a_time_is_linear() {
    let zeros = |length| format!("2002-02-28T12:00:00.5{}Z", "0".repeat(length));
    assert_linear("reading a fraction", |text: &String| assert!(xsd_rs::parse::<DateTime>(text).is_ok()), zeros);
    let end = |length| format!("24:00:00.{}", "0".repeat(length));
    assert_linear("reading the end of a day", |text: &String| assert!(xsd_rs::parse::<Time>(text).is_ok()), end);
    // The value is beyond a limit, which the whole literal has to show.
    let year = |length| format!("{}-12-31", digits(length));
    assert_linear("refusing a year", |text: &String| assert!(xsd_rs::parse::<Date>(text).is_err()), year);
    let fraction = |length| format!("12:00:00.{}", digits(length));
    assert_linear("refusing a fraction", |text: &String| assert!(xsd_rs::parse::<Time>(text).is_err()), fraction);
}

#[test]
fn reading_a_duration_is_linear() {
    let zeros = |length| format!("P{0}1Y{0}2M{0}3DT{0}4H{0}5M{0}6.7{0}S", "0".repeat(length / 7));
    assert_linear("reading zeros", |text: &String| assert!(xsd_rs::parse::<Duration>(text).is_ok()), zeros);
    // The values are beyond a limit, which the whole literal has to show.
    let years = |length| format!("-P{}Y", digits(length));
    assert_linear(
        "refusing years",
        |text: &String| assert!(xsd_rs::parse::<YearMonthDuration>(text).is_err()),
        years,
    );
    let seconds = |length| format!("PT{0}.{0}S", digits(length / 2));
    assert_linear(
        "refusing seconds",
        |text: &String| assert!(xsd_rs::parse::<DayTimeDuration>(text).is_err()),
        seconds,
    );
}
