use chrono::FixedOffset;

use crate::{Datatype, DisplayYear, ParseXsd, XsdValue, format_timezone};
use core::fmt;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:gYear` datatype: a year, with an optional
/// timezone offset.
pub struct GYear {
    year: i32,
    offset: Option<FixedOffset>,
}

impl GYear {
    /// Creates a year.
    pub fn new(year: i32, offset: Option<FixedOffset>) -> Self {
        Self { year, offset }
    }
}

impl XsdValue for GYear {
    fn datatype(&self) -> Datatype {
        Datatype::GYear
    }
}

impl ParseXsd for GYear {
    type LexicalForm = crate::lexical::GYear;
}

impl fmt::Display for GYear {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        DisplayYear(self.year).fmt(f)?;
        format_timezone(self.offset, f)
    }
}
