use jiff::tz::Offset;

use crate::{Datatype, DateTime, DisplayYear, ParseXsd, XsdValue, format_timezone, is_supported_year, macros::timeline_order, on_timeline};
use core::fmt;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:gYear` datatype: a year, with an optional
/// timezone offset.
///
/// Equality and order are those of the [`DateTime`] at `00:00:00` on
/// December 31 of the year, with the same timezone offset (XSD 1.1 Part 2
/// §D.2.1).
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

    /// Returns the date-time at which December 31 of this year starts, the
    /// place XSD 1.1 gives this year on the timeline.
    fn on_timeline(&self) -> DateTime {
        on_timeline(Some(self.year), None, None, None, self.offset)
    }
}

timeline_order!(GYear);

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

#[cfg(test)]
mod tests {
    use super::GYear;
    use crate::{EXTREME_OFFSETS, assert_consistent_order, lexical::LexicalFormOf};
    use jiff::{civil, tz::Offset};
    use std::{
        cmp::Ordering,
        hash::{BuildHasher, RandomState},
    };

    fn g_year(s: &str) -> GYear {
        crate::lexical::GYear::new(s).unwrap().try_as_value().unwrap()
    }

    #[test]
    fn timeline_reference() {
        let on_timeline = g_year("2001+01:00").on_timeline();

        assert_eq!(on_timeline.date_time, civil::date(2001, 12, 31).at(0, 0, 0, 0));
        assert_eq!(on_timeline.offset, Some(Offset::constant(1)));
    }

    #[test]
    fn equality() {
        // Two years are at least 365 days apart on the timeline, far more than
        // an offset shifts them: a year equals only itself at the same offset.
        let (a, b) = (g_year("2000Z"), g_year("2000+00:00"));
        assert_eq!(a, b);
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Equal));

        let state = RandomState::new();
        assert_eq!(state.hash_one(a), state.hash_one(b));

        assert_ne!(g_year("2000Z"), g_year("2000+01:00"));
        assert_ne!(g_year("2000"), g_year("2000Z"));
        assert_ne!(g_year("2000"), g_year("2001"));
    }

    #[test]
    fn order() {
        assert_eq!(g_year("1999-14:00").partial_cmp(&g_year("2000+14:00")), Some(Ordering::Less));
        assert_eq!(g_year("0000").partial_cmp(&g_year("-0001")), Some(Ordering::Greater));
        assert_eq!(g_year("2000+01:00").partial_cmp(&g_year("2000Z")), Some(Ordering::Less));
    }

    #[test]
    fn order_without_timezone() {
        assert_eq!(g_year("2000").partial_cmp(&g_year("2000Z")), None);
        assert_eq!(g_year("2000").partial_cmp(&g_year("2000-13:00")), None);
        assert_eq!(g_year("2000").partial_cmp(&g_year("2001Z")), Some(Ordering::Less));
    }

    #[test]
    fn extremes() {
        let years = [-9999, -9998, 0, 9998, 9999];
        let values: Vec<_> = years
            .iter()
            .flat_map(|&year| EXTREME_OFFSETS.map(|offset| GYear::new(year, offset).unwrap()))
            .collect();

        assert_consistent_order(&values);
        assert!(g_year("-9999+14:00") < g_year("9999-14:00"));
    }
}
