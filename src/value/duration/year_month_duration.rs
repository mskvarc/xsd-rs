use super::{UnsupportedDuration, format_duration};
use crate::{
    Datatype,
    DurationDatatype,
    ParseXsd,
    XsdValue,
    lexical::{LexicalFormOf, duration::InvalidYearMonthDuration},
};
use core::{
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
};
use jiff::{SignedDuration, Span};
use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:yearMonthDuration` datatype: a number of months,
/// a duration with no seconds.
///
/// The value is a [`Span`] with only its months set.
pub struct YearMonthDuration(Span);

impl YearMonthDuration {
    /// Creates a duration of `months`.
    ///
    /// Returns `None` if `months` is outside the range of a [`Span`],
    /// -239,976 to 239,976.
    pub fn new(months: i32) -> Option<Self> {
        Span::new().try_months(months).ok().map(Self)
    }

    /// Returns the months of this duration.
    pub fn months(&self) -> i32 {
        self.0.get_months()
    }

    /// Returns this duration as a [`Span`] of months.
    pub fn as_span(&self) -> Span {
        self.0
    }

    /// Consumes this value, returning its lexical representation.
    pub fn into_string(self) -> String {
        self.to_string()
    }
}

impl PartialEq for YearMonthDuration {
    fn eq(&self, other: &Self) -> bool {
        self.months() == other.months()
    }
}

impl Eq for YearMonthDuration {}

impl PartialOrd for YearMonthDuration {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for YearMonthDuration {
    fn cmp(&self, other: &Self) -> Ordering {
        self.months().cmp(&other.months())
    }
}

impl Hash for YearMonthDuration {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.months().hash(state)
    }
}

impl From<YearMonthDuration> for Span {
    fn from(value: YearMonthDuration) -> Self {
        value.0
    }
}

impl XsdValue for YearMonthDuration {
    fn datatype(&self) -> Datatype {
        Datatype::Duration(DurationDatatype::YearMonthDuration)
    }
}

impl ParseXsd for YearMonthDuration {
    type LexicalForm = crate::lexical::YearMonthDuration;
}

#[derive(Debug, thiserror::Error)]
/// Error raised when parsing a string as an `xsd:yearMonthDuration` value.
pub enum YearMonthDurationFromStrError {
    #[error(transparent)]
    /// The string is not in the `xsd:yearMonthDuration` lexical space.
    Syntax(#[from] InvalidYearMonthDuration<String>),

    #[error(transparent)]
    /// The string is a valid lexical form but denotes a duration this crate
    /// does not support.
    Value(#[from] UnsupportedDuration),
}

impl FromStr for YearMonthDuration {
    type Err = YearMonthDurationFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lexical_value = crate::lexical::YearMonthDuration::new(s).map_err(InvalidYearMonthDuration::into_owned)?;
        lexical_value.try_as_value().map_err(Into::into)
    }
}

impl fmt::Display for YearMonthDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.months() {
            // `PT0S` is not in the `xsd:yearMonthDuration` lexical space.
            0 => f.write_str("P0M"),
            months => format_duration(months, SignedDuration::ZERO, f),
        }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for YearMonthDuration {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.into_string().serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for YearMonthDuration {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = YearMonthDuration;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a http://www.w3.org/2001/XMLSchema#yearMonthDuration")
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
