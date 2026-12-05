use jiff::tz::Offset;

use crate::{Datatype, DateTime, ParseXsd, XsdValue, format_timezone, macros::timeline_order, on_timeline};
use core::fmt;

/// Number of days of each month, February 29 included.
pub(crate) const MONTH_MAX_LEN: [u8; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:gMonthDay` datatype: a month and a day of the
/// month, with an optional timezone offset.
///
/// Equality and order are those of the [`DateTime`] at `00:00:00` of the day
/// in 1972, with the same timezone offset (XSD 1.1 Part 2 §D.2.1). 1972 is a
/// leap year, so `--02-29` is the day before `--03-01`.
pub struct GMonthDay {
    month: u8,
    day: u8,
    offset: Option<Offset>,
}

impl GMonthDay {
    /// Creates a month and day, or `None` if either is out of range.
    pub fn new(month: u8, day: u8, offset: Option<Offset>) -> Option<Self> {
        if month > 0 {
            let max_day = *MONTH_MAX_LEN.get(month as usize - 1)?;
            if (1..=max_day).contains(&day) {
                Some(Self { month, day, offset })
            } else {
                None
            }
        } else {
            None
        }
    }

    /// Returns the date-time at which this day of 1972 starts, the place
    /// XSD 1.1 gives it on the timeline.
    fn on_timeline(&self) -> DateTime {
        on_timeline(None, Some(self.month as i8), Some(self.day as i8), None, self.offset)
    }
}

timeline_order!(GMonthDay);

impl XsdValue for GMonthDay {
    fn datatype(&self) -> Datatype {
        Datatype::GMonthDay
    }
}

impl ParseXsd for GMonthDay {
    type LexicalForm = crate::lexical::GMonthDay;
}

impl fmt::Display for GMonthDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "--{:02}-{:02}", self.month, self.day)?;

        format_timezone(self.offset, f)
    }
}

#[cfg(test)]
mod tests {
    use super::{GMonthDay, MONTH_MAX_LEN};
    use crate::{EXTREME_OFFSETS, assert_consistent_order, lexical::LexicalFormOf};
    use jiff::{civil, tz::Offset};
    use std::{
        cmp::Ordering,
        hash::{BuildHasher, RandomState},
    };

    fn g_month_day(s: &str) -> GMonthDay {
        crate::lexical::GMonthDay::new(s).unwrap().as_value()
    }

    #[test]
    fn timeline_reference() {
        let on_timeline = g_month_day("--02-29+01:00").on_timeline();

        assert_eq!(on_timeline.date_time, civil::date(1972, 2, 29).at(0, 0, 0, 0));
        assert_eq!(on_timeline.offset, Some(Offset::constant(1)));
    }

    #[test]
    fn equality() {
        // Both start at 1972-12-15T11:00:00Z.
        let (a, b) = (g_month_day("--12-15-11:00"), g_month_day("--12-16+13:00"));
        assert_eq!(a, b);
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Equal));

        let state = RandomState::new();
        assert_eq!(state.hash_one(a), state.hash_one(b));

        assert_eq!(g_month_day("--01-31-11:00"), g_month_day("--02-01+13:00"));
        assert_ne!(g_month_day("--12-15-11:00"), g_month_day("--12-16+11:00"));
        assert_ne!(g_month_day("--12-15"), g_month_day("--12-15Z"));
    }

    #[test]
    fn order() {
        // XSD 1.1 Part 2 §3.3.12.1.
        assert_eq!(g_month_day("--12-12+13:00").partial_cmp(&g_month_day("--12-12+11:00")), Some(Ordering::Less));
        assert_eq!(g_month_day("--12-13").partial_cmp(&g_month_day("--12-12")), Some(Ordering::Greater));
    }

    #[test]
    fn leap_day() {
        // In 1972, a leap year, February 29 is the day before March 1.
        assert_ne!(g_month_day("--02-29"), g_month_day("--03-01"));
        assert_eq!(g_month_day("--02-29").partial_cmp(&g_month_day("--03-01")), Some(Ordering::Less));
        assert_eq!(g_month_day("--02-29Z").partial_cmp(&g_month_day("--03-01Z")), Some(Ordering::Less));
        assert_eq!(g_month_day("--02-28Z").partial_cmp(&g_month_day("--02-29Z")), Some(Ordering::Less));
        // 1972-02-29T14:00:00Z against 1972-02-29T10:00:00Z.
        assert_eq!(g_month_day("--02-29-14:00").partial_cmp(&g_month_day("--03-01+14:00")), Some(Ordering::Greater));
        assert_eq!(g_month_day("--02-29-10:00").partial_cmp(&g_month_day("--03-01+14:00")), Some(Ordering::Equal));
    }

    #[test]
    fn order_without_timezone() {
        // Without timezone, --02-29 starts between 1972-02-28T10:00:00Z and
        // 1972-02-29T14:00:00Z, which includes the start of --03-01+14:00.
        assert_eq!(g_month_day("--02-29").partial_cmp(&g_month_day("--03-01+14:00")), None);
        assert_eq!(g_month_day("--02-29").partial_cmp(&g_month_day("--02-29Z")), None);
        assert_eq!(g_month_day("--02-29").partial_cmp(&g_month_day("--03-01Z")), Some(Ordering::Less));
    }

    #[test]
    fn every_day() {
        let days: Vec<_> = (1..=12u8)
            .flat_map(|month| (1..=MONTH_MAX_LEN[usize::from(month) - 1]).map(move |day| (month, day)))
            .collect();
        assert_eq!(days.len(), 366);

        let state = RandomState::new();
        for &(month, day) in &days {
            for offset in EXTREME_OFFSETS {
                let value = GMonthDay::new(month, day, offset).unwrap();
                assert_eq!(value, value);
                state.hash_one(value);
            }
        }

        for pair in days.windows(2) {
            let [(m1, d1), (m2, d2)] = [pair[0], pair[1]];
            let (a, b) = (
                GMonthDay::new(m1, d1, Some(Offset::UTC)).unwrap(),
                GMonthDay::new(m2, d2, Some(Offset::UTC)).unwrap(),
            );
            assert_eq!(a.partial_cmp(&b), Some(Ordering::Less), "{a} < {b}");
        }

        let sample = [(1, 1), (2, 28), (2, 29), (3, 1), (12, 31)];
        let values: Vec<_> = sample
            .iter()
            .flat_map(|&(month, day)| EXTREME_OFFSETS.map(|offset| GMonthDay::new(month, day, offset).unwrap()))
            .collect();
        assert_consistent_order(&values);
    }
}
