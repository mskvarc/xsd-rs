use jiff::tz::Offset;

use crate::{Datatype, DisplayYear, ParseXsd, XsdValue, format_timezone, is_supported_year};
use core::fmt;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:gYearMonth` datatype: a year and a month, with
/// an optional timezone offset.
pub struct GYearMonth {
    year: i16,
    month: u8,
    offset: Option<Offset>,
}

impl GYearMonth {
    /// Creates a year and month, or `None` if `month` is outside 1..=12 or
    /// `year` is outside -9999..=9999, the range this crate supports (see
    /// [`UnsupportedYear`](crate::UnsupportedYear)).
    pub fn new(year: i16, month: u8, offset: Option<Offset>) -> Option<Self> {
        if (1..=12).contains(&month) && is_supported_year(year) {
            Some(Self { year, month, offset })
        } else {
            None
        }
    }
}

impl XsdValue for GYearMonth {
    fn datatype(&self) -> Datatype {
        Datatype::GYearMonth
    }
}

impl ParseXsd for GYearMonth {
    type LexicalForm = crate::lexical::GYearMonth;
}

impl fmt::Display for GYearMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{:02}", DisplayYear(self.year.into()), self.month)?;

        format_timezone(self.offset, f)
    }
}
