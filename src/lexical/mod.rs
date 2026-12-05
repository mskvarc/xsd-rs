mod any_uri;
pub use any_uri::{AnyUri, AnyUriBuf, InvalidAnyUri};
mod base64_binary;
mod boolean;
pub mod date;
pub mod date_time;
mod decimal;
pub mod double;
pub mod duration;
pub mod float;
pub mod g_day;
pub mod g_month;
pub mod g_month_day;
pub mod g_year;
pub mod g_year_month;
mod grammar;
mod hex_binary;
mod q_name;
mod string;
pub mod time;
pub(crate) mod xml_name;

pub use base64_binary::*;
pub use boolean::*;
pub use date::{Date, DateBuf, InvalidDate};
pub use date_time::{DateTime, DateTimeBuf, DateTimeStamp, DateTimeStampBuf, InvalidDateTime};
pub(crate) use date_time::{parse_timezone, parse_year};
pub use decimal::*;
pub use double::{Double, DoubleBuf, InvalidDouble};
pub use duration::{DayTimeDuration, DayTimeDurationBuf, Duration, DurationBuf, InvalidDuration, YearMonthDuration, YearMonthDurationBuf};
pub use float::{Float, FloatBuf, InvalidFloat};
pub use g_day::{GDay, GDayBuf, InvalidGDay};
pub use g_month::{GMonth, GMonthBuf, InvalidGMonth};
pub use g_month_day::{GMonthDay, GMonthDayBuf, InvalidGMonthDay};
pub use g_year::{GYear, GYearBuf, InvalidGYear};
pub use g_year_month::{GYearMonth, GYearMonthBuf, InvalidGYearMonth};
pub use hex_binary::*;
pub use q_name::*;
pub use string::*;
pub use time::{InvalidTime, Time, TimeBuf};

/// Lexical type.
///
/// A type representing the *lexical space* of a datatype: the set of strings
/// that denote a value, before any interpretation into the value space.
pub trait Lexical {
    /// Error raised when a string is not in the lexical space.
    type Error;

    /// Parses `value`, borrowing it as a lexical form.
    ///
    /// Returns [`Self::Error`] if `value` is not in the lexical space.
    fn parse(value: &str) -> Result<&Self, Self::Error>;
}

impl Lexical for str {
    type Error = std::convert::Infallible;

    fn parse(value: &str) -> Result<&Self, Self::Error> {
        Ok(value)
    }
}

/// Lexical form of a value type `V`.
///
/// Bridges the lexical space to the value space: implementors know how to
/// interpret their textual form as a `V`.
pub trait LexicalFormOf<V>: Lexical {
    /// Error raised when the lexical form cannot be interpreted as a `V`.
    ///
    /// This is [`Infallible`](std::convert::Infallible) when every string in
    /// the lexical space denotes a value, which is the common case.
    type ValueError;

    /// Interprets this lexical form as a value.
    ///
    /// Returns [`Self::ValueError`] if the lexical form denotes no value of
    /// `V` — for instance a numeric literal that overflows the target type.
    fn try_as_value(&self) -> Result<V, Self::ValueError>;

    /// Interprets this lexical form as a value, without failure.
    ///
    /// Available only when [`Self::ValueError`] is uninhabited, so the
    /// interpretation cannot fail.
    fn as_value(&self) -> V
    where
        Self: LexicalFormOf<V, ValueError = std::convert::Infallible>,
    {
        unsafe {
            // SAFETY: the error type is not constructible.
            self.try_as_value().unwrap_unchecked()
        }
    }
}
