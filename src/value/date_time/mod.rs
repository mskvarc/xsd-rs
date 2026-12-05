use jiff::{
    SignedDuration,
    Timestamp,
    ZonedDateTime,
    civil,
    tz::{Offset, TimeZone},
};
use std::{cmp::Ordering, fmt, hash::Hash, str::FromStr};

use crate::{
    Datatype,
    DateTimeDatatype,
    ParseXsd,
    UnsupportedYear,
    XsdValue,
    lexical::{InvalidDateTime, LexicalFormOf},
    utils::div_rem,
};

mod date_time_stamp;
pub use date_time_stamp::*;

#[derive(Debug, thiserror::Error)]
#[error("missing timezone")]
/// Error raised when a timezone is required but absent.
pub struct MissingTimezone;

#[derive(Debug, thiserror::Error)]
#[error("{0} at offset {1} is outside the range of `jiff::Timestamp`")]
/// Error raised when a date-time cannot be expressed in the given timezone:
/// the instant it denotes is outside the range of `jiff::Timestamp`, which
/// stops short of the ends of the civil range by up to 26 hours.
pub struct InvalidTimezone(civil::DateTime, Offset);

#[derive(Debug, thiserror::Error)]
/// Error raised while resolving the timezone of a date-time.
pub enum TimezoneError {
    #[error(transparent)]
    /// The timezone is absent.
    Missing(#[from] MissingTimezone),

    #[error(transparent)]
    /// The timezone cannot be applied to the date-time.
    Invalid(#[from] InvalidTimezone),
}

#[derive(Debug, thiserror::Error)]
#[error("invalid datetime value")]
/// Error raised when a lexical form denotes no valid date-time value.
pub struct InvalidDateTimeValue;

#[derive(Debug, thiserror::Error)]
/// Error raised when a lexical form cannot be turned into an `xsd:dateTime`
/// value.
pub enum DateTimeValueError {
    #[error(transparent)]
    /// The lexical form denotes no date-time value.
    Invalid(#[from] InvalidDateTimeValue),

    #[error(transparent)]
    /// The year is outside the range this crate supports.
    UnsupportedYear(#[from] UnsupportedYear),

    #[error(transparent)]
    /// The seconds are finer than this crate supports.
    UnsupportedPrecision(#[from] crate::UnsupportedPrecision),
}

/// Timezone offset of the earliest instant an `xsd:dateTime` without
/// timezone may denote.
const EARLIEST_OFFSET: Offset = Offset::constant(14);

/// Timezone offset of the latest instant an `xsd:dateTime` without timezone
/// may denote.
const LATEST_OFFSET: Offset = Offset::constant(-14);

/// Origin of the instants returned by [`instant`].
const UNIX_EPOCH: civil::DateTime = civil::date(1970, 1, 1).at(0, 0, 0, 0);

/// Returns the instant `date_time` denotes at `offset`, as a duration since
/// the Unix epoch.
///
/// Unlike `Offset::to_timestamp`, it never fails, so it can order and hash
/// every value.
pub(crate) fn instant(date_time: civil::DateTime, offset: Offset) -> SignedDuration {
    date_time.duration_since(UNIX_EPOCH) - SignedDuration::from_secs(offset.seconds().into())
}

/// Returns the instant `date_time` denotes at `offset`.
pub(crate) fn to_timestamp(date_time: civil::DateTime, offset: Offset) -> Result<Timestamp, InvalidTimezone> {
    offset.to_timestamp(date_time).map_err(|_| InvalidTimezone(date_time, offset))
}

/// Date whose properties fill in the absent ones of a date/time value placed
/// on the timeline: that of `1972-12-31T00:00:00`, XSD 1.1 Part 2 §D.2.1.
///
/// 1972 is a leap year, so `--02-29` has a place on the timeline.
const TIMELINE_REFERENCE: civil::Date = civil::date(1972, 12, 31);

/// Returns the `xsd:dateTime` whose place on the timeline is that of the
/// date/time value with the given properties, absent ones as `None`.
///
/// XSD 1.1 Part 2 §D.2.1 orders the values of every date/time datatype but
/// `xsd:duration` by their `·timeOnTimeline·` (§E.3.4), which fills in each
/// absent property from `1972-12-31T00:00:00`, except that an absent day of a
/// present month is the last day of that month. When only one of two values
/// has a timezone, §D.2.1 imputes `+14:00` and `-14:00` to the other, as for
/// `xsd:dateTime`. The value returned keeps the offset, absent or not, so the
/// date/time types share the equality, hashing and order of [`DateTime`].
///
/// `year`, `month` and `day` must denote a date that exists, as every
/// date/time value type guarantees: an absent year is 1972, a leap year.
pub(crate) fn on_timeline(year: Option<i16>, month: Option<i8>, day: Option<i8>, time: Option<civil::Time>, offset: Option<Offset>) -> DateTime {
    let year = year.unwrap_or(TIMELINE_REFERENCE.year());
    let date = match (month, day) {
        (Some(month), None) => civil::Date::new(year, month, 1).map(civil::Date::last_of_month),
        (month, day) => civil::Date::new(year, month.unwrap_or(TIMELINE_REFERENCE.month()), day.unwrap_or(TIMELINE_REFERENCE.day())),
    }
    .expect("date/time values hold only dates that exist");

    DateTime::new(date.to_datetime(time.unwrap_or(civil::Time::midnight())), offset)
}

/// Checks, for every pair of `values`, that `PartialEq` holds exactly when
/// `PartialOrd` returns `Some(Equal)`, that `PartialOrd` is antisymmetric,
/// and that equal values hash alike.
#[cfg(test)]
pub(crate) fn assert_consistent_order<T: PartialOrd + Hash + fmt::Debug>(values: &[T]) {
    use std::hash::BuildHasher;

    let state = std::hash::RandomState::new();
    for a in values {
        for b in values {
            let order = a.partial_cmp(b);
            assert_eq!(a == b, order == Some(Ordering::Equal), "{a:?} == {b:?}");
            assert_eq!(b.partial_cmp(a), order.map(Ordering::reverse), "{a:?} <=> {b:?}");
            if a == b {
                assert_eq!(state.hash_one(a), state.hash_one(b), "hash {a:?} == hash {b:?}");
            }
        }
    }
}

/// Offsets that test the ends of the timeline: those XSD allows furthest
/// from UTC, those `jiff` allows furthest from UTC, and none.
#[cfg(test)]
pub(crate) const EXTREME_OFFSETS: [Option<Offset>; 5] = [
    None,
    Some(Offset::constant(14)),
    Some(Offset::constant(-14)),
    Some(Offset::MAX),
    Some(Offset::MIN),
];

/// Returns the current instant, truncated to milliseconds.
pub(crate) fn now_ms() -> Timestamp {
    let now = Timestamp::now();
    let ns = now.subsec_nanosecond();
    Timestamp::new(now.as_second(), ns - ns % 1_000_000).unwrap_or(now)
}

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:dateTime` datatype: a date and a time of day,
/// with an optional timezone offset.
pub struct DateTime {
    /// Date and time of day, in the timezone given by `offset`.
    pub date_time: civil::DateTime,
    /// Timezone offset, if the lexical form carried one.
    pub offset: Option<Offset>,
}

impl DateTime {
    /// Creates a date-time from a naive date-time and an optional offset.
    pub fn new(date_time: civil::DateTime, offset: Option<Offset>) -> Self {
        Self { date_time, offset }
    }

    /// Returns a `DateTime` which corresponds to the current time and date.
    pub fn now() -> Self {
        Timestamp::now().into()
    }

    /// Returns a `DateTime` which corresponds to the current time and date,
    /// with millisecond precision (at most).
    pub fn now_ms() -> Self {
        now_ms().into()
    }

    /// Consumes this value, returning its lexical representation.
    pub fn into_string(self) -> String {
        self.to_string()
    }

    /// Returns the earliest instant represented by this date/time: the
    /// instant itself if it has a timezone, otherwise the instant at
    /// `+14:00`.
    pub fn earliest(&self) -> Result<Timestamp, InvalidTimezone> {
        to_timestamp(self.date_time, self.offset.unwrap_or(EARLIEST_OFFSET))
    }

    /// Returns the latest instant represented by this date/time: the instant
    /// itself if it has a timezone, otherwise the instant at `-14:00`.
    pub fn latest(&self) -> Result<Timestamp, InvalidTimezone> {
        to_timestamp(self.date_time, self.offset.unwrap_or(LATEST_OFFSET))
    }

    /// Returns the earliest and latest instants represented by this
    /// date/time, as durations since the Unix epoch.
    fn bounds(&self) -> (SignedDuration, SignedDuration) {
        match self.offset {
            Some(offset) => {
                let instant = instant(self.date_time, offset);
                (instant, instant)
            }
            None => (instant(self.date_time, EARLIEST_OFFSET), instant(self.date_time, LATEST_OFFSET)),
        }
    }
}

impl PartialEq for DateTime {
    fn eq(&self, other: &Self) -> bool {
        self.bounds() == other.bounds()
    }
}

impl Eq for DateTime {}

impl Hash for DateTime {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bounds().hash(state)
    }
}

impl PartialOrd for DateTime {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self.offset.is_none() && other.offset.is_none() {
            return Some(self.date_time.cmp(&other.date_time));
        }

        let (self_earliest, self_latest) = self.bounds();
        let (other_earliest, other_latest) = other.bounds();
        match (self_latest.cmp(&other_earliest), self_earliest.cmp(&other_latest)) {
            (Ordering::Equal, Ordering::Equal) => Some(Ordering::Equal),
            (Ordering::Less, Ordering::Less) => Some(Ordering::Less),
            (Ordering::Greater, Ordering::Greater) => Some(Ordering::Greater),
            _ => None,
        }
    }
}

impl XsdValue for DateTime {
    fn datatype(&self) -> Datatype {
        Datatype::DateTime(DateTimeDatatype::DateTime)
    }
}

impl ParseXsd for DateTime {
    type LexicalForm = crate::lexical::DateTime;
}

impl fmt::Display for DateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}-{:02}-{:02}T{:02}:{:02}:{:02}",
            DisplayYear(self.date_time.year().into()),
            self.date_time.month(),
            self.date_time.day(),
            self.date_time.hour(),
            self.date_time.minute(),
            self.date_time.second()
        )?;

        format_nanoseconds(self.date_time.subsec_nanosecond().unsigned_abs(), f)?;
        format_timezone(self.offset, f)
    }
}

pub(crate) fn format_nanoseconds(ns: u32, f: &mut fmt::Formatter) -> fmt::Result {
    let mut nano = ns % 1_000_000_000;

    if nano == 0 {
        Ok(())
    } else {
        let mut buffer = *b".000000000";
        let mut i = 10;
        let mut trailing = true;
        let mut end = 10;
        while nano > 0 {
            i -= 1;
            let (rest, d) = div_rem(nano, 10);
            nano = rest;

            if trailing {
                if d == 0 {
                    end = i;
                    continue;
                } else {
                    trailing = false;
                }
            }

            buffer[i] = b'0' + d as u8;
        }

        let string = unsafe { std::str::from_utf8_unchecked(&buffer[..end]) };

        f.write_str(string)
    }
}

pub(crate) fn format_timezone(tz: Option<Offset>, f: &mut fmt::Formatter) -> fmt::Result {
    match tz {
        Some(tz) => {
            if tz.seconds() == 0 {
                write!(f, "Z")
            } else {
                let tz = if tz.seconds() > 0 {
                    write!(f, "+")?;
                    tz.seconds() as u32
                } else {
                    write!(f, "-")?;
                    -tz.seconds() as u32
                };

                let tz_minutes = tz / 60;
                let hours = tz_minutes / 60;
                let minutes = tz_minutes % 60;
                write!(f, "{hours:02}:{minutes:02}")
            }
        }
        None => Ok(()),
    }
}

pub(crate) struct DisplayYear(pub i32);

impl fmt::Display for DisplayYear {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_negative() {
            write!(f, "-{:04}", -self.0)
        } else {
            write!(f, "{:04}", self.0)
        }
    }
}

#[derive(Debug, thiserror::Error)]
/// Error raised when parsing a string as an `xsd:dateTime` value.
pub enum DateTimeFromStrError {
    #[error(transparent)]
    /// The string is not in the `xsd:dateTime` lexical space.
    Syntax(#[from] InvalidDateTime<String>),

    #[error(transparent)]
    /// The string is a valid lexical form but denotes no date-time value
    /// this crate supports.
    Value(#[from] DateTimeValueError),
}

impl FromStr for DateTime {
    type Err = DateTimeFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lexical_value = crate::lexical::DateTime::new(s).map_err(|InvalidDateTime(s)| InvalidDateTime(s.to_owned()))?;
        lexical_value.try_as_value().map_err(Into::into)
    }
}

impl From<Timestamp> for DateTime {
    fn from(value: Timestamp) -> Self {
        Self::new(Offset::UTC.to_datetime(value), Some(Offset::UTC))
    }
}

impl From<ZonedDateTime> for DateTime {
    fn from(value: ZonedDateTime) -> Self {
        Self::new(value.datetime(), Some(value.offset()))
    }
}

#[cfg(feature = "time")]
impl TryFrom<time::OffsetDateTime> for DateTime {
    type Error = UnsupportedYear;

    fn try_from(value: time::OffsetDateTime) -> Result<Self, UnsupportedYear> {
        let (date_time, offset) = from_time(value)?;
        Ok(Self::new(date_time, Some(offset)))
    }
}

impl TryFrom<DateTime> for Timestamp {
    type Error = TimezoneError;

    fn try_from(value: DateTime) -> Result<Self, TimezoneError> {
        let offset = value.offset.ok_or(MissingTimezone)?;
        Ok(to_timestamp(value.date_time, offset)?)
    }
}

impl TryFrom<DateTime> for ZonedDateTime {
    type Error = TimezoneError;

    fn try_from(value: DateTime) -> Result<Self, TimezoneError> {
        let offset = value.offset.ok_or(MissingTimezone)?;
        Ok(to_timestamp(value.date_time, offset)?.to_zoned_datetime(TimeZone::fixed(offset)))
    }
}

#[cfg(feature = "time")]
impl TryFrom<DateTime> for time::OffsetDateTime {
    type Error = MissingTimezone;

    fn try_from(value: DateTime) -> Result<Self, MissingTimezone> {
        let offset = value.offset.ok_or(MissingTimezone)?;
        Ok(to_time(value.date_time, offset))
    }
}

/// Splits a `time::OffsetDateTime` into its local date-time and offset.
#[cfg(feature = "time")]
pub(crate) fn from_time(value: time::OffsetDateTime) -> Result<(civil::DateTime, Offset), UnsupportedYear> {
    // Fails only for years `time` supports with its `large-dates` feature.
    let year = i16::try_from(value.year()).map_err(|_| UnsupportedYear)?;
    let date = civil::Date::new(year, u8::from(value.month()) as i8, value.day() as i8).map_err(|_| UnsupportedYear)?;
    let time = civil::Time::new(value.hour() as i8, value.minute() as i8, value.second() as i8, value.nanosecond() as i32)
        .expect("`time::Time` is a valid time of day");
    let offset = Offset::from_seconds(value.offset().whole_seconds()).expect("`time::UtcOffset` is within -25:59:59..=25:59:59");

    Ok((civil::DateTime::from_parts(date, time), offset))
}

/// Joins a local date-time and an offset into a `time::OffsetDateTime`.
#[cfg(feature = "time")]
pub(crate) fn to_time(date_time: civil::DateTime, offset: Offset) -> time::OffsetDateTime {
    let month = time::Month::try_from(date_time.month().unsigned_abs()).expect("`jiff` months are 1..=12");
    let date = time::Date::from_calendar_date(date_time.year().into(), month, date_time.day().unsigned_abs()).expect("`time` supports years -9999..=9999");
    let time = time::Time::from_hms_nano(
        date_time.hour().unsigned_abs(),
        date_time.minute().unsigned_abs(),
        date_time.second().unsigned_abs(),
        date_time.subsec_nanosecond().unsigned_abs(),
    )
    .expect("`jiff` times are valid times of day");
    let offset = time::UtcOffset::from_whole_seconds(offset.seconds()).expect("`jiff` offsets are within -25:59:59..=25:59:59");

    time::PrimitiveDateTime::new(date, time).assume_offset(offset)
}

#[cfg(feature = "serde")]
impl serde::Serialize for DateTime {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.into_string().serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for DateTime {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = DateTime;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a http://www.w3.org/2001/XMLSchema#dateTime")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                v.parse().map_err(|e| E::custom(e))
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

#[cfg(test)]
mod tests {
    use super::{DateTime, DateTimeFromStrError};

    #[test]
    fn syntax_error_names_datatype_and_input() {
        let error = "2000-13-01T00:00:00".parse::<DateTime>().unwrap_err();

        assert!(matches!(error, DateTimeFromStrError::Syntax(_)));
        assert_eq!(error.to_string(), "invalid xsd:dateTime `2000-13-01T00:00:00`");
    }

    #[test]
    fn jiff_roundtrip_keeps_local_time() {
        let xsd: DateTime = "2002-05-31T13:07:12.5+01:00".parse().unwrap();

        let timestamp = jiff::Timestamp::try_from(xsd).unwrap();
        assert_eq!(timestamp.to_string(), "2002-05-31T12:07:12.5Z");

        let zoned = jiff::ZonedDateTime::try_from(xsd).unwrap();
        assert_eq!(DateTime::from(zoned).to_string(), "2002-05-31T13:07:12.5+01:00");
        assert_eq!(DateTime::from(timestamp), xsd);
    }

    #[test]
    fn instants_beyond_timestamp_range() {
        use jiff::{civil::date, tz::Offset};

        let xsd = DateTime::new(date(9999, 12, 31).at(23, 0, 0, 0), Some(Offset::constant(-5)));
        let earlier = DateTime::new(date(9999, 12, 31).at(23, 0, 0, 0), Some(Offset::UTC));

        assert!(jiff::Timestamp::try_from(xsd).is_err());
        assert!(earlier < xsd);
    }

    #[test]
    fn ordering_without_timezone() {
        let a: DateTime = "2002-05-31T13:07:12".parse().unwrap();
        let b: DateTime = "2002-05-31T13:07:13".parse().unwrap();
        let near: DateTime = "2002-05-31T13:07:12Z".parse().unwrap();
        let far: DateTime = "2002-06-02T13:07:12Z".parse().unwrap();

        assert_eq!(a.partial_cmp(&a), Some(std::cmp::Ordering::Equal));
        assert!(a < b);
        assert_eq!(a.partial_cmp(&near), None);
        assert!(a < far);
    }

    #[cfg(feature = "time")]
    #[test]
    fn jiff_time_roundtrip() {
        let expected_time = time::OffsetDateTime::from_unix_timestamp_nanos(1726661641326000001)
            .unwrap()
            .to_offset(time::UtcOffset::from_hms(2, 0, 0).unwrap());
        let xsd = DateTime::try_from(expected_time).unwrap();
        assert_eq!(xsd.to_string(), "2024-09-18T14:14:01.326000001+02:00");

        let timestamp = jiff::Timestamp::try_from(xsd).unwrap();
        assert_eq!(timestamp, jiff::Timestamp::from_nanosecond(1726661641326000001).unwrap());

        let time = time::OffsetDateTime::try_from(xsd).unwrap();
        assert_eq!(time, expected_time);
        assert_eq!(time.offset(), expected_time.offset());
    }
}
