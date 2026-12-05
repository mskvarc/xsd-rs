use jiff::{
    SignedDuration,
    Timestamp,
    ZonedDateTime,
    civil,
    tz::{Offset, TimeZone},
};
use std::{cmp::Ordering, fmt, hash::Hash, str::FromStr};

use super::{InvalidTimezone, instant, now_ms, to_timestamp};
use crate::{
    Datatype,
    DateTimeDatatype,
    DisplayYear,
    ParseXsd,
    UnsupportedYear,
    XsdValue,
    format_nanoseconds,
    format_timezone,
    lexical::{LexicalFormOf, date_time::InvalidDateTimeStamp},
};

#[derive(Debug, thiserror::Error)]
#[error("invalid datetimestamp value")]
/// Error raised when a lexical form denotes no valid date-time-stamp value.
pub struct InvalidDateTimeStampValue;

#[derive(Debug, thiserror::Error)]
/// Error raised when a lexical form cannot be turned into an
/// `xsd:dateTimeStamp` value.
pub enum DateTimeStampValueError {
    #[error(transparent)]
    /// The lexical form denotes no date-time-stamp value.
    Invalid(#[from] InvalidDateTimeStampValue),

    #[error(transparent)]
    /// The year is outside the range this crate supports.
    UnsupportedYear(#[from] UnsupportedYear),

    #[error(transparent)]
    /// The seconds are finer than this crate supports.
    UnsupportedPrecision(#[from] crate::UnsupportedPrecision),
}

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:dateTimeStamp` datatype: an `xsd:dateTime`
/// whose timezone offset is required.
pub struct DateTimeStamp {
    /// Date and time of day, in the timezone given by `offset`.
    pub date_time: civil::DateTime,
    /// Timezone offset, always present.
    pub offset: Offset,
}

impl DateTimeStamp {
    /// Creates a date-time-stamp from a naive date-time and an offset.
    pub fn new(date_time: civil::DateTime, offset: Offset) -> Self {
        Self { date_time, offset }
    }

    /// Returns a `DateTimeStamp` which corresponds to the current time and
    /// date.
    pub fn now() -> Self {
        Timestamp::now().into()
    }

    /// Returns a `DateTimeStamp` which corresponds to the current time and
    /// date, with millisecond precision (at most).
    pub fn now_ms() -> Self {
        now_ms().into()
    }

    /// Consumes this value, returning its lexical representation.
    pub fn into_string(self) -> String {
        self.to_string()
    }

    /// Returns the instant represented by this date-time-stamp, as a
    /// duration since the Unix epoch.
    fn instant(&self) -> SignedDuration {
        instant(self.date_time, self.offset)
    }
}

impl PartialEq for DateTimeStamp {
    fn eq(&self, other: &Self) -> bool {
        self.instant() == other.instant()
    }
}

impl PartialEq<Timestamp> for DateTimeStamp {
    fn eq(&self, other: &Timestamp) -> bool {
        self.instant() == other.as_duration()
    }
}

impl PartialEq<DateTimeStamp> for Timestamp {
    fn eq(&self, other: &DateTimeStamp) -> bool {
        self.as_duration() == other.instant()
    }
}

impl Eq for DateTimeStamp {}

impl Hash for DateTimeStamp {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.instant().hash(state)
    }
}

impl PartialOrd for DateTimeStamp {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialOrd<Timestamp> for DateTimeStamp {
    fn partial_cmp(&self, other: &Timestamp) -> Option<Ordering> {
        Some(self.instant().cmp(&other.as_duration()))
    }
}

impl PartialOrd<DateTimeStamp> for Timestamp {
    fn partial_cmp(&self, other: &DateTimeStamp) -> Option<Ordering> {
        Some(self.as_duration().cmp(&other.instant()))
    }
}

impl Ord for DateTimeStamp {
    fn cmp(&self, other: &Self) -> Ordering {
        self.instant().cmp(&other.instant())
    }
}

impl XsdValue for DateTimeStamp {
    fn datatype(&self) -> Datatype {
        Datatype::DateTime(DateTimeDatatype::DateTimeStamp)
    }
}

impl ParseXsd for DateTimeStamp {
    type LexicalForm = crate::lexical::DateTimeStamp;
}

impl fmt::Display for DateTimeStamp {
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
        format_timezone(Some(self.offset), f)
    }
}

#[derive(Debug, thiserror::Error)]
/// Error raised when parsing a string as an `xsd:dateTimeStamp` value.
pub enum DateTimeStampFromStrError {
    #[error(transparent)]
    /// The string is not in the `xsd:dateTimeStamp` lexical space.
    Syntax(#[from] InvalidDateTimeStamp<String>),

    #[error("invalid timezone")]
    /// The timezone cannot be applied to the date-time.
    Timezone(#[from] InvalidTimezone),

    #[error(transparent)]
    /// The string is a valid lexical form but denotes no date-time value
    /// this crate supports.
    Value(#[from] DateTimeStampValueError),
}

impl FromStr for DateTimeStamp {
    type Err = DateTimeStampFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lexical_value = crate::lexical::DateTimeStamp::new(s).map_err(|InvalidDateTimeStamp(s)| InvalidDateTimeStamp(s.to_owned()))?;
        lexical_value.try_as_value().map_err(Into::into)
    }
}

impl From<Timestamp> for DateTimeStamp {
    fn from(value: Timestamp) -> Self {
        Self::new(Offset::UTC.to_datetime(value), Offset::UTC)
    }
}

impl From<ZonedDateTime> for DateTimeStamp {
    fn from(value: ZonedDateTime) -> Self {
        Self::new(value.datetime(), value.offset())
    }
}

#[cfg(feature = "time")]
impl TryFrom<time::OffsetDateTime> for DateTimeStamp {
    type Error = UnsupportedYear;

    fn try_from(value: time::OffsetDateTime) -> Result<Self, UnsupportedYear> {
        let (date_time, offset) = super::from_time(value)?;
        Ok(Self::new(date_time, offset))
    }
}

impl TryFrom<DateTimeStamp> for Timestamp {
    type Error = InvalidTimezone;

    fn try_from(value: DateTimeStamp) -> Result<Self, InvalidTimezone> {
        to_timestamp(value.date_time, value.offset)
    }
}

impl TryFrom<DateTimeStamp> for ZonedDateTime {
    type Error = InvalidTimezone;

    fn try_from(value: DateTimeStamp) -> Result<Self, InvalidTimezone> {
        Ok(to_timestamp(value.date_time, value.offset)?.to_zoned_datetime(TimeZone::fixed(value.offset)))
    }
}

#[cfg(feature = "time")]
impl From<DateTimeStamp> for time::OffsetDateTime {
    fn from(value: DateTimeStamp) -> Self {
        super::to_time(value.date_time, value.offset)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for DateTimeStamp {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.into_string().serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for DateTimeStamp {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = DateTimeStamp;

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
    use super::{DateTimeStamp, DateTimeStampFromStrError};

    #[test]
    fn syntax_error_names_datatype_and_input() {
        let error = "2000-01-01T00:00:00".parse::<DateTimeStamp>().unwrap_err();

        assert!(matches!(error, DateTimeStampFromStrError::Syntax(_)));
        assert_eq!(error.to_string(), "invalid xsd:dateTimeStamp `2000-01-01T00:00:00`");
    }

    #[test]
    fn jiff_roundtrip_keeps_local_time() {
        let xsd: DateTimeStamp = "2002-05-31T13:07:12.5+01:00".parse().unwrap();

        let timestamp = jiff::Timestamp::try_from(xsd).unwrap();
        assert_eq!(timestamp.to_string(), "2002-05-31T12:07:12.5Z");
        assert_eq!(xsd, timestamp);

        let zoned = jiff::ZonedDateTime::try_from(xsd).unwrap();
        assert_eq!(DateTimeStamp::from(zoned).to_string(), "2002-05-31T13:07:12.5+01:00");
        assert_eq!(DateTimeStamp::from(timestamp), xsd);
    }

    #[test]
    fn equal_instants_hash_equally() {
        use std::hash::{BuildHasher, RandomState};

        let a: DateTimeStamp = "2002-05-31T13:07:12+01:00".parse().unwrap();
        let b: DateTimeStamp = "2002-05-31T12:07:12Z".parse().unwrap();
        let hasher = RandomState::new();

        assert_eq!(a, b);
        assert_eq!(hasher.hash_one(a), hasher.hash_one(b));
    }

    #[test]
    fn instants_beyond_timestamp_range() {
        use jiff::{civil::date, tz::Offset};

        let xsd = DateTimeStamp::new(date(9999, 12, 31).at(23, 0, 0, 0), Offset::constant(-5));
        let earlier = DateTimeStamp::new(date(9999, 12, 31).at(23, 0, 0, 0), Offset::UTC);

        assert!(jiff::Timestamp::try_from(xsd).is_err());
        assert!(earlier < xsd);
        assert!(jiff::Timestamp::MAX < xsd);
    }

    #[cfg(feature = "time")]
    #[test]
    fn jiff_time_roundtrip() {
        let expected_time = time::OffsetDateTime::from_unix_timestamp_nanos(1726661641326000001)
            .unwrap()
            .to_offset(time::UtcOffset::from_hms(2, 0, 0).unwrap());
        let xsd = DateTimeStamp::try_from(expected_time).unwrap();
        assert_eq!(xsd.to_string(), "2024-09-18T14:14:01.326000001+02:00");
        assert_eq!(xsd, jiff::Timestamp::from_nanosecond(1726661641326000001).unwrap());

        let time = time::OffsetDateTime::from(xsd);
        assert_eq!(time, expected_time);
        assert_eq!(time.offset(), expected_time.offset());
    }
}
