//! The nine date and time datatypes (XSD 1.1 Part 2 sections 3.3.7 to 3.3.14 and 3.4.28).

use crate::lexical_spaces::assert_on_slots;
use xsd_rs::temporal::{Date, DateTime, DateTimeStamp, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time};

const YEAR: &str = "-?([1-9][0-9]{3,}|0[0-9]{3})";
/// The years that 4 divides and 100 does not, and those that 400 divides.
const LEAP_YEAR: &str = "-?(([1-9][0-9]+|0[0-9])(0[48]|[2468][048]|[13579][26])|([1-9][0-9]*)?([02468][048]|[13579][26])00)";
const MONTH: &str = "(0[1-9]|1[0-2])";
/// A month and a day that every year has.
const MONTH_AND_DAY: &str = "((0[13578]|1[02])-(0[1-9]|[12][0-9]|3[01])|(0[469]|11)-(0[1-9]|[12][0-9]|30)|02-(0[1-9]|1[0-9]|2[0-8]))";
const TIME: &str = r"(([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\.[0-9]+)?|24:00:00(\.0+)?)";
const OFFSET: &str = r"(Z|(\+|-)((0[0-9]|1[0-3]):[0-5][0-9]|14:00))";

const YEARS: &[&str] = &[
    "2002",
    "-2002",
    "0002",
    "0000",
    "-0000",
    "1900",
    "2000",
    "2004",
    "1",
    "12",
    "123",
    "0",
    "000",
    "01",
    "10000",
    "02002",
    "-1",
    "+2002",
    "20a2",
    "99999",
    "-0001",
    "2147483648",
    "99999999999999999999400",
    "99999999999999999999100",
    "",
];
const FEW_YEARS: &[&str] = &["2002", "-2004", "0000", "1", "012", "10000", "02002", ""];
const MONTHS: &[&str] = &["01", "02", "04", "09", "10", "12", "00", "13", "1", "001", "1a"];
const DAYS: &[&str] = &["01", "09", "10", "28", "29", "30", "31", "00", "32", "1", "3"];
const TIMES: &[&str] = &[
    "13:07:12",
    "00:00:00",
    "23:59:59",
    "24:00:00",
    "24:00:00.0",
    "24:00:00.000",
    "24:00:00.1",
    "24:00:01",
    "25:00:00",
    "12:60:00",
    "12:00:60",
    "12:00:00.",
    "12:00:00.5",
    "12:00:00.123456789012",
    "1:00:00",
    "12:0:00",
    "12:00",
];
const OFFSETS: &[&str] = &[
    "", "Z", "z", "+01:00", "-05:30", "+13:59", "+14:00", "-14:00", "+14:01", "+15:00", "+1:00", "+01:60", "01:00", "+0100", "-00:00",
];
const FEW_OFFSETS: &[&str] = &["", "Z", "z", "-05:30", "+14:00", "+14:01", "+1:00"];
const ALPHABET: &str = "0123456789-:+.TZz ";

/// The expression of a date, which the constraint on Day-of-month Representations completes.
fn date_expression() -> String {
    format!("({YEAR}-{MONTH_AND_DAY}|{LEAP_YEAR}-02-29)")
}

#[test]
fn date_time() {
    let slots = &[FEW_YEARS, &["-"], MONTHS, &["-"], DAYS, &["T", "t"], TIMES, FEW_OFFSETS];
    assert_on_slots::<DateTime>(&format!("{}T{TIME}{OFFSET}?", date_expression()), slots, ALPHABET);
}

#[test]
fn date_time_stamp() {
    let slots = &[FEW_YEARS, &["-"], MONTHS, &["-"], DAYS, &["T", " "], TIMES, FEW_OFFSETS];
    assert_on_slots::<DateTimeStamp>(&format!("{}T{TIME}{OFFSET}", date_expression()), slots, ALPHABET);
}

#[test]
fn time() {
    assert_on_slots::<Time>(&format!("{TIME}{OFFSET}?"), &[TIMES, OFFSETS], ALPHABET);
}

#[test]
fn date() {
    let slots = &[YEARS, &["-"], MONTHS, &["-"], DAYS, OFFSETS];
    assert_on_slots::<Date>(&format!("{}{OFFSET}?", date_expression()), slots, ALPHABET);
}

#[test]
fn g_year_month() {
    assert_on_slots::<GYearMonth>(&format!("{YEAR}-{MONTH}{OFFSET}?"), &[YEARS, &["-"], MONTHS, OFFSETS], ALPHABET);
}

#[test]
fn g_year() {
    assert_on_slots::<GYear>(&format!("{YEAR}{OFFSET}?"), &[YEARS, OFFSETS], ALPHABET);
}

#[test]
fn g_month_day() {
    let slots = &[&["--", "-", "---", ""], MONTHS, &["-", ""], DAYS, OFFSETS];
    assert_on_slots::<GMonthDay>(&format!("--({MONTH_AND_DAY}|02-29){OFFSET}?"), slots, ALPHABET);
}

#[test]
fn g_day() {
    let slots = &[&["---", "--", "----", ""], DAYS, OFFSETS];
    assert_on_slots::<GDay>(&format!("---(0[1-9]|[12][0-9]|3[01]){OFFSET}?"), slots, ALPHABET);
}

#[test]
fn g_month() {
    assert_on_slots::<GMonth>(&format!("--{MONTH}{OFFSET}?"), &[&["--", "-", "---", ""], MONTHS, OFFSETS], ALPHABET);
}
