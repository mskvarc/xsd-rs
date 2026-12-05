use jiff::tz::Offset;

use crate::{Datatype, DateTime, DisplayYear, ParseXsd, XsdValue, format_timezone, is_supported_year, macros::timeline_order, on_timeline};
use core::fmt;

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:gYearMonth` datatype: a year and a month, with
/// an optional timezone offset.
///
/// Equality and order are those of the [`DateTime`] at `00:00:00` on the last
/// day of the month, with the same timezone offset (XSD 1.1 Part 2 §D.2.1).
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

    /// Returns the date-time at which the last day of this month starts, the
    /// place XSD 1.1 gives this month on the timeline.
    fn on_timeline(&self) -> DateTime {
        on_timeline(Some(self.year), Some(self.month as i8), None, None, self.offset)
    }
}

timeline_order!(GYearMonth);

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

#[cfg(test)]
mod tests {
    use super::GYearMonth;
    use crate::{EXTREME_OFFSETS, assert_consistent_order, lexical::LexicalFormOf};
    use jiff::{civil, tz::Offset};
    use std::{
        cmp::Ordering,
        hash::{BuildHasher, RandomState},
    };

    fn g_year_month(s: &str) -> GYearMonth {
        crate::lexical::GYearMonth::new(s).unwrap().try_as_value().unwrap()
    }

    #[test]
    fn timeline_reference() {
        // The last day of the month: XSD 1.1 Part 2 §D.2.1.
        let on_timeline = g_year_month("2001-02").on_timeline();
        assert_eq!(on_timeline.date_time, civil::date(2001, 2, 28).at(0, 0, 0, 0));
        assert_eq!(on_timeline.offset, None);

        let on_timeline = g_year_month("2000-02+01:00").on_timeline();
        assert_eq!(on_timeline.date_time, civil::date(2000, 2, 29).at(0, 0, 0, 0));
        assert_eq!(on_timeline.offset, Some(Offset::constant(1)));
    }

    #[test]
    fn equality() {
        // Two months are at least 28 days apart on the timeline, far more than
        // an offset shifts them: a month equals only itself at the same offset.
        let (a, b) = (g_year_month("2000-02Z"), g_year_month("2000-02+00:00"));
        assert_eq!(a, b);
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Equal));

        let state = RandomState::new();
        assert_eq!(state.hash_one(a), state.hash_one(b));

        assert_ne!(g_year_month("2000-02Z"), g_year_month("2000-02-01:00"));
        assert_ne!(g_year_month("2000-02"), g_year_month("2000-02Z"));
        assert_ne!(g_year_month("2000-02"), g_year_month("2000-03"));
    }

    #[test]
    fn order() {
        assert_eq!(g_year_month("2000-01Z").partial_cmp(&g_year_month("2000-02+14:00")), Some(Ordering::Less));
        assert_eq!(g_year_month("2001-01").partial_cmp(&g_year_month("2000-12")), Some(Ordering::Greater));
        assert_eq!(g_year_month("2000-02-14:00").partial_cmp(&g_year_month("2000-03+14:00")), Some(Ordering::Less));
    }

    #[test]
    fn order_without_timezone() {
        assert_eq!(g_year_month("2000-02").partial_cmp(&g_year_month("2000-02Z")), None);
        assert_eq!(g_year_month("2000-02").partial_cmp(&g_year_month("2000-02+13:00")), None);
        assert_eq!(g_year_month("2000-02").partial_cmp(&g_year_month("2000-03-14:00")), Some(Ordering::Less));
    }

    #[test]
    fn extremes() {
        let values: Vec<_> = [-9999, 9999]
            .iter()
            .flat_map(|&year| (1..=12).flat_map(move |month| EXTREME_OFFSETS.map(|offset| GYearMonth::new(year, month, offset).unwrap())))
            .collect();

        assert_consistent_order(&values);
        assert!(g_year_month("-9999-01+14:00") < g_year_month("9999-12-14:00"));
    }
}
