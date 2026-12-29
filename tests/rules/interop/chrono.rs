//! The types of `chrono`.

use crate::{expectations::read, interop::assert_refused};
use chrono::{FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Timelike, Utc};
use xsd_rs::{
    Error,
    XsdType,
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Time, TimezoneOffset},
};

/// An instant of the crate.
type Instant = chrono::DateTime<Utc>;
/// An instant of the crate with an offset.
type Fixed = chrono::DateTime<FixedOffset>;

/// A day of the crate.
fn day(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

/// A time of day of the crate.
fn clock(hour: u32, minute: u32, second: u32, nanosecond: u32) -> NaiveTime {
    NaiveTime::from_hms_nano_opt(hour, minute, second, nanosecond).unwrap()
}

/// An instant so many seconds and nanoseconds after the start of 1970.
fn instant(seconds: i64, nanosecond: u32) -> Instant {
    Instant::from_timestamp(seconds, nanosecond).unwrap()
}

/// The value that a conversion with a refusal for some other values gives.
fn converted<U, T: TryFrom<U, Error = Error>>(other: U) -> T {
    T::try_from(other).unwrap()
}

/// Whether both conversions join these two values, where `$back` is the way back.
macro_rules! assert_same {
    ($type:ty, $literal:expr, $other:expr, $back:expr) => {{
        let (value, other) = (read::<$type>($literal), $other);
        assert_eq!(value.try_into(), Ok(other), "{}", $literal);
        let back: $type = $back(other);
        assert!(back.identical(&value), "{} and {other:?}", $literal);
    }};
}

#[test]
fn iop_1_a_date_and_a_time_without_an_offset_are_naive_ones() {
    for (literal, date) in [
        ("2024-02-29", day(2024, 2, 29)),
        ("0000-02-29", day(0, 2, 29)),
        ("-0001-12-31", day(-1, 12, 31)),
        ("262142-12-31", NaiveDate::MAX),
        ("-262143-01-01", NaiveDate::MIN),
    ] {
        assert_same!(Date, literal, date, Date::from);
        assert_same!(
            DateTime,
            &format!("{literal}T12:34:56.000000789"),
            date.and_time(clock(12, 34, 56, 789)),
            converted
        );
    }
    for (literal, time) in [
        ("00:00:00", NaiveTime::MIN),
        ("24:00:00", NaiveTime::MIN),
        ("23:59:59.999999999", clock(23, 59, 59, 999_999_999)),
        ("07:08:09.25", clock(7, 8, 9, 250_000_000)),
    ] {
        assert_same!(Time, literal, time, converted);
    }
    assert_same!(DateTime, "262142-12-31T23:59:59.999999999", NaiveDateTime::MAX, converted);
    assert_same!(DateTime, "-262143-01-01T00:00:00", NaiveDateTime::MIN, converted);
}

#[test]
fn iop_1_a_year_that_chrono_does_not_hold_is_refused() {
    for year in ["262143", "-262144", "2147483647", "-2147483648"] {
        let (date, date_time) = (read::<Date>(&format!("{year}-06-01")), read::<DateTime>(&format!("{year}-06-01T00:00:00")));
        assert_refused!(
            NaiveDate::try_from(date),
            NoCounterpart,
            Date,
            "the year is beyond those that the other type holds"
        );
        assert_refused!(
            NaiveDateTime::try_from(date_time),
            NoCounterpart,
            DateTime,
            "the year is beyond those that the other type holds"
        );
    }
}

#[test]
fn iop_1_an_instant_is_the_same_in_both_crates() {
    for (literal, other) in [
        ("1970-01-01T00:00:00Z", instant(0, 0)),
        ("1969-12-31T23:59:59.999999999Z", instant(-1, 999_999_999)),
        ("2024-02-29T23:59:59.5Z", instant(1_709_251_199, 500_000_000)),
        ("262142-12-31T23:59:59.999999999Z", Instant::MAX_UTC),
        ("-262143-01-01T00:00:00Z", Instant::MIN_UTC),
    ] {
        assert_same!(DateTimeStamp, literal, other, converted);
        assert_same!(DateTime, literal, other, converted);
    }
    // The offset gets lost on the way.
    let stamp = read::<DateTimeStamp>("1970-01-01T02:00:00+02:00");
    assert_eq!(stamp.try_into(), Ok(instant(0, 0)));
    // The local year is beyond the range here, and the instant is not.
    let stamp = read::<DateTimeStamp>("262143-01-01T00:59:59.999999999+01:00");
    assert_eq!(stamp.try_into(), Ok(Instant::MAX_UTC));
}

#[test]
fn iop_1_an_instant_that_chrono_does_not_hold_is_refused() {
    for literal in [
        "262143-01-01T00:00:00Z",
        "262142-12-31T23:59:00-00:01",
        "-262144-12-31T23:59:59.999999999Z",
        "-262143-01-01T00:00:00+00:01",
        "2147483647-12-31T23:59:59-14:00",
        "-2147483648-01-01T00:00:00+14:00",
    ] {
        assert_refused!(
            Instant::try_from(read::<DateTime>(literal)),
            NoCounterpart,
            DateTime,
            "the instant is beyond those that the other type holds"
        );
        assert_refused!(
            Instant::try_from(read::<DateTimeStamp>(literal)),
            NoCounterpart,
            DateTimeStamp,
            "the instant is beyond those that the other type holds"
        );
    }
}

#[test]
fn iop_1_a_time_with_an_offset_keeps_it() {
    for (literal, date, time, minutes) in [
        ("2025-06-01T09:30:00+02:00", day(2025, 6, 1), clock(9, 30, 0, 0), 120),
        ("2025-06-01T09:30:00.123456789-14:00", day(2025, 6, 1), clock(9, 30, 0, 123_456_789), -840),
        ("0000-03-01T00:00:00Z", day(0, 3, 1), NaiveTime::MIN, 0),
        ("1969-12-31T23:30:00-00:30", day(1969, 12, 31), clock(23, 30, 0, 0), -30),
        ("262142-12-31T23:59:59.999999999Z", NaiveDate::MAX, clock(23, 59, 59, 999_999_999), 0),
        ("262142-12-31T23:59:59+14:00", NaiveDate::MAX, clock(23, 59, 59, 0), 840),
        ("-262143-01-01T00:00:00-14:00", NaiveDate::MIN, NaiveTime::MIN, -840),
    ] {
        let (value, stamp) = (read::<DateTime>(literal), read::<DateTimeStamp>(literal));
        for fixed in [Fixed::try_from(value).unwrap(), Fixed::try_from(stamp).unwrap()] {
            // The equality of the crate looks at the instant alone, so the local fields are compared.
            let parts = (fixed.naive_local(), fixed.offset().local_minus_utc());
            assert_eq!(parts, (date.and_time(time), 60 * minutes), "{literal}");
            assert!(DateTime::try_from(fixed).unwrap().identical(&value), "{literal}");
            assert!(DateTimeStamp::try_from(fixed).unwrap().identical(&stamp), "{literal}");
        }
    }
}

#[test]
fn iop_1_a_time_with_an_offset_needs_its_local_year_and_its_instant() {
    for literal in ["262143-01-01T00:30:00+01:00", "-262144-12-31T23:30:00-01:00", "2147483647-12-31T23:59:59-14:00"] {
        assert_refused!(
            Fixed::try_from(read::<DateTime>(literal)),
            NoCounterpart,
            DateTime,
            "the year is beyond those that the other type holds"
        );
        assert_refused!(
            Fixed::try_from(read::<DateTimeStamp>(literal)),
            NoCounterpart,
            DateTimeStamp,
            "the year is beyond those that the other type holds"
        );
    }
    for literal in ["262142-12-31T23:59:00-00:01", "-262143-01-01T00:00:00+00:01"] {
        assert_refused!(
            Fixed::try_from(read::<DateTime>(literal)),
            NoCounterpart,
            DateTime,
            "the instant is beyond those that the other type holds"
        );
        assert_refused!(
            Fixed::try_from(read::<DateTimeStamp>(literal)),
            NoCounterpart,
            DateTimeStamp,
            "the instant is beyond those that the other type holds"
        );
    }
}

#[test]
fn iop_1_a_value_of_chrono_whose_local_year_is_beyond_its_range_comes_in() {
    // `chrono` makes such a value and panics for its local date.
    let east = Instant::MAX_UTC.with_timezone(&FixedOffset::east_opt(3600).unwrap());
    let literal = "262143-01-01T00:59:59.999999999+01:00";
    assert!(DateTimeStamp::try_from(east).unwrap().identical(&read(literal)));
    assert!(DateTime::try_from(east).unwrap().identical(&read(literal)));
}

#[test]
fn iop_7_another_time_zone_converts_through_one_with_a_fixed_offset() {
    let literal = "2025-06-01T07:30:00.5Z";
    let utc = Instant::try_from(read::<DateTime>(literal)).unwrap();
    assert!(DateTimeStamp::try_from(utc.fixed_offset()).unwrap().identical(&read(literal)));
}

#[test]
fn iop_2_an_offset_of_chrono_has_whole_minutes_and_at_most_14_hours() {
    for seconds in -86_399..=86_399 {
        let offset = TimezoneOffset::try_from(FixedOffset::east_opt(seconds).unwrap());
        if seconds % 60 == 0 && seconds.abs() <= 14 * 3600 {
            assert_eq!(offset.map(|offset| 60 * i32::from(offset.minutes())), Ok(seconds));
        } else {
            assert!(offset.is_err(), "{seconds}");
        }
    }
    for minutes in -840..=840 {
        let offset = TimezoneOffset::from_minutes(minutes).unwrap();
        assert_eq!(FixedOffset::from(offset).local_minus_utc(), 60 * i32::from(minutes));
    }
}

#[test]
fn iop_2_an_offset_of_chrono_that_xml_schema_does_not_have_is_refused_with_the_reason() {
    let at = |seconds| instant(0, 0).with_timezone(&FixedOffset::east_opt(seconds).unwrap());
    // The local mean time of New York, which was 4 hours, 56 minutes and 2 seconds behind.
    let (with_seconds, too_far) = (at(-17_762), at(14 * 3600 + 60));
    assert_refused!(
        TimezoneOffset::try_from(*with_seconds.offset()),
        ValueSpace,
        DateTime,
        "the time zone offset has seconds, and one of XML Schema has whole minutes"
    );
    assert_refused!(
        TimezoneOffset::try_from(*too_far.offset()),
        ValueSpace,
        DateTime,
        "a time zone offset is at most 14:00 in either direction"
    );
    assert_refused!(
        DateTime::try_from(with_seconds),
        ValueSpace,
        DateTime,
        "the time zone offset has seconds, and one of XML Schema has whole minutes"
    );
    assert_refused!(
        DateTimeStamp::try_from(with_seconds),
        ValueSpace,
        DateTimeStamp,
        "the time zone offset has seconds, and one of XML Schema has whole minutes"
    );
    assert_refused!(
        DateTime::try_from(too_far),
        ValueSpace,
        DateTime,
        "a time zone offset is at most 14:00 in either direction"
    );
    assert_refused!(
        DateTimeStamp::try_from(too_far),
        ValueSpace,
        DateTimeStamp,
        "a time zone offset is at most 14:00 in either direction"
    );
}

#[test]
fn iop_3_a_naive_time_has_no_offset_and_an_instant_has_one() {
    for offset in ["Z", "+02:00", "-14:00"] {
        assert_refused!(
            NaiveDateTime::try_from(read::<DateTime>(&format!("2025-06-01T09:30:00{offset}"))),
            NoCounterpart,
            DateTime,
            "the value has a time zone offset, and the other type holds none"
        );
        assert_refused!(
            NaiveDate::try_from(read::<Date>(&format!("2025-06-01{offset}"))),
            NoCounterpart,
            Date,
            "the value has a time zone offset, and the other type holds none"
        );
        assert_refused!(
            NaiveTime::try_from(read::<Time>(&format!("09:30:00{offset}"))),
            NoCounterpart,
            Time,
            "the value has a time zone offset, and the other type holds none"
        );
    }
    let without_offset = read::<DateTime>("2025-06-01T09:30:00");
    assert_refused!(
        Instant::try_from(without_offset),
        NoCounterpart,
        DateTime,
        "the value has no time zone offset, and the other type needs one"
    );
    assert_refused!(
        Fixed::try_from(without_offset),
        NoCounterpart,
        DateTime,
        "the value has no time zone offset, and the other type needs one"
    );
}

#[test]
fn iop_8_a_leap_second_is_refused_at_any_second_of_a_day() {
    let at_noon = clock(12, 0, 30, 0).with_nanosecond(1_000_000_000).unwrap();
    for leap in [clock(23, 59, 59, 1_000_000_000), clock(23, 59, 59, 1_999_999_999), at_noon] {
        assert_refused!(Time::try_from(leap), ValueSpace, Time, "a second is a number from 00 to 59");
        let naive = day(2016, 12, 31).and_time(leap);
        assert_refused!(DateTime::try_from(naive), ValueSpace, DateTime, "a second is a number from 00 to 59");
        let utc = naive.and_utc();
        assert_refused!(DateTime::try_from(utc), ValueSpace, DateTime, "a second is a number from 00 to 59");
        assert_refused!(DateTimeStamp::try_from(utc), ValueSpace, DateTimeStamp, "a second is a number from 00 to 59");
        let east = utc.with_timezone(&FixedOffset::east_opt(7200).unwrap());
        assert_refused!(DateTime::try_from(east), ValueSpace, DateTime, "a second is a number from 00 to 59");
        assert_refused!(DateTimeStamp::try_from(east), ValueSpace, DateTimeStamp, "a second is a number from 00 to 59");
    }
}

#[test]
fn iop_1_a_length_is_a_time_delta() {
    for (literal, length) in [
        ("PT0S", TimeDelta::zero()),
        ("PT1M30.000000001S", TimeDelta::new(90, 1).unwrap()),
        ("-PT0.5S", TimeDelta::milliseconds(-500)),
        ("-PT1.000000001S", TimeDelta::new(-2, 999_999_999).unwrap()),
        ("-P1D", TimeDelta::days(-1)),
        ("PT9223372036854775.807S", TimeDelta::MAX),
        ("-PT9223372036854775.807S", TimeDelta::MIN),
    ] {
        assert_same!(DayTimeDuration, literal, length, DayTimeDuration::from);
    }
    for literal in [
        "PT9223372036854775.807000001S",
        "-PT9223372036854775.807000001S",
        "PT9223372036854775808S",
        "-PT9223372036854775808.5S",
        "PT18446744073709551616S",
    ] {
        assert_refused!(
            TimeDelta::try_from(read::<DayTimeDuration>(literal)),
            NoCounterpart,
            DayTimeDuration,
            "the duration is longer than the other type can hold"
        );
    }
    assert_refused!(
        TimeDelta::try_from(read::<DayTimeDuration>("-PT0.0000000001S")),
        NoCounterpart,
        DayTimeDuration,
        "the seconds have more than nine fraction digits, and the other type holds whole nanoseconds"
    );
}
