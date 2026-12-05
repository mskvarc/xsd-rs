use jiff::{civil, tz::Offset};

use crate::{Datatype, ParseXsd, XsdValue, format_nanoseconds, format_timezone};
use core::fmt;

#[derive(Debug, thiserror::Error)]
#[error("invalid time value")]
/// Error raised when a lexical form denotes no valid time value.
pub struct InvalidTimeValue;

#[derive(Debug, thiserror::Error)]
#[error("seconds finer than nanoseconds")]
/// Error raised when a lexical form has seconds finer than this crate can
/// represent.
///
/// XSD sets no bound on the precision of seconds. This crate holds them in
/// nanoseconds, as `jiff` does, past the milliseconds that XSD 1.1 Part 2
/// §5.4 requires of every processor. A lexical form with a nonzero digit
/// past the ninth fraction digit is not invalid: it is beyond what this crate
/// can process, and dropping the digit would change the value.
pub struct UnsupportedPrecision;

#[derive(Debug, thiserror::Error)]
/// Error raised when a lexical form cannot be turned into an `xsd:time`
/// value.
pub enum TimeValueError {
    #[error(transparent)]
    /// The lexical form denotes no time value.
    Invalid(#[from] InvalidTimeValue),

    #[error(transparent)]
    /// The seconds are finer than this crate supports.
    UnsupportedPrecision(#[from] UnsupportedPrecision),
}

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:time` datatype: a time of day with an optional
/// timezone offset.
pub struct Time {
    /// Time of day.
    pub time: civil::Time,
    /// Timezone offset, if the lexical form carried one.
    pub offset: Option<Offset>,
}

impl Time {
    /// Creates a time from a naive time and an optional offset.
    pub fn new(time: civil::Time, offset: Option<Offset>) -> Self {
        Self { time, offset }
    }
}

impl XsdValue for Time {
    fn datatype(&self) -> Datatype {
        Datatype::Time
    }
}

impl ParseXsd for Time {
    type LexicalForm = crate::lexical::Time;
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}:{:02}", self.time.hour(), self.time.minute(), self.time.second())?;

        format_nanoseconds(self.time.subsec_nanosecond().unsigned_abs(), f)?;
        format_timezone(self.offset, f)
    }
}
