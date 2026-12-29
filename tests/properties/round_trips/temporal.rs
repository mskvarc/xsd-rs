//! The dates, the times and the durations.

use crate::round_trips::round_trip;
use xsd_rs::{
    Datatype,
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration},
};

const YEARS: &[&str] = &[
    "2002-",
    "-0000-",
    "-0044-",
    "0400-",
    "9999-",
    "12345-",
    "-2147483648-",
    "2147483647-",
    "2147483648-",
];
const MONTHS: &[&str] = &["01", "02", "11", "12", "13"];
const DAYS: &[&str] = &["-01", "-28", "-29", "-30", "-31"];
const CLOCK: &[&str] = &[
    "00:00:00",
    "09:05:01.50",
    "23:59:59.999999999",
    "12:00:00.0000000010",
    "12:00:00.0000000001",
    "24:00:00",
];
const OFFSETS: &[&str] = &["", "Z", "-00:00", "+14:00", "-14:00", "+05:30", "-00:01"];
const CALENDAR: &str = "0123456789-+:.TZ ";

const DURATION_YEARS: &[&str] = &["", "0Y", "1Y", "19998Y", "99999999999999999999Y"];
const DURATION_MONTHS: &[&str] = &["", "0M", "11M", "12M", "25M"];
const DURATION_DAYS: &[&str] = &["", "0D", "1D", "7304484D", "106751991167301D"];
const DURATION_TIMES: &[&str] = &[
    "",
    "T0S",
    "T0.5S",
    "T0.000000001S",
    "T1.1234567891S",
    "T1.1234567890S",
    "T23H59M59.999999999S",
    "T24H60M60S",
    "T9223372036854775807S",
    "T99999999999999999999H",
];
const DURATION: &str = "0123456789-+.PYMDTHS ";

/// The round trip of each datatype.
pub(super) fn round_trips() -> Vec<(Datatype, usize)> {
    let (sign, start) = (&["", "-"], &["P"]);
    vec![
        round_trip::<DateTime>(&[YEARS, MONTHS, DAYS, &["T"], CLOCK, OFFSETS], CALENDAR),
        round_trip::<DateTimeStamp>(&[YEARS, MONTHS, DAYS, &["T"], CLOCK, OFFSETS], CALENDAR),
        round_trip::<Date>(&[YEARS, MONTHS, DAYS, OFFSETS], CALENDAR),
        round_trip::<Time>(&[CLOCK, OFFSETS], CALENDAR),
        round_trip::<GYearMonth>(&[YEARS, MONTHS, OFFSETS], CALENDAR),
        round_trip::<GYear>(&[&["2002", "-0000", "0400", "12345", "-2147483648", "2147483648"], OFFSETS], CALENDAR),
        round_trip::<GMonthDay>(&[&["--"], MONTHS, DAYS, OFFSETS], CALENDAR),
        round_trip::<GDay>(&[&["--"], DAYS, OFFSETS], CALENDAR),
        round_trip::<GMonth>(&[&["--"], MONTHS, OFFSETS], CALENDAR),
        round_trip::<Duration>(&[sign, start, DURATION_YEARS, DURATION_MONTHS, DURATION_DAYS, DURATION_TIMES], DURATION),
        round_trip::<YearMonthDuration>(&[sign, start, DURATION_YEARS, DURATION_MONTHS], DURATION),
        round_trip::<DayTimeDuration>(&[sign, start, DURATION_DAYS, DURATION_TIMES], DURATION),
    ]
}
