use chrono::FixedOffset;

use crate::{Datatype, ParseXsd, XsdValue, format_timezone};
use core::fmt;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:gDay` datatype: a day of the month, with an
/// optional timezone offset.
pub struct GDay {
    day: u8,
    offset: Option<FixedOffset>,
}

impl GDay {
    /// Creates a day of the month, or `None` if `day` is out of range.
    pub fn new(day: u8, offset: Option<FixedOffset>) -> Option<Self> {
        if (1..=31).contains(&day) { Some(Self { day, offset }) } else { None }
    }
}

impl XsdValue for GDay {
    fn datatype(&self) -> Datatype {
        Datatype::GDay
    }
}

impl ParseXsd for GDay {
    type LexicalForm = crate::lexical::GDay;
}

impl fmt::Display for GDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "---{:02}", self.day)?;

        format_timezone(self.offset, f)
    }
}
