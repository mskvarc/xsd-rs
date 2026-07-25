use chrono::{Datelike, FixedOffset, NaiveDate};

use crate::{
    Datatype,
    DisplayYear,
    ParseXsd,
    XsdValue,
    format_timezone,
    lexical::{InvalidDate, LexicalFormOf},
};
use core::fmt;
use std::str::FromStr;

#[derive(Debug, thiserror::Error)]
#[error("invalid date value")]
/// Error raised when a lexical form denotes no valid date value.
pub struct InvalidDateValue;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:date` datatype: a calendar date with an
/// optional timezone offset.
pub struct Date {
    /// Calendar date.
    pub date: NaiveDate,
    /// Timezone offset, if the lexical form carried one.
    pub offset: Option<FixedOffset>,
}

impl Date {
    /// Creates a date from a naive date and an optional offset.
    pub fn new(date: NaiveDate, offset: Option<FixedOffset>) -> Self {
        Self { date, offset }
    }
}

#[derive(Debug, thiserror::Error)]
/// Error raised when parsing a string as an `xsd:date` value.
pub enum DateFromStrError {
    #[error("invalid date syntax")]
    /// The string is not in the `xsd:date` lexical space.
    Syntax(#[from] InvalidDate<String>),

    #[error(transparent)]
    /// The string is a valid lexical form but denotes no date value.
    Value(#[from] InvalidDateValue),
}

impl FromStr for Date {
    type Err = DateFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lexical_value = crate::lexical::Date::new(s).map_err(|InvalidDate(s)| InvalidDate(s.to_owned()))?;
        lexical_value.try_as_value().map_err(Into::into)
    }
}

impl XsdValue for Date {
    fn datatype(&self) -> Datatype {
        Datatype::Date
    }
}

impl ParseXsd for Date {
    type LexicalForm = crate::lexical::Date;
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{:02}-{:02}", DisplayYear(self.date.year()), self.date.month(), self.date.day())?;

        format_timezone(self.offset, f)
    }
}
