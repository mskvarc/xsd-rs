use jiff::tz::Offset;

use crate::{Datatype, DateTime, ParseXsd, XsdValue, format_timezone, macros::timeline_order, on_timeline};
use core::fmt;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:gMonth` datatype: a month, with an optional
/// timezone offset.
///
/// Equality and order are those of the [`DateTime`] at `00:00:00` on the last
/// day of the month in 1972, a leap year, with the same timezone offset
/// (XSD 1.1 Part 2 §D.2.1).
pub struct GMonth {
    month: u8,
    offset: Option<Offset>,
}

impl GMonth {
    /// Creates a month, or `None` if `month` is out of range.
    pub fn new(month: u8, offset: Option<Offset>) -> Option<Self> {
        if (1..=12).contains(&month) { Some(Self { month, offset }) } else { None }
    }

    /// Returns the date-time at which the last day of this month in 1972
    /// starts, the place XSD 1.1 gives this month on the timeline.
    fn on_timeline(&self) -> DateTime {
        on_timeline(None, Some(self.month as i8), None, None, self.offset)
    }
}

timeline_order!(GMonth);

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

#[cfg(test)]
mod tests {
    use super::GMonth;
    use crate::{EXTREME_OFFSETS, assert_consistent_order, lexical::LexicalFormOf};
    use jiff::{civil, tz::Offset};
    use std::{
        cmp::Ordering,
        hash::{BuildHasher, RandomState},
    };

    fn g_month(s: &str) -> GMonth {
        crate::lexical::GMonth::new(s).unwrap().as_value()
    }

    #[test]
    fn timeline_reference() {
        // The last day of the month in 1972, a leap year: XSD 1.1 Part 2
        // §D.2.1.
        let on_timeline = g_month("--02").on_timeline();
        assert_eq!(on_timeline.date_time, civil::date(1972, 2, 29).at(0, 0, 0, 0));
        assert_eq!(on_timeline.offset, None);

        let on_timeline = g_month("--12-05:00").on_timeline();
        assert_eq!(on_timeline.date_time, civil::date(1972, 12, 31).at(0, 0, 0, 0));
        assert_eq!(on_timeline.offset, Some(Offset::constant(-5)));
    }

    #[test]
    fn equality() {
        // Two months are at least 28 days apart on the timeline, far more than
        // an offset shifts them: a month equals only itself at the same offset.
        let (a, b) = (g_month("--02Z"), g_month("--02+00:00"));
        assert_eq!(a, b);
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Equal));

        let state = RandomState::new();
        assert_eq!(state.hash_one(a), state.hash_one(b));

        assert_ne!(g_month("--02Z"), g_month("--02+01:00"));
        assert_ne!(g_month("--02"), g_month("--02Z"));
        assert_ne!(g_month("--02"), g_month("--03"));
    }

    #[test]
    fn order() {
        assert_eq!(g_month("--01Z").partial_cmp(&g_month("--02-14:00")), Some(Ordering::Less));
        assert_eq!(g_month("--03").partial_cmp(&g_month("--02")), Some(Ordering::Greater));
        assert_eq!(g_month("--02-14:00").partial_cmp(&g_month("--03+14:00")), Some(Ordering::Less));
    }

    #[test]
    fn order_without_timezone() {
        assert_eq!(g_month("--02").partial_cmp(&g_month("--02Z")), None);
        assert_eq!(g_month("--02").partial_cmp(&g_month("--02-13:00")), None);
        assert_eq!(g_month("--02").partial_cmp(&g_month("--03+14:00")), Some(Ordering::Less));
    }

    #[test]
    fn extremes() {
        let values: Vec<_> = (1..=12)
            .flat_map(|month| EXTREME_OFFSETS.map(|offset| GMonth::new(month, offset).unwrap()))
            .collect();

        assert_consistent_order(&values);
    }
}
