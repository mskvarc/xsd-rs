use jiff::tz::Offset;

use crate::{Datatype, DateTime, ParseXsd, XsdValue, format_timezone, macros::timeline_order, on_timeline};
use core::fmt;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:gDay` datatype: a day of the month, with an
/// optional timezone offset.
///
/// Equality and order are those of the [`DateTime`] at `00:00:00` of the day
/// in December 1972, with the same timezone offset (XSD 1.1 Part 2 §D.2.1).
/// They do not wrap around the end of the month: `---01+13:00` is less than
/// `---31-13:00`.
pub struct GDay {
    day: u8,
    offset: Option<Offset>,
}

impl GDay {
    /// Creates a day of the month, or `None` if `day` is out of range.
    pub fn new(day: u8, offset: Option<Offset>) -> Option<Self> {
        if (1..=31).contains(&day) { Some(Self { day, offset }) } else { None }
    }

    /// Returns the date-time at which this day of December 1972 starts, the
    /// place XSD 1.1 gives it on the timeline.
    fn on_timeline(&self) -> DateTime {
        on_timeline(None, None, Some(self.day as i8), None, self.offset)
    }
}

timeline_order!(GDay);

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

#[cfg(test)]
mod tests {
    use super::GDay;
    use crate::{EXTREME_OFFSETS, assert_consistent_order, lexical::LexicalFormOf};
    use jiff::{civil, tz::Offset};
    use std::{
        cmp::Ordering,
        hash::{BuildHasher, RandomState},
    };

    fn g_day(s: &str) -> GDay {
        crate::lexical::GDay::new(s).unwrap().as_value()
    }

    #[test]
    fn timeline_reference() {
        let on_timeline = g_day("---31-14:00").on_timeline();

        assert_eq!(on_timeline.date_time, civil::date(1972, 12, 31).at(0, 0, 0, 0));
        assert_eq!(on_timeline.offset, Some(Offset::constant(-14)));
    }

    #[test]
    fn equality() {
        // XSD 1.1 Part 2 §3.3.13.1.
        let (a, b) = (g_day("---15-11:00"), g_day("---16+13:00"));
        assert_eq!(a, b);
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Equal));

        let state = RandomState::new();
        assert_eq!(state.hash_one(a), state.hash_one(b));

        assert_ne!(g_day("---15-11:00"), g_day("---16+11:00"));
        assert_ne!(g_day("---15"), g_day("---15Z"));
    }

    #[test]
    fn order() {
        // XSD 1.1 Part 2 §3.3.13.1.
        assert_eq!(g_day("---15").partial_cmp(&g_day("---16")), Some(Ordering::Less));
        assert_eq!(g_day("---15-13:00").partial_cmp(&g_day("---16+13:00")), Some(Ordering::Greater));
        assert_eq!(g_day("---01+13:00").partial_cmp(&g_day("---31-13:00")), Some(Ordering::Less));
    }

    #[test]
    fn order_without_timezone() {
        // XSD 1.1 Part 2 §3.3.13.1: ---15-13:00 is after ---16+14:00 and
        // before ---16-14:00.
        assert_eq!(g_day("---15-13:00").partial_cmp(&g_day("---16")), None);
        assert_eq!(g_day("---15").partial_cmp(&g_day("---15Z")), None);
        assert_eq!(g_day("---15").partial_cmp(&g_day("---16Z")), Some(Ordering::Less));
    }

    #[test]
    fn extremes() {
        let values: Vec<_> = (1..=31).flat_map(|day| EXTREME_OFFSETS.map(|offset| GDay::new(day, offset).unwrap())).collect();

        assert_consistent_order(&values);
    }
}
