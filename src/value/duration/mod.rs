use crate::{
    Datatype,
    DurationDatatype,
    ParseXsd,
    XsdValue,
    format_nanoseconds,
    lexical::{InvalidDuration, LexicalFormOf},
};
use core::{
    fmt,
    hash::{Hash, Hasher},
};
use jiff::{SignedDuration, Span};
use std::str::FromStr;

/// Value space of the `xsd:dayTimeDuration` datatype.
pub mod day_time_duration;
pub use day_time_duration::*;

/// Value space of the `xsd:yearMonthDuration` datatype.
pub mod year_month_duration;
pub use year_month_duration::*;

#[derive(Debug, thiserror::Error)]
#[error("duration outside the supported range")]
/// Error raised when a lexical form denotes a duration this crate cannot
/// represent.
///
/// XSD sets no bound on durations. This crate holds `xsd:duration` and
/// `xsd:yearMonthDuration` values in a [`jiff::Span`], which supports up to
/// 239,976 months (19,998 years) and 631,107,417,600 seconds (7,304,484 days)
/// either way, and `xsd:dayTimeDuration` values in a
/// [`jiff::SignedDuration`], which supports up to `i64::MAX` seconds either
/// way. Both exceed the 119,999 months and 31,622,400 seconds that XSD 1.1
/// Part 2 §5.4 requires of every processor. A duration outside this range is
/// not invalid: it is beyond what this crate can process.
pub struct UnsupportedDuration;

#[derive(Debug, thiserror::Error)]
/// Error raised when a lexical form cannot be turned into an `xsd:duration`
/// or `xsd:dayTimeDuration` value.
pub enum DurationValueError {
    #[error(transparent)]
    /// The duration is outside the range this crate supports.
    UnsupportedDuration(#[from] UnsupportedDuration),

    #[error(transparent)]
    /// The seconds are finer than this crate supports.
    UnsupportedPrecision(#[from] crate::UnsupportedPrecision),
}

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:duration` datatype: a number of months and an
/// exact number of seconds, both non-negative or both non-positive.
///
/// The value is a [`Span`] with only its months, seconds and nanoseconds
/// set, and fewer nanoseconds than a second. It adds to a date the way XSD
/// adds a duration to a `dateTime`: months first, then seconds.
pub struct Duration(Span);

impl Duration {
    /// Creates a duration from its months and seconds.
    ///
    /// Returns `None` if they have opposite signs, or if they are outside the
    /// range of a [`Span`].
    pub fn new(months: i32, seconds: SignedDuration) -> Option<Self> {
        if (months < 0 && seconds.is_positive()) || (months > 0 && seconds.is_negative()) {
            return None;
        }

        Span::new()
            .try_months(months)
            .and_then(|span| span.try_seconds(seconds.as_secs()))
            .and_then(|span| span.try_nanoseconds(seconds.subsec_nanos()))
            .ok()
            .map(Self)
    }

    /// Returns the months of this duration.
    pub fn months(&self) -> i32 {
        self.0.get_months()
    }

    /// Returns the seconds of this duration.
    pub fn seconds(&self) -> SignedDuration {
        // The nanoseconds are fewer than a second, so they fit an `i32`.
        SignedDuration::new(self.0.get_seconds(), self.0.get_nanoseconds() as i32)
    }

    /// Returns this duration as a [`Span`] of months, seconds and
    /// nanoseconds.
    pub fn as_span(&self) -> Span {
        self.0
    }

    /// Consumes this value, returning its lexical representation.
    pub fn into_string(self) -> String {
        self.to_string()
    }
}

impl PartialEq for Duration {
    fn eq(&self, other: &Self) -> bool {
        self.0.fieldwise() == other.0.fieldwise()
    }
}

impl Eq for Duration {}

impl Hash for Duration {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.fieldwise().hash(state)
    }
}

impl From<Duration> for Span {
    fn from(value: Duration) -> Self {
        value.0
    }
}

impl XsdValue for Duration {
    fn datatype(&self) -> Datatype {
        Datatype::Duration(DurationDatatype::Duration)
    }
}

impl ParseXsd for Duration {
    type LexicalForm = crate::lexical::Duration;
}

#[derive(Debug, thiserror::Error)]
/// Error raised when parsing a string as an `xsd:duration` value.
pub enum DurationFromStrError {
    #[error(transparent)]
    /// The string is not in the `xsd:duration` lexical space.
    Syntax(#[from] InvalidDuration<String>),

    #[error(transparent)]
    /// The string is a valid lexical form but denotes a duration this crate
    /// does not support.
    Value(#[from] DurationValueError),
}

impl FromStr for Duration {
    type Err = DurationFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lexical_value = crate::lexical::Duration::new(s).map_err(InvalidDuration::into_owned)?;
        lexical_value.try_as_value().map_err(Into::into)
    }
}

impl fmt::Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        format_duration(self.months(), self.seconds(), f)
    }
}

/// Writes the canonical lexical form of the duration of `months` and
/// `seconds`, which do not have opposite signs.
///
/// A zero duration is written `PT0S`, as XSD does for `xsd:duration` and
/// `xsd:dayTimeDuration`.
pub(crate) fn format_duration(months: i32, seconds: SignedDuration, f: &mut fmt::Formatter) -> fmt::Result {
    if months < 0 || seconds.is_negative() {
        f.write_str("-")?;
    }

    f.write_str("P")?;

    let months = months.unsigned_abs();
    let (year, month) = (months / 12, months % 12);

    if year > 0 {
        write!(f, "{year}Y")?;
    }

    if month > 0 {
        write!(f, "{month}M")?;
    }

    let seconds = seconds.unsigned_abs();
    let nanoseconds = seconds.subsec_nanos();
    let seconds = seconds.as_secs();
    let (day, seconds) = (seconds / 86_400, seconds % 86_400);
    let (hour, seconds) = (seconds / 3_600, seconds % 3_600);
    let (minute, second) = (seconds / 60, seconds % 60);

    if day > 0 {
        write!(f, "{day}D")?;
    }

    if hour > 0 || minute > 0 || second > 0 || nanoseconds > 0 || (months == 0 && day == 0) {
        f.write_str("T")?;

        if hour > 0 {
            write!(f, "{hour}H")?;
        }

        if minute > 0 {
            write!(f, "{minute}M")?;
        }

        if second > 0 || nanoseconds > 0 || (months == 0 && day == 0 && hour == 0 && minute == 0) {
            write!(f, "{second}")?;
            format_nanoseconds(nanoseconds, f)?;
            f.write_str("S")?;
        }
    }

    Ok(())
}

#[cfg(feature = "serde")]
impl serde::Serialize for Duration {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.into_string().serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Duration {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = Duration;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a http://www.w3.org/2001/XMLSchema#duration")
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
    use super::*;

    #[test]
    fn new() {
        let second = SignedDuration::from_secs(1);
        assert!(Duration::new(1, second).is_some());
        assert!(Duration::new(-1, -second).is_some());
        assert!(Duration::new(-1, SignedDuration::ZERO).is_some());
        assert!(Duration::new(1, -second).is_none());
        assert!(Duration::new(-1, second).is_none());
        assert!(Duration::new(239_977, SignedDuration::ZERO).is_none());

        let duration = Duration::new(-14, -SignedDuration::new(90_061, 5)).unwrap();
        assert_eq!(duration.months(), -14);
        assert_eq!(duration.seconds(), -SignedDuration::new(90_061, 5));
        assert_eq!(duration.to_string(), "-P1Y2M1DT1H1M1.000000005S");
    }
}
