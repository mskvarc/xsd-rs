//! Conversions with the date and time types of `jiff` 1.
//!
//! A value without an offset converts to and from the civil types, and one with an offset to and from an instant or a
//! zoned time. The other pairs have no counterpart, so no offset is invented. A `Timestamp` holds no offset, and a
//! value made from one has that of UTC.

use crate::{
    Datatype,
    Error,
    error::cause::Requirement,
    interop::{length, offset},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, Time, TimezoneOffset, YearMonthDuration},
};
use core::time;
use jiff::{SignedDuration, Span, Timestamp, ZonedDateTime, civil, tz::Offset};

/// The day with these fields. `None` for a year that `jiff` does not hold.
fn civil_date(year: i64, month: u8, day: u8) -> Option<civil::Date> {
    civil::Date::new(i16::try_from(year).ok()?, month.cast_signed(), day.cast_signed()).ok()
}

/// The time of day with these fields.
fn civil_time(hour: u8, minute: u8, second: u8, nanosecond: u32) -> Option<civil::Time> {
    civil::Time::new(hour.cast_signed(), minute.cast_signed(), second.cast_signed(), nanosecond.cast_signed()).ok()
}

/// The date and the time of day without the offset. `None` for a year that `jiff` does not hold.
fn civil_date_time(value: DateTime) -> Option<civil::DateTime> {
    let time = civil_time(value.hour(), value.minute(), value.second(), value.nanosecond())?;
    Some(civil_date(value.year(), value.month(), value.day())?.to_datetime(time))
}

/// The instant at which a clock with this offset shows the date and the time of day. `None` when `jiff` does not hold it.
fn instant(value: DateTime, offset: TimezoneOffset) -> Option<Timestamp> {
    Offset::from(offset).to_timestamp(civil_date_time(value)?).ok()
}

/// The same date and time of day as a `civil::DateTime` of `jiff`.
///
/// A value with an offset has no counterpart, and neither has a year beyond −9999 to 9999.
///
/// ```
/// use jiff::civil;
/// use xsd_rs::temporal::DateTime;
///
/// let meeting: DateTime = xsd_rs::parse("2025-06-01T09:30:00")?;
/// assert_eq!(
///     civil::DateTime::try_from(meeting)?,
///     civil::date(2025, 6, 1).at(9, 30, 0, 0)
/// );
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl TryFrom<DateTime> for civil::DateTime {
    type Error = Error;

    fn try_from(value: DateTime) -> Result<civil::DateTime, Error> {
        match value.timezone_offset() {
            Some(_) => Err(Error::no_counterpart(Datatype::DateTime, Requirement::WithoutOffset)),
            None => civil_date_time(value).ok_or_else(|| Error::no_counterpart(Datatype::DateTime, Requirement::YearInRange)),
        }
    }
}

/// The same instant as a `Timestamp` of `jiff`. The offset is lost.
///
/// A value without an offset has no counterpart, and neither has an instant beyond the range of `Timestamp`.
impl TryFrom<DateTime> for Timestamp {
    type Error = Error;

    fn try_from(value: DateTime) -> Result<Timestamp, Error> {
        match value.timezone_offset() {
            Some(offset) => instant(value, offset).ok_or_else(|| Error::no_counterpart(Datatype::DateTime, Requirement::InstantInRange)),
            None => Err(Error::no_counterpart(Datatype::DateTime, Requirement::WithOffset)),
        }
    }
}

/// The same instant as a `Timestamp` of `jiff`. The offset is lost, and an instant beyond the range of `Timestamp` has no
/// counterpart.
///
/// ```
/// use jiff::Timestamp;
/// use xsd_rs::temporal::DateTimeStamp;
///
/// let stamp: DateTimeStamp = xsd_rs::parse("2025-06-01T09:30:00+02:00")?;
/// let when: Timestamp = stamp.try_into()?;
/// assert_eq!(
///     DateTimeStamp::from(when).to_string(),
///     "2025-06-01T07:30:00Z"
/// );
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl TryFrom<DateTimeStamp> for Timestamp {
    type Error = Error;

    fn try_from(stamp: DateTimeStamp) -> Result<Timestamp, Error> {
        instant(stamp.into(), stamp.timezone_offset()).ok_or_else(|| Error::no_counterpart(Datatype::DateTimeStamp, Requirement::InstantInRange))
    }
}

/// The same instant as a `ZonedDateTime` of `jiff`, with the same offset as a fixed time zone.
///
/// A value without an offset has no counterpart, and neither has an instant beyond the range of `ZonedDateTime`, as for
/// a [`DateTimeStamp`].
///
/// ```
/// use jiff::ZonedDateTime;
/// use xsd_rs::temporal::DateTime;
///
/// let start: DateTime = xsd_rs::parse("2025-06-01T09:30:00+02:00")?;
/// let zoned: ZonedDateTime = start.try_into()?;
/// assert_eq!(zoned.to_string(), "2025-06-01T09:30:00+02:00[+02:00]");
/// assert_eq!(
///     DateTime::try_from(zoned)?.to_string(),
///     "2025-06-01T09:30:00+02:00"
/// );
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl TryFrom<DateTime> for ZonedDateTime {
    type Error = Error;

    fn try_from(value: DateTime) -> Result<ZonedDateTime, Error> {
        match DateTimeStamp::try_from(value) {
            Ok(stamp) => ZonedDateTime::try_from(stamp).map_err(|error| error.of_part_of(Datatype::DateTime)),
            Err(_) => Err(Error::no_counterpart(Datatype::DateTime, Requirement::WithOffset)),
        }
    }
}

/// The same instant as a `ZonedDateTime` of `jiff`, with the same offset as a fixed time zone.
///
/// An instant beyond the range of `ZonedDateTime` has no counterpart. That range is the one of `Timestamp`, which ends
/// more than a day before that of the civil types.
impl TryFrom<DateTimeStamp> for ZonedDateTime {
    type Error = Error;

    fn try_from(stamp: DateTimeStamp) -> Result<ZonedDateTime, Error> {
        let time_zone = Offset::from(stamp.timezone_offset()).to_time_zone();
        Timestamp::try_from(stamp).map(|instant| ZonedDateTime::new(instant, time_zone))
    }
}

/// The same instant as the `ZonedDateTime` of `jiff`, with the offset that it has at that instant, as for a
/// [`DateTimeStamp`].
impl TryFrom<&ZonedDateTime> for DateTime {
    type Error = Error;

    fn try_from(value: &ZonedDateTime) -> Result<DateTime, Error> {
        let stamp = DateTimeStamp::try_from(value).map_err(|error| error.of_part_of(Datatype::DateTime))?;
        Ok(stamp.into())
    }
}

/// The same instant, as for a borrowed `ZonedDateTime` of `jiff`.
impl TryFrom<ZonedDateTime> for DateTime {
    type Error = Error;

    fn try_from(value: ZonedDateTime) -> Result<DateTime, Error> {
        DateTime::try_from(&value)
    }
}

/// The same instant as the `ZonedDateTime` of `jiff`, with the offset that it has at that instant. The name and the
/// rules of the time zone are lost.
///
/// An offset with seconds or beyond 14 hours is refused. Many places had one with seconds before standard time.
///
/// ```
/// use jiff::ZonedDateTime;
/// use xsd_rs::temporal::DateTimeStamp;
///
/// let start: ZonedDateTime = "2025-06-01T09:30:00+02:00[+02:00]".parse()?;
/// assert_eq!(
///     DateTimeStamp::try_from(&start)?.to_string(),
///     "2025-06-01T09:30:00+02:00"
/// );
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
impl TryFrom<&ZonedDateTime> for DateTimeStamp {
    type Error = Error;

    fn try_from(value: &ZonedDateTime) -> Result<DateTimeStamp, Error> {
        let offset = TimezoneOffset::try_from(value.offset()).map_err(|error| error.of_part_of(Datatype::DateTimeStamp))?;
        Ok(DateTime::from(value.datetime()).assume_timezone_offset(offset))
    }
}

/// The same instant, as for a borrowed `ZonedDateTime` of `jiff`.
impl TryFrom<ZonedDateTime> for DateTimeStamp {
    type Error = Error;

    fn try_from(value: ZonedDateTime) -> Result<DateTimeStamp, Error> {
        DateTimeStamp::try_from(&value)
    }
}

/// The same day as a `civil::Date` of `jiff`.
///
/// A value with an offset has no counterpart, and neither has a year beyond −9999 to 9999.
///
/// ```
/// use jiff::civil;
/// use xsd_rs::temporal::Date;
///
/// let day: Date = xsd_rs::parse("2025-06-01")?;
/// assert_eq!(civil::Date::try_from(day)?, civil::date(2025, 6, 1));
/// assert_eq!(Date::from(civil::date(2025, 6, 1)), day);
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl TryFrom<Date> for civil::Date {
    type Error = Error;

    fn try_from(day: Date) -> Result<civil::Date, Error> {
        if day.timezone_offset().is_some() {
            return Err(Error::no_counterpart(Datatype::Date, Requirement::WithoutOffset));
        }
        civil_date(day.year(), day.month(), day.day()).ok_or_else(|| Error::no_counterpart(Datatype::Date, Requirement::YearInRange))
    }
}

/// The same time of day as a `civil::Time` of `jiff`. A value with an offset has no counterpart, and every other value
/// has one.
impl TryFrom<Time> for civil::Time {
    type Error = Error;

    fn try_from(time: Time) -> Result<civil::Time, Error> {
        let without_offset = Some(time).filter(|time| time.timezone_offset().is_none());
        without_offset
            .and_then(|time| civil_time(time.hour(), time.minute(), time.second(), time.nanosecond()))
            .ok_or_else(|| Error::no_counterpart(Datatype::Time, Requirement::WithoutOffset))
    }
}

/// The same offset as the `Offset` of `jiff`.
///
/// An offset with seconds or beyond 14 hours is refused. The error names `xs:dateTime`, whose values have such offsets.
impl TryFrom<Offset> for TimezoneOffset {
    type Error = Error;

    fn try_from(offset: Offset) -> Result<TimezoneOffset, Error> {
        offset::from_whole_seconds(offset.seconds())
    }
}

/// The same length as a `SignedDuration` of `jiff`.
///
/// A fraction below a nanosecond and more than `i64::MAX` seconds have no counterpart. A negative length can have one
/// second more.
impl TryFrom<DayTimeDuration> for SignedDuration {
    type Error = Error;

    fn try_from(duration: DayTimeDuration) -> Result<SignedDuration, Error> {
        let (seconds, nanoseconds) = length::to_signed_parts(duration)?;
        Ok(SignedDuration::new(seconds, nanoseconds))
    }
}

/// The span with so many months and with this length. `None` for a number beyond the range of `Span`.
fn span(months: u128, length: time::Duration) -> Option<Span> {
    let seconds = length.as_secs();
    let span = Span::new().try_years(i64::try_from(months / 12).ok()?).ok()?;
    let span = span.try_months(i64::try_from(months % 12).ok()?).ok()?;
    let span = span.try_hours((seconds / 3_600).cast_signed()).ok()?;
    let span = span.try_minutes((seconds / 60 % 60).cast_signed()).ok()?;
    let span = span.try_seconds((seconds % 60).cast_signed()).ok()?;
    let span = span.try_milliseconds(length.subsec_millis()).ok()?;
    let span = span.try_microseconds(length.subsec_micros() % 1_000).ok()?;
    span.try_nanoseconds(length.subsec_nanos() % 1_000).ok()
}

/// The same length as a `Span` of `jiff`, without days.
///
/// The months become years and months, and the seconds become hours, minutes, seconds and the parts of a second. A day
/// of XML Schema has 24 hours, and `P1D` and `PT24H` are one value. `Span` counts a day as one of the calendar, which
/// can have 23 or 25 hours in a time zone, so a span with days would have another length.
///
/// More than 19,998 years, more than 175,307,616 hours and a fraction below a nanosecond have no counterpart.
///
/// ```
/// use jiff::{Span, SpanFieldwise};
/// use xsd_rs::temporal::Duration;
///
/// let term: Duration = xsd_rs::parse("P14MT36H")?;
/// let span = Span::new().years(1).months(2).hours(36);
/// assert_eq!(SpanFieldwise(term.try_into()?), SpanFieldwise(span));
/// # Ok::<(), xsd_rs::Error>(())
/// ```
///
/// If you mean days of the calendar, say so with `Span::round`. For a span with months it needs a date instead, which
/// `SpanRound::relative` takes.
///
/// ```
/// use jiff::{Span, SpanFieldwise, SpanRound, Unit};
/// use xsd_rs::temporal::Duration;
///
/// let loan: Duration = xsd_rs::parse("P14DT12H")?;
/// let in_days = SpanRound::new().largest(Unit::Day).days_are_24_hours();
/// let span = Span::try_from(loan)?.round(in_days)?;
/// assert_eq!(
///     SpanFieldwise(span),
///     SpanFieldwise(Span::new().days(14).hours(12))
/// );
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
impl TryFrom<Duration> for Span {
    type Error = Error;

    fn try_from(duration: Duration) -> Result<Span, Error> {
        let (is_negative, length) = DayTimeDuration::from_seconds(duration.total_seconds())
            .and_then(DayTimeDuration::to_length)
            .map_err(|error| error.of_part_of(Datatype::Duration))?;
        let months = duration.total_months();
        let span = span(months.unsigned_abs(), length).ok_or_else(|| Error::no_counterpart(Datatype::Duration, Requirement::LengthInRange))?;
        Ok(if is_negative || months < 0 { span.negate() } else { span })
    }
}

/// A `Span` of `jiff` with the months as years and months. More than 19,998 years have no counterpart.
impl TryFrom<YearMonthDuration> for Span {
    type Error = Error;

    fn try_from(duration: YearMonthDuration) -> Result<Span, Error> {
        Span::try_from(Duration::from(duration)).map_err(|error| error.of_part_of(Datatype::YearMonthDuration))
    }
}

/// The same offset as an `Offset` of `jiff`.
impl From<TimezoneOffset> for Offset {
    fn from(offset: TimezoneOffset) -> Offset {
        // An offset of 14 hours is far from the end of the range of the other type, where the sum would panic.
        Offset::UTC + SignedDuration::from_secs(60 * i64::from(offset.minutes()))
    }
}

/// The date and time of day of the `civil::DateTime` of `jiff`, without an offset.
impl From<civil::DateTime> for DateTime {
    fn from(value: civil::DateTime) -> DateTime {
        DateTime::from_parts(Date::from(value.date()), Time::from(value.time()), None)
    }
}

/// The same instant as the `Timestamp` of `jiff`, with the offset of UTC.
impl From<Timestamp> for DateTime {
    fn from(timestamp: Timestamp) -> DateTime {
        DateTime::from(Offset::UTC.to_datetime(timestamp)).replace_timezone_offset(TimezoneOffset::UTC)
    }
}

/// The same instant as the `Timestamp` of `jiff`, with the offset of UTC.
impl From<Timestamp> for DateTimeStamp {
    fn from(timestamp: Timestamp) -> DateTimeStamp {
        DateTime::from(timestamp).assume_timezone_offset(TimezoneOffset::UTC)
    }
}

/// The day of the `civil::Date` of `jiff`, without an offset.
impl From<civil::Date> for Date {
    fn from(date: civil::Date) -> Date {
        Date::from_parts(date.year().into(), date.month().unsigned_abs(), date.day().unsigned_abs())
    }
}

/// The time of day of the `civil::Time` of `jiff`, without an offset.
impl From<civil::Time> for Time {
    fn from(time: civil::Time) -> Time {
        Time::from_parts(
            time.hour().unsigned_abs(),
            time.minute().unsigned_abs(),
            time.second().unsigned_abs(),
            time.subsec_nanosecond().unsigned_abs(),
        )
    }
}

/// The same length as the `SignedDuration` of `jiff`.
impl From<SignedDuration> for DayTimeDuration {
    fn from(duration: SignedDuration) -> DayTimeDuration {
        DayTimeDuration::from_length(duration.is_negative(), duration.unsigned_abs())
    }
}
