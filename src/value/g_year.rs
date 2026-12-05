use jiff::tz::Offset;

use crate::{Datatype, DisplayYear, ParseXsd, XsdValue, format_timezone, is_supported_year};
use core::fmt;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:gYear` datatype: a year, with an optional
/// timezone offset.
pub struct GYear {
    year: i16,
    offset: Option<Offset>,
}

impl GYear {
    /// Creates a year, or `None` if `year` is outside -9999..=9999, the
    /// range this crate supports (see [`UnsupportedYear`](crate::UnsupportedYear)).
    pub fn new(year: i16, offset: Option<Offset>) -> Option<Self> {
        is_supported_year(year).then_some(Self { year, offset })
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
        DisplayYear(self.year.into()).fmt(f)?;
        format_timezone(self.offset, f)
    }
}
