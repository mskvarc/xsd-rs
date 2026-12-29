//! The conversions with the types of `bigdecimal`, `chrono`, `jiff`, `num-bigint` and `core`.

use bigdecimal::BigDecimal;
use chrono::{FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Utc};
use jiff::{Span, SpanFieldwise, Timestamp, ZonedDateTime, civil, tz::Offset};
use num_bigint::BigInt;
use std::time::Duration as Length;
use xsd_rs::{
    XsdType,
    error::{ErrorKind, Limit},
    numeric::{Decimal, Integer},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, Time, TimezoneOffset},
};

/// The value of a literal.
fn read<T: XsdType>(literal: &str) -> T {
    xsd_rs::parse(literal).unwrap()
}

#[test]
fn a_number_keeps_its_value_in_bigdecimal_and_num_bigint() {
    let price: Decimal = read("-12.50");
    assert_eq!(BigDecimal::from(&price), BigDecimal::new(BigInt::from(-125), 1));
    assert_eq!(Decimal::try_from(BigDecimal::new(BigInt::from(-12_500), 3)), Ok(price));
    let large: Integer = read("340282366920938463463374607431768211456");
    let number = BigInt::from(2).pow(128);
    assert_eq!((BigInt::from(&large), Integer::from(&number)), (number.clone(), large.clone()));
    let in_the_next_version = num_bigint_0_5::BigInt::from(2).pow(128);
    assert_eq!(num_bigint_0_5::BigInt::from(&large), in_the_next_version);
    assert_eq!(Integer::from(in_the_next_version), large);
    assert_eq!(Integer::try_from(BigDecimal::from(number)), Ok(large));
    let error = Integer::try_from(BigDecimal::new(BigInt::from(15), 1)).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::ValueSpace);
    let error = Decimal::try_from(BigDecimal::new(BigInt::from(1), i64::MAX)).unwrap_err();
    assert_eq!((error.kind(), error.limit()), (ErrorKind::Unsupported, Some(Limit::Exponent)));
}

#[test]
fn a_value_without_an_offset_is_a_civil_one() {
    let (date, time) = (civil::date(2025, 6, 1), civil::time(9, 30, 0, 500_000_000));
    assert_eq!(read::<Date>("2025-06-01").try_into(), Ok(date));
    assert_eq!(read::<Time>("09:30:00.5").try_into(), Ok(time));
    assert_eq!(read::<DateTime>("2025-06-01T09:30:00.5").try_into(), Ok(date.to_datetime(time)));
    assert_eq!(DateTime::from(date.to_datetime(time)).to_string(), "2025-06-01T09:30:00.5");

    let day = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    let time = NaiveTime::from_hms_milli_opt(9, 30, 0, 500).unwrap();
    assert_eq!((read::<Date>("2025-06-01").try_into(), Date::from(day)), (Ok(day), read("2025-06-01")));
    assert_eq!(
        (read::<Time>("09:30:00.5").try_into(), Time::try_from(time)),
        (Ok(time), Ok(read("09:30:00.5")))
    );
    let value: DateTime = read("2025-06-01T09:30:00.5");
    assert_eq!((value.try_into(), DateTime::try_from(day.and_time(time))), (Ok(day.and_time(time)), Ok(value)));
}

#[test]
fn no_conversion_invents_an_offset_or_drops_one_from_a_civil_value() {
    let (with, without) = (read::<DateTime>("2025-06-01T09:30:00Z"), read::<DateTime>("2025-06-01T09:30:00"));
    let refused = Some(ErrorKind::NoCounterpart);
    assert_eq!(civil::DateTime::try_from(with).err().map(|error| error.kind()), refused);
    assert_eq!(NaiveDateTime::try_from(with).err().map(|error| error.kind()), refused);
    assert_eq!(Timestamp::try_from(without).err().map(|error| error.kind()), refused);
    assert_eq!(chrono::DateTime::<Utc>::try_from(without).err().map(|error| error.kind()), refused);
    assert_eq!(chrono::DateTime::<FixedOffset>::try_from(without).err().map(|error| error.kind()), refused);
    assert_eq!(civil::Date::try_from(read::<Date>("2025-06-01Z")).err().map(|error| error.kind()), refused);
}

#[test]
fn a_timestamp_keeps_the_instant_and_comes_back_at_utc() {
    let stamp: DateTimeStamp = read("2025-06-01T09:30:00+02:00");
    let instant = Timestamp::try_from(stamp).unwrap();
    // 20,240 days from 1970-01-01 to 2025-06-01, and seven and a half hours.
    assert_eq!(instant, Timestamp::new(20_240 * 86_400 + 27_000, 0).unwrap());
    assert_eq!(DateTimeStamp::from(instant).to_string(), "2025-06-01T07:30:00Z");
    let instant = chrono::DateTime::<Utc>::try_from(stamp).unwrap();
    assert_eq!(instant.timestamp(), 20_240 * 86_400 + 27_000);
    let back = DateTimeStamp::try_from(instant).map(|stamp| stamp.to_string());
    assert_eq!(back.as_deref(), Ok("2025-06-01T07:30:00Z"));
}

#[test]
fn a_zoned_value_keeps_its_offset() {
    let literal = "2025-06-01T09:30:00+02:00";
    let (stamp, value) = (read::<DateTimeStamp>(literal), read::<DateTime>(literal));
    let zoned = ZonedDateTime::try_from(stamp).unwrap();
    assert_eq!((zoned.offset().seconds(), &zoned), (7_200, &ZonedDateTime::try_from(value).unwrap()));
    assert!(DateTime::try_from(&zoned).unwrap().identical(&value));
    assert!(DateTimeStamp::try_from(zoned).unwrap().identical(&stamp));
    let other = chrono::DateTime::<FixedOffset>::try_from(stamp).unwrap();
    assert_eq!((other.offset().local_minus_utc(), Ok(other)), (7_200, value.try_into()));
    assert!(DateTime::try_from(other).unwrap().identical(&value));
    assert!(DateTimeStamp::try_from(other).unwrap().identical(&stamp));
}

#[test]
fn a_span_has_no_days() {
    let span = |literal: &str| Span::try_from(read::<Duration>(literal)).map(SpanFieldwise);
    assert_eq!(span("P14MT36H"), Ok(SpanFieldwise(Span::new().years(1).months(2).hours(36))));
    assert_eq!(span("P1DT1M0.5S"), Ok(SpanFieldwise(Span::new().hours(24).minutes(1).milliseconds(500))));
}

#[test]
fn an_offset_with_seconds_or_beyond_14_hours_is_refused() {
    for seconds in [1, -17_762, 14 * 3_600 + 60, -15 * 3_600] {
        let jiff = TimezoneOffset::try_from(Offset::from_seconds(seconds).unwrap());
        let chrono = TimezoneOffset::try_from(FixedOffset::east_opt(seconds).unwrap());
        for refused in [jiff, chrono] {
            assert_eq!(refused.map_err(|error| error.kind()), Err(ErrorKind::ValueSpace), "{seconds}");
        }
    }
    let offset = TimezoneOffset::from_minutes(-840).unwrap();
    assert_eq!(
        (Offset::from(offset).seconds(), FixedOffset::from(offset).local_minus_utc()),
        (-50_400, -50_400)
    );
}

#[test]
fn a_duration_keeps_its_length_or_is_refused() {
    let length: DayTimeDuration = read("P1DT0.5S");
    assert_eq!(length.try_into(), Ok(Length::new(86_400, 500_000_000)));
    assert_eq!(length.try_into(), Ok(jiff::SignedDuration::new(86_400, 500_000_000)));
    assert_eq!(length.try_into(), Ok(TimeDelta::new(86_400, 500_000_000).unwrap()));
    assert_eq!(DayTimeDuration::from(TimeDelta::milliseconds(86_400_500)), length);
    assert_eq!(DayTimeDuration::from(Length::new(86_400, 500_000_000)), length);
    let negative = Length::try_from(read::<DayTimeDuration>("-PT1S"));
    assert_eq!(negative.map_err(|error| error.kind()), Err(ErrorKind::NoCounterpart));
    let fine = Length::try_from(read::<DayTimeDuration>("PT0.0000000001S"));
    assert_eq!(fine.map_err(|error| error.kind()), Err(ErrorKind::NoCounterpart));
}

#[test]
fn a_leap_second_is_refused() {
    let leap = NaiveTime::from_hms_nano_opt(23, 59, 59, 1_000_000_000).unwrap();
    let day = NaiveDate::from_ymd_opt(2016, 12, 31).unwrap().and_time(leap);
    let refused = Some(ErrorKind::ValueSpace);
    assert_eq!(Time::try_from(leap).err().map(|error| error.kind()), refused);
    assert_eq!(DateTime::try_from(day).err().map(|error| error.kind()), refused);
    assert_eq!(DateTimeStamp::try_from(day.and_utc()).err().map(|error| error.kind()), refused);
}

#[test]
fn a_decimal_gives_the_nearest_f64() {
    let nearest = |literal: &str| read::<Decimal>(literal).to_f64_nearest().to_bits();
    assert_eq!((nearest("0.1"), nearest("-12.50"), nearest("0")), (0.1_f64.to_bits(), (-12.5_f64).to_bits(), 0));
    // 2^53 + 1 and 2^53 + 3 lie halfway between two values, and the even one is 2^53 or 2^53 + 4.
    assert_eq!(nearest("9007199254740993"), 9_007_199_254_740_992_f64.to_bits());
    assert_eq!(nearest("9007199254740995"), 9_007_199_254_740_996_f64.to_bits());
    assert_eq!(nearest("9007199254740993.0000000000000000001"), 9_007_199_254_740_994_f64.to_bits());
    assert_eq!(nearest(&format!("-1{}", "0".repeat(400))), f64::NEG_INFINITY.to_bits());
    assert_eq!(nearest(&format!("-0.{}1", "0".repeat(400))), (-0.0_f64).to_bits());
}
