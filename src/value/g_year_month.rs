use chrono::FixedOffset;

use crate::{Datatype, DisplayYear, ParseXsd, XsdValue, format_timezone};
use core::fmt;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:gYearMonth` datatype: a year and a month, with
/// an optional timezone offset.
pub struct GYearMonth {
    year: i32,
    month: u8,
    offset: Option<FixedOffset>,
}

impl GYearMonth {
    /// Creates a year and month, or `None` if `month` is out of range.
    pub fn new(year: i32, month: u8, offset: Option<FixedOffset>) -> Option<Self> {
        if (1..=12).contains(&month) {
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
        write!(f, "{}-{:02}", DisplayYear(self.year), self.month)?;

        format_timezone(self.offset, f)
    }
}
