//! Conversions with the date and time types of `chrono` 0.4.
//!
//! A value without an offset converts to and from the naive types, and one with an offset to and from a `DateTime` of
//! `chrono`. The other pairs have no counterpart, so no offset is invented. A `DateTime<Utc>` holds the instant alone, and a value
//! made from one has the offset of UTC.
//!
//! `chrono` holds the years from −262,143 to 262,142. It writes a leap second as the second before with 1,000,000,000
//! nanoseconds or more. XML Schema has no leap seconds, so such a time is refused.

use crate::{
    Datatype,
    Error,
    error::{ErrorKind, cause::Requirement},
    interop::{length, offset},
    scan::fault::Expected,
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Time, TimezoneOffset},
};
use chrono::{Datelike, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Timelike, Utc};
use core::time;

/// The nanoseconds of a second. A time of `chrono` with so many or more is a leap second.
const SECOND: i32 = 1_000_000_000;

/// The day without its offset. `None` for a year that `chrono` does not hold.
fn naive_date(day: Date) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(i32::try_from(day.year()).ok()?, day.month().into(), day.day().into())
}

/// The time of day without its offset.
fn naive_time(time: Time) -> Option<NaiveTime> {
    NaiveTime::from_hms_nano_opt(time.hour().into(), time.minute().into(), time.second().into(), time.nanosecond())
}

/// The date and the time of day without the offset. `None` for a year that `chrono` does not hold.
fn naive_date_time(value: DateTime) -> Option<NaiveDateTime> {
    Some(NaiveDateTime::new(naive_date(value.date())?, naive_time(value.time())?))
}

/// The date and the time of day that a clock at UTC shows then, as `chrono` holds an instant.
fn instant(stamp: DateTimeStamp) -> Result<NaiveDateTime, Error> {
    let utc = stamp.at_timezone_offset(TimezoneOffset::UTC).ok();
    utc.and_then(|utc| naive_date_time(utc.into()))
        .ok_or_else(|| Error::no_counterpart(Datatype::DateTimeStamp, Requirement::InstantInRange))
}

/// The value as one with an offset, which every `DateTime` of `chrono` has.
fn with_offset(value: DateTime) -> Result<DateTimeStamp, Error> {
    DateTimeStamp::try_from(value).map_err(|_| Error::no_counterpart(Datatype::DateTime, Requirement::WithOffset))
}

/// The same date and time of day as a `NaiveDateTime` of `chrono`.
///
/// A value with an offset has no counterpart, and neither has a year beyond −262,143 to 262,142.
///
/// ```
/// use chrono::NaiveDateTime;
/// use xsd_rs::temporal::DateTime;
///
/// let meeting: DateTime = xsd_rs::parse("2025-06-01T09:30:00")?;
/// let naive = NaiveDateTime::try_from(meeting)?;
/// assert_eq!(naive.to_string(), "2025-06-01 09:30:00");
/// assert_eq!(DateTime::try_from(naive)?, meeting);
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl TryFrom<DateTime> for NaiveDateTime {
    type Error = Error;

    fn try_from(value: DateTime) -> Result<NaiveDateTime, Error> {
        match value.timezone_offset() {
            Some(_) => Err(Error::no_counterpart(Datatype::DateTime, Requirement::WithoutOffset)),
            None => naive_date_time(value).ok_or_else(|| Error::no_counterpart(Datatype::DateTime, Requirement::YearInRange)),
        }
    }
}

/// The same instant as a `DateTime<Utc>` of `chrono`. The offset is lost.
///
/// A value without an offset has no counterpart, and neither has an instant beyond the range of `DateTime<Utc>`.
impl TryFrom<DateTime> for chrono::DateTime<Utc> {
    type Error = Error;

    fn try_from(value: DateTime) -> Result<chrono::DateTime<Utc>, Error> {
        chrono::DateTime::<Utc>::try_from(with_offset(value)?).map_err(|error| error.of_part_of(Datatype::DateTime))
    }
}

/// The same instant as a `DateTime<Utc>` of `chrono`. The offset is lost, and an instant beyond the range of `DateTime<Utc>` has
/// no counterpart.
///
/// ```
/// use chrono::{DateTime, Utc};
/// use xsd_rs::temporal::DateTimeStamp;
///
/// let stamp: DateTimeStamp = xsd_rs::parse("2025-06-01T09:30:00+02:00")?;
/// let when: DateTime<Utc> = stamp.try_into()?;
/// assert_eq!(when.to_string(), "2025-06-01 07:30:00 UTC");
/// assert_eq!(
///     DateTimeStamp::try_from(when)?.to_string(),
///     "2025-06-01T07:30:00Z"
/// );
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl TryFrom<DateTimeStamp> for chrono::DateTime<Utc> {
    type Error = Error;

    fn try_from(stamp: DateTimeStamp) -> Result<chrono::DateTime<Utc>, Error> {
        Ok(instant(stamp)?.and_utc())
    }
}

/// The same instant with the same offset as a `DateTime<FixedOffset>` of `chrono`.
///
/// A value without an offset has no counterpart. The range is that of a [`DateTimeStamp`].
///
/// ```
/// use chrono::{DateTime, FixedOffset};
/// use xsd_rs::temporal;
///
/// let start: temporal::DateTime = xsd_rs::parse("2025-06-01T09:30:00+02:00")?;
/// let fixed: DateTime<FixedOffset> = start.try_into()?;
/// assert_eq!(fixed.to_string(), "2025-06-01 09:30:00 +02:00");
/// assert_eq!(
///     temporal::DateTime::try_from(fixed)?.to_string(),
///     "2025-06-01T09:30:00+02:00"
/// );
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl TryFrom<DateTime> for chrono::DateTime<FixedOffset> {
    type Error = Error;

    fn try_from(value: DateTime) -> Result<chrono::DateTime<FixedOffset>, Error> {
        chrono::DateTime::<FixedOffset>::try_from(with_offset(value)?).map_err(|error| error.of_part_of(Datatype::DateTime))
    }
}

/// The same instant with the same offset as a `DateTime<FixedOffset>` of `chrono`.
///
/// `chrono` has to hold the date and time of day both at that offset and at UTC. Any other value has no counterpart.
impl TryFrom<DateTimeStamp> for chrono::DateTime<FixedOffset> {
    type Error = Error;

    fn try_from(stamp: DateTimeStamp) -> Result<chrono::DateTime<FixedOffset>, Error> {
        // The other type holds the instant at UTC. Its methods panic for a local date that they cannot return.
        if naive_date(stamp.date()).is_none() {
            return Err(Error::no_counterpart(Datatype::DateTimeStamp, Requirement::YearInRange));
        }
        Ok(chrono::DateTime::from_naive_utc_and_offset(instant(stamp)?, stamp.timezone_offset().into()))
    }
}

/// The same day as a `NaiveDate` of `chrono`.
///
/// A value with an offset has no counterpart, and neither has a year beyond −262,143 to 262,142.
///
/// ```
/// use chrono::NaiveDate;
/// use xsd_rs::temporal::Date;
///
/// let day: Date = xsd_rs::parse("2025-06-01")?;
/// let naive = NaiveDate::try_from(day)?;
/// assert_eq!(Some(naive), NaiveDate::from_ymd_opt(2025, 6, 1));
/// assert_eq!(Date::from(naive), day);
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl TryFrom<Date> for NaiveDate {
    type Error = Error;

    fn try_from(day: Date) -> Result<NaiveDate, Error> {
        if day.timezone_offset().is_some() {
            return Err(Error::no_counterpart(Datatype::Date, Requirement::WithoutOffset));
        }
        naive_date(day).ok_or_else(|| Error::no_counterpart(Datatype::Date, Requirement::YearInRange))
    }
}

/// The same time of day as a `NaiveTime` of `chrono`. A value with an offset has no counterpart, and every other value
/// has one.
impl TryFrom<Time> for NaiveTime {
    type Error = Error;

    fn try_from(time: Time) -> Result<NaiveTime, Error> {
        let without_offset = Some(time).filter(|time| time.timezone_offset().is_none());
        without_offset
            .and_then(naive_time)
            .ok_or_else(|| Error::no_counterpart(Datatype::Time, Requirement::WithoutOffset))
    }
}

/// The same length as a `TimeDelta` of `chrono`.
///
/// A fraction below a nanosecond has no counterpart, and neither have more than 9,223,372,036,854,775.807 seconds
/// either way.
///
/// ```
/// use chrono::TimeDelta;
/// use xsd_rs::temporal::DayTimeDuration;
///
/// let timeout: DayTimeDuration = xsd_rs::parse("-PT1M30S")?;
/// assert_eq!(TimeDelta::try_from(timeout)?, TimeDelta::seconds(-90));
/// assert_eq!(DayTimeDuration::from(TimeDelta::seconds(-90)), timeout);
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl TryFrom<DayTimeDuration> for TimeDelta {
    type Error = Error;

    fn try_from(duration: DayTimeDuration) -> Result<TimeDelta, Error> {
        let (seconds, nanoseconds) = length::to_signed_parts(duration)?;
        // The other type counts its nanoseconds forward from a whole second, below zero too.
        let whole = seconds.checked_add(nanoseconds.div_euclid(SECOND).into());
        let delta = whole.and_then(|whole| TimeDelta::new(whole, nanoseconds.rem_euclid(SECOND).unsigned_abs()));
        delta.ok_or_else(|| Error::no_counterpart(Datatype::DayTimeDuration, Requirement::LengthInRange))
    }
}

/// The same offset as the `FixedOffset` of `chrono`.
///
/// An offset with seconds or beyond 14 hours is refused. The error names `xs:dateTime`, whose values have such offsets.
impl TryFrom<FixedOffset> for TimezoneOffset {
    type Error = Error;

    fn try_from(offset: FixedOffset) -> Result<TimezoneOffset, Error> {
        offset::from_whole_seconds(offset.local_minus_utc())
    }
}

/// The date and time of day of the `NaiveDateTime` of `chrono`, without an offset. A leap second is refused.
impl TryFrom<NaiveDateTime> for DateTime {
    type Error = Error;

    fn try_from(value: NaiveDateTime) -> Result<DateTime, Error> {
        let time = Time::try_from(value.time()).map_err(|error| error.of_part_of(Datatype::DateTime))?;
        Ok(DateTime::from_parts(Date::from(value.date()), time, None))
    }
}

/// The same instant as the `DateTime<Utc>` of `chrono`, with the offset of UTC. A leap second is refused.
impl TryFrom<chrono::DateTime<Utc>> for DateTime {
    type Error = Error;

    fn try_from(value: chrono::DateTime<Utc>) -> Result<DateTime, Error> {
        Ok(DateTime::try_from(value.naive_utc())?.replace_timezone_offset(TimezoneOffset::UTC))
    }
}

/// The same instant as the `DateTime<Utc>` of `chrono`, with the offset of UTC. A leap second is refused.
impl TryFrom<chrono::DateTime<Utc>> for DateTimeStamp {
    type Error = Error;

    fn try_from(value: chrono::DateTime<Utc>) -> Result<DateTimeStamp, Error> {
        let value = DateTime::try_from(value).map_err(|error| error.of_part_of(Datatype::DateTimeStamp))?;
        DateTimeStamp::try_from(value)
    }
}

/// The same instant with the same offset as the `DateTime<FixedOffset>` of `chrono`, as for a [`DateTimeStamp`].
impl TryFrom<chrono::DateTime<FixedOffset>> for DateTime {
    type Error = Error;

    fn try_from(value: chrono::DateTime<FixedOffset>) -> Result<DateTime, Error> {
        let stamp = DateTimeStamp::try_from(value).map_err(|error| error.of_part_of(Datatype::DateTime))?;
        Ok(stamp.into())
    }
}

/// The same instant with the same offset as the `DateTime<FixedOffset>` of `chrono`.
///
/// An offset with seconds, an offset beyond 14 hours and a leap second are refused. For a `DateTime` in another time
/// zone, such as `DateTime<Local>`, call its method `fixed_offset` first, which drops the name of the time zone.
///
/// ```
/// use chrono::DateTime;
/// use xsd_rs::temporal::DateTimeStamp;
///
/// let read = |text| DateTime::parse_from_rfc3339(text).map(DateTimeStamp::try_from);
/// let literal = "2025-06-01T09:30:00+02:00";
/// assert_eq!(read(literal), Ok(xsd_rs::parse(literal)));
///
/// // The last second of 2016 was a leap second.
/// assert!(read("2016-12-31T23:59:60Z").is_ok_and(|stamp| stamp.is_err()));
/// ```
impl TryFrom<chrono::DateTime<FixedOffset>> for DateTimeStamp {
    type Error = Error;

    fn try_from(value: chrono::DateTime<FixedOffset>) -> Result<DateTimeStamp, Error> {
        let offset = TimezoneOffset::try_from(*value.offset()).map_err(|error| error.of_part_of(Datatype::DateTimeStamp))?;
        DateTimeStamp::try_from(value.to_utc())?.at_timezone_offset(offset)
    }
}

/// The day of the `NaiveDate` of `chrono`, without an offset.
impl From<NaiveDate> for Date {
    fn from(date: NaiveDate) -> Date {
        // A month fits four bits, and a day five.
        Date::from_parts(date.year(), (date.month() & 0x0F) as u8, (date.day() & 0x1F) as u8)
    }
}

/// The time of day of the `NaiveTime` of `chrono`, without an offset. A leap second is refused, because XML Schema has none.
///
/// ```
/// use chrono::NaiveTime;
/// use xsd_rs::temporal::Time;
///
/// let closing = NaiveTime::from_hms_opt(17, 30, 0).map(Time::try_from);
/// assert_eq!(closing, Some(Time::new(17, 30, 0)));
///
/// let leap = NaiveTime::from_hms_milli_opt(23, 59, 59, 1_000).map(Time::try_from);
/// assert!(leap.is_some_and(|time| time.is_err()));
/// ```
impl TryFrom<NaiveTime> for Time {
    type Error = Error;

    fn try_from(time: NaiveTime) -> Result<Time, Error> {
        if time.nanosecond() >= SECOND.unsigned_abs() {
            return Err(Error::because(ErrorKind::ValueSpace, Datatype::Time, Expected::Second));
        }
        // An hour fits five bits, and a minute and a second fit six.
        let (hour, minute, second) = ((time.hour() & 0x1F) as u8, (time.minute() & 0x3F) as u8, (time.second() & 0x3F) as u8);
        Ok(Time::from_parts(hour, minute, second, time.nanosecond()))
    }
}

/// The same offset as a `FixedOffset` of `chrono`.
impl From<TimezoneOffset> for FixedOffset {
    #[expect(
        clippy::expect_used,
        reason = "a `TimezoneOffset` is at most 14 hours, and `east_opt` refuses only an offset of 24 hours or more"
    )]
    fn from(offset: TimezoneOffset) -> FixedOffset {
        FixedOffset::east_opt(60 * i32::from(offset.minutes())).expect("an offset of at most 14 hours is below 24 hours")
    }
}

/// The same length as the `TimeDelta` of `chrono`.
impl From<TimeDelta> for DayTimeDuration {
    fn from(delta: TimeDelta) -> DayTimeDuration {
        let (seconds, nanoseconds) = (delta.num_seconds(), delta.subsec_nanos());
        let length = time::Duration::new(seconds.unsigned_abs(), nanoseconds.unsigned_abs());
        DayTimeDuration::from_length(delta < TimeDelta::zero(), length)
    }
}
