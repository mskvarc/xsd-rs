use chrono::FixedOffset;

use crate::{Datatype, ParseXsd, XsdValue, format_timezone};
use core::fmt;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:gMonth` datatype: a month, with an optional
/// timezone offset.
pub struct GMonth {
    month: u8,
    offset: Option<FixedOffset>,
}

impl GMonth {
    /// Creates a month, or `None` if `month` is out of range.
    pub fn new(month: u8, offset: Option<FixedOffset>) -> Option<Self> {
        if (1..=12).contains(&month) { Some(Self { month, offset }) } else { None }
    }
}

impl XsdValue for GMonth {
    fn datatype(&self) -> Datatype {
        Datatype::GMonth
    }
}

impl ParseXsd for GMonth {
    type LexicalForm = crate::lexical::GMonth;
}

impl fmt::Display for GMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "--{:02}", self.month)?;

        format_timezone(self.offset, f)
    }
}
