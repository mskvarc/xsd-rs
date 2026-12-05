use super::{UnsupportedDuration, format_duration};
use crate::{
    Datatype,
    DurationDatatype,
    ParseXsd,
    XsdValue,
    lexical::{LexicalFormOf, duration::InvalidDayTimeDuration},
};
use core::fmt;
use jiff::SignedDuration;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
/// Value space of the `xsd:dayTimeDuration` datatype: an exact number of
/// seconds, a duration with no months.
pub struct DayTimeDuration(SignedDuration);

impl DayTimeDuration {
    /// Creates a duration of `seconds`.
    pub const fn new(seconds: SignedDuration) -> Self {
        Self(seconds)
    }

    /// Returns the seconds of this duration.
    pub const fn seconds(&self) -> SignedDuration {
        self.0
    }

    /// Consumes this value, returning its lexical representation.
    pub fn into_string(self) -> String {
        self.to_string()
    }
}

impl From<SignedDuration> for DayTimeDuration {
    fn from(value: SignedDuration) -> Self {
        Self(value)
    }
}

impl From<DayTimeDuration> for SignedDuration {
    fn from(value: DayTimeDuration) -> Self {
        value.0
    }
}

impl XsdValue for DayTimeDuration {
    fn datatype(&self) -> Datatype {
        Datatype::Duration(DurationDatatype::DayTimeDuration)
    }
}

impl ParseXsd for DayTimeDuration {
    type LexicalForm = crate::lexical::DayTimeDuration;
}

#[derive(Debug, thiserror::Error)]
/// Error raised when parsing a string as an `xsd:dayTimeDuration` value.
pub enum DayTimeDurationFromStrError {
    #[error(transparent)]
    /// The string is not in the `xsd:dayTimeDuration` lexical space.
    Syntax(#[from] InvalidDayTimeDuration<String>),

    #[error(transparent)]
    /// The string is a valid lexical form but denotes a duration this crate
    /// does not support.
    Value(#[from] UnsupportedDuration),
}

impl FromStr for DayTimeDuration {
    type Err = DayTimeDurationFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lexical_value = crate::lexical::DayTimeDuration::new(s).map_err(InvalidDayTimeDuration::into_owned)?;
        lexical_value.try_as_value().map_err(Into::into)
    }
}

impl fmt::Display for DayTimeDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        format_duration(0, self.0, f)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for DayTimeDuration {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.into_string().serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for DayTimeDuration {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = DayTimeDuration;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a http://www.w3.org/2001/XMLSchema#dayTimeDuration")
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
