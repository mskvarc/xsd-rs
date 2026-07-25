use chrono::{FixedOffset, NaiveTime, Timelike};

use crate::{Datatype, ParseXsd, XsdValue, format_nanoseconds, format_timezone};
use core::fmt;

#[derive(Debug, thiserror::Error)]
#[error("invalid time value")]
/// Error raised when a lexical form denotes no valid time value.
pub struct InvalidTimeValue;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:time` datatype: a time of day with an optional
/// timezone offset.
pub struct Time {
    /// Time of day.
    pub time: NaiveTime,
    /// Timezone offset, if the lexical form carried one.
    pub offset: Option<FixedOffset>,
}

impl Time {
    /// Creates a time from a naive time and an optional offset.
    pub fn new(time: NaiveTime, offset: Option<FixedOffset>) -> Self {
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

        format_nanoseconds(self.time.nanosecond(), f)?;
        format_timezone(self.offset, f)
    }
}
