//! The types of `jiff`.

use crate::{expectations::read, interop::assert_refused};
use jiff::{SignedDuration, Span, SpanFieldwise, Timestamp, ZonedDateTime, civil, tz::Offset};
use std::{fmt::Debug, str::FromStr};
use xsd_rs::{
    XsdType,
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, Time, TimezoneOffset, YearMonthDuration},
};

/// A text that `jiff` reads.
fn other<T: FromStr<Err: Debug>>(text: &str) -> T {
    text.parse().unwrap()
}

/// Whether both conversions join these two values, where the way back cannot fail.
macro_rules! assert_same {
    ($type:ty, $literal:expr, $other:expr) => {{
        let (value, other) = (read::<$type>($literal), $other);
        assert_eq!(value.try_into(), Ok(other), "{}", $literal);
        assert!(<$type>::from(other).identical(&value), "{} and {other:?}", $literal);
    }};
}

#[test]
fn iop_1_a_date_and_a_time_without_an_offset_are_civil_ones() {
    for (literal, date) in [
        ("2024-02-29", civil::date(2024, 2, 29)),
        ("0000-02-29", civil::date(0, 2, 29)),
        ("-0001-12-31", civil::date(-1, 12, 31)),
        ("9999-12-31", civil::Date::MAX),
        ("-9999-01-01", civil::Date::MIN),
    ] {
        assert_same!(Date, literal, date);
        assert_same!(DateTime, &format!("{literal}T12:34:56.000000789"), date.at(12, 34, 56, 789));
    }
    for (literal, time) in [
        ("00:00:00", civil::Time::MIN),
        ("24:00:00", civil::Time::MIN),
        ("23:59:59.999999999", civil::Time::MAX),
        ("07:08:09.25", civil::time(7, 8, 9, 250_000_000)),
    ] {
        assert_same!(Time, literal, time);
    }
    assert_same!(DateTime, "9999-12-31T23:59:59.999999999", civil::DateTime::MAX);
    assert_same!(DateTime, "-9999-01-01T00:00:00", civil::DateTime::MIN);
}

#[test]
fn iop_1_a_year_that_jiff_does_not_hold_is_refused() {
    // Beyond 16 bits a cut year would be one that it holds.
    for year in ["10000", "-10000", "65536", "2147483647", "-2147483648"] {
        let (date, date_time) = (read::<Date>(&format!("{year}-06-01")), read::<DateTime>(&format!("{year}-06-01T00:00:00")));
        assert_refused!(
            civil::Date::try_from(date),
            NoCounterpart,
            Date,
            "the year is beyond those that the other type holds"
        );
        assert_refused!(
            civil::DateTime::try_from(date_time),
            NoCounterpart,
            DateTime,
            "the year is beyond those that the other type holds"
        );
    }
}

#[test]
fn iop_1_an_instant_is_the_same_in_both_crates() {
    for (literal, timestamp) in [
        ("1970-01-01T00:00:00Z", Timestamp::UNIX_EPOCH),
        ("1969-12-31T23:59:59.999999999Z", Timestamp::new(0, -1).unwrap()),
        ("2024-02-29T23:59:59.5Z", Timestamp::from_millisecond(1_709_251_199_500).unwrap()),
        ("9999-12-30T22:00:00.999999999Z", Timestamp::MAX),
        ("-9999-01-02T01:59:59Z", Timestamp::MIN),
    ] {
        assert_same!(DateTimeStamp, literal, timestamp);
        assert_same!(DateTime, literal, timestamp);
    }
}

#[test]
fn iop_1_an_instant_that_jiff_does_not_hold_is_refused() {
    let reason = "the instant is beyond those that the other type holds";
    for literal in [
        "9999-12-30T22:00:01Z",
        "9999-12-31T12:00:01+14:00",
        "-9999-01-02T01:59:58.999999999Z",
        "10000-01-01T00:00:00Z",
        "-2147483648-01-01T00:00:00-14:00",
    ] {
        let (value, stamp) = (read::<DateTime>(literal), read::<DateTimeStamp>(literal));
        assert_refused!(
            Timestamp::try_from(value),
            NoCounterpart,
            DateTime,
            "the instant is beyond those that the other type holds"
        );
        assert_refused!(
            ZonedDateTime::try_from(value),
            NoCounterpart,
            DateTime,
            "the instant is beyond those that the other type holds"
        );
        for error in [Timestamp::try_from(stamp).err(), ZonedDateTime::try_from(stamp).err()] {
            let message = error.map(|error| error.to_string());
            assert_eq!(
                message,
                Some(format!("no exact counterpart of an xs:dateTimeStamp, because {reason}")),
                "{literal}"
            );
        }
    }
    assert_eq!(read::<DateTime>("9999-12-31T12:00:00.999999999+14:00").try_into(), Ok(Timestamp::MAX));
}

#[test]
fn iop_1_a_zoned_time_keeps_its_offset_and_loses_the_rules_of_its_zone() {
    for (literal, text) in [
        ("2025-06-01T09:30:00+02:00", "2025-06-01T09:30:00+02:00[+02:00]"),
        ("2025-06-01T09:30:00.123456789-14:00", "2025-06-01T09:30:00.123456789-14:00[-14:00]"),
        ("0000-03-01T00:00:00Z", "0000-03-01T00:00:00+00:00[+00:00]"),
    ] {
        let (stamp, zoned) = (read::<DateTimeStamp>(literal), other::<ZonedDateTime>(text));
        let converted = ZonedDateTime::try_from(stamp).unwrap();
        assert_eq!(
            (&converted, converted.offset(), converted.time_zone()),
            (&zoned, zoned.offset(), zoned.time_zone()),
            "{literal}"
        );
        let value = read::<DateTime>(literal);
        let same = ZonedDateTime::try_from(value).unwrap();
        assert_eq!((&same, same.time_zone()), (&zoned, zoned.time_zone()), "{literal}");
        assert!(DateTime::try_from(&zoned).unwrap().identical(&value), "{literal}");
        assert!(DateTime::try_from(zoned.clone()).unwrap().identical(&value), "{literal}");
        assert!(DateTimeStamp::try_from(&zoned).unwrap().identical(&stamp), "{literal}");
        assert!(DateTimeStamp::try_from(zoned).unwrap().identical(&stamp), "{literal}");
    }
}

#[test]
fn iop_2_an_offset_has_whole_minutes_and_at_most_14_hours() {
    for seconds in Offset::MIN.seconds()..=Offset::MAX.seconds() {
        let offset = TimezoneOffset::try_from(Offset::from_seconds(seconds).unwrap());
        if seconds % 60 == 0 && seconds.abs() <= 14 * 3600 {
            assert_eq!(offset.map(|offset| 60 * i32::from(offset.minutes())), Ok(seconds));
        } else {
            assert!(offset.is_err(), "{seconds}");
        }
    }
    for minutes in -840..=840 {
        let offset = TimezoneOffset::from_minutes(minutes).unwrap();
        assert_eq!(Offset::from(offset).seconds(), 60 * i32::from(minutes));
    }
}

#[test]
fn iop_2_an_offset_that_xml_schema_does_not_have_is_refused_with_the_reason() {
    let zoned = |seconds| Timestamp::UNIX_EPOCH.to_zoned_datetime(Offset::from_seconds(seconds).unwrap().to_time_zone());
    // The local mean time of New York, which was 4 hours, 56 minutes and 2 seconds behind.
    let (with_seconds, too_far) = (zoned(-17_762), zoned(14 * 3600 + 60));
    assert_refused!(
        TimezoneOffset::try_from(with_seconds.offset()),
        ValueSpace,
        DateTime,
        "the time zone offset has seconds, and one of XML Schema has whole minutes"
    );
    assert_refused!(
        TimezoneOffset::try_from(too_far.offset()),
        ValueSpace,
        DateTime,
        "a time zone offset is at most 14:00 in either direction"
    );
    assert_refused!(
        DateTime::try_from(&with_seconds),
        ValueSpace,
        DateTime,
        "the time zone offset has seconds, and one of XML Schema has whole minutes"
    );
    assert_refused!(
        DateTime::try_from(too_far.clone()),
        ValueSpace,
        DateTime,
        "a time zone offset is at most 14:00 in either direction"
    );
    assert_refused!(
        DateTimeStamp::try_from(&with_seconds),
        ValueSpace,
        DateTimeStamp,
        "the time zone offset has seconds, and one of XML Schema has whole minutes"
    );
    assert_refused!(
        DateTimeStamp::try_from(too_far),
        ValueSpace,
        DateTimeStamp,
        "a time zone offset is at most 14:00 in either direction"
    );
}

#[test]
fn iop_3_no_offset_is_invented_and_none_is_dropped_from_a_civil_time() {
    for offset in ["Z", "+02:00", "-14:00"] {
        let date_time = read::<DateTime>(&format!("2025-06-01T09:30:00{offset}"));
        assert_refused!(
            civil::DateTime::try_from(date_time),
            NoCounterpart,
            DateTime,
            "the value has a time zone offset, and the other type holds none"
        );
        assert_refused!(
            civil::Date::try_from(read::<Date>(&format!("2025-06-01{offset}"))),
            NoCounterpart,
            Date,
            "the value has a time zone offset, and the other type holds none"
        );
        assert_refused!(
            civil::Time::try_from(read::<Time>(&format!("09:30:00{offset}"))),
            NoCounterpart,
            Time,
            "the value has a time zone offset, and the other type holds none"
        );
        let instant = Timestamp::try_from(date_time).unwrap();
        assert_eq!(DateTime::from(instant), date_time);
        assert_eq!(DateTime::from(instant).timezone_offset(), Some(TimezoneOffset::UTC));
    }
    let without_offset = read::<DateTime>("2025-06-01T09:30:00");
    assert_refused!(
        Timestamp::try_from(without_offset),
        NoCounterpart,
        DateTime,
        "the value has no time zone offset, and the other type needs one"
    );
    assert_refused!(
        ZonedDateTime::try_from(without_offset),
        NoCounterpart,
        DateTime,
        "the value has no time zone offset, and the other type needs one"
    );
}

#[test]
fn iop_1_a_length_is_a_signed_duration() {
    for (literal, length) in [
        ("PT0S", SignedDuration::ZERO),
        ("PT1M30.000000001S", SignedDuration::new(90, 1)),
        ("-PT0.5S", SignedDuration::from_millis(-500)),
        ("-P1D", SignedDuration::from_hours(-24)),
        ("PT9223372036854775807.999999999S", SignedDuration::MAX),
        ("-PT9223372036854775808.999999999S", SignedDuration::MIN),
    ] {
        assert_same!(DayTimeDuration, literal, length);
    }
    for literal in ["PT9223372036854775808S", "-PT9223372036854775809S", "PT18446744073709551616S"] {
        assert_refused!(
            SignedDuration::try_from(read::<DayTimeDuration>(literal)),
            NoCounterpart,
            DayTimeDuration,
            "the duration is longer than the other type can hold"
        );
    }
    assert_refused!(
        SignedDuration::try_from(read::<DayTimeDuration>("-PT0.0000000001S")),
        NoCounterpart,
        DayTimeDuration,
        "the seconds have more than nine fraction digits, and the other type holds whole nanoseconds"
    );
}

#[test]
fn iop_1_a_duration_is_a_span_of_months_and_hours() {
    // The other crate reads the second text by itself.
    for (literal, span) in [
        ("PT0S", "PT0S"),
        ("P1D", "PT24H"),
        ("PT24H", "PT24H"),
        ("P1Y2M3DT4H5M6S", "P1Y2MT76H5M6S"),
        ("-P1Y2M3DT4H5M6.123456789S", "-P1Y2MT76H5M6.123456789S"),
        ("P14MT36H", "P1Y2MT36H"),
        ("PT0.001002003S", "PT0.001002003S"),
        ("-PT0.000000001S", "-PT0.000000001S"),
        ("P13M", "P1Y1M"),
        ("-PT61M", "-PT1H1M"),
        ("P19998Y11M", "P19998Y11M"),
        ("-P7304484DT59M59.999999999S", "-PT175307616H59M59.999999999S"),
    ] {
        let converted = Span::try_from(read::<Duration>(literal)).map(SpanFieldwise);
        assert_eq!(converted, Ok(SpanFieldwise(other::<Span>(span))), "{literal}");
    }
    for (literal, span) in [
        ("-P1Y2M", Span::new().years(-1).months(-2)),
        ("P0M", Span::new()),
        ("P24M", Span::new().years(2)),
    ] {
        let converted = Span::try_from(read::<YearMonthDuration>(literal)).map(SpanFieldwise);
        assert_eq!(converted, Ok(SpanFieldwise(span)), "{literal}");
    }
}

#[test]
fn iop_1_a_span_without_months_has_the_length_of_its_duration() {
    for literal in ["P1D", "PT24H", "P1DT0.5S", "-P300D", "P7304484DT59M"] {
        let duration = read::<DayTimeDuration>(literal);
        let span = Span::try_from(Duration::from(duration)).unwrap();
        // The other crate refuses a span with a day here, because such a day has no fixed length.
        let length = SignedDuration::try_from(span).map(DayTimeDuration::from);
        assert_eq!(length.unwrap(), duration, "{literal}");
    }
}

#[test]
fn iop_1_a_duration_that_a_span_does_not_hold_is_refused() {
    for literal in ["P19999Y", "-P19999Y", "P7304484DT1H", "P18446744073709551615M", "PT18446744073709551616S"] {
        assert_refused!(
            Span::try_from(read::<Duration>(literal)),
            NoCounterpart,
            Duration,
            "the duration is longer than the other type can hold"
        );
    }
    assert_refused!(
        Span::try_from(read::<YearMonthDuration>("P19999Y")),
        NoCounterpart,
        YearMonthDuration,
        "the duration is longer than the other type can hold"
    );
    assert_refused!(
        Span::try_from(read::<Duration>("P1YT0.0000000001S")),
        NoCounterpart,
        Duration,
        "the seconds have more than nine fraction digits, and the other type holds whole nanoseconds"
    );
}
