use jiff::{civil, tz::Offset};

use crate::{Datatype, DateTime, ParseXsd, XsdValue, format_nanoseconds, format_timezone, macros::timeline_order, on_timeline};
use core::fmt;

#[derive(Debug, thiserror::Error)]
#[error("seconds finer than nanoseconds")]
/// Error raised when a lexical form has seconds finer than this crate can
/// represent.
///
/// XSD sets no bound on the precision of seconds. This crate holds them in
/// nanoseconds, as `jiff` does, past the milliseconds that XSD 1.1 Part 2
/// §5.4 requires of every processor. A lexical form with a nonzero digit
/// past the ninth fraction digit is not invalid: it is beyond what this crate
/// can process, and dropping the digit would change the value.
pub struct UnsupportedPrecision;

#[derive(Debug, thiserror::Error)]
/// Error raised when a lexical form cannot be turned into an `xsd:time`
/// value.
pub enum TimeValueError {
    #[error(transparent)]
    /// The seconds are finer than this crate supports.
    UnsupportedPrecision(#[from] UnsupportedPrecision),
}

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:time` datatype: a time of day with an optional
/// timezone offset.
///
/// Equality and order are those of the [`DateTime`] at this time of day on
/// `1972-12-31`, with the same timezone offset (XSD 1.1 Part 2 §D.2.1). They
/// do not wrap around midnight: `23:00:00-03:00` is greater than
/// `02:00:00Z`, as it falls on the next day in UTC.
pub struct Time {
    /// Time of day.
    pub time: civil::Time,
    /// Timezone offset, if the lexical form carried one.
    pub offset: Option<Offset>,
}

impl Time {
    /// Creates a time from a naive time and an optional offset.
    pub fn new(time: civil::Time, offset: Option<Offset>) -> Self {
        Self { time, offset }
    }

    /// Returns the date-time of this time of day on `1972-12-31`, the place
    /// XSD 1.1 gives it on the timeline.
    fn on_timeline(&self) -> DateTime {
        on_timeline(None, None, None, Some(self.time), self.offset)
    }
}

timeline_order!(Time);

impl XsdValue for Time {
    fn datatype(&self) -> Datatype {
        Datatype::Time
    }
}

impl ParseXsd for Time {
    type LexicalForm = crate::lexical::Time;
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}:{:02}", self.time.hour(), self.time.minute(), self.time.second())?;

        format_nanoseconds(self.time.subsec_nanosecond().unsigned_abs(), f)?;
        format_timezone(self.offset, f)
    }
}

#[cfg(test)]
mod tests {
    use super::Time;
    use crate::{EXTREME_OFFSETS, assert_consistent_order, lexical::LexicalFormOf};
    use jiff::{civil, tz::Offset};
    use std::{
        cmp::Ordering,
        hash::{BuildHasher, RandomState},
    };

    fn time(s: &str) -> Time {
        crate::lexical::Time::new(s).unwrap().try_as_value().unwrap()
    }

    #[test]
    fn timeline_reference() {
        let on_timeline = time("13:20:00.5-05:00").on_timeline();

        assert_eq!(on_timeline.date_time, civil::date(1972, 12, 31).at(13, 20, 0, 500_000_000));
        assert_eq!(on_timeline.offset, Some(Offset::constant(-5)));
    }

    #[test]
    fn equality() {
        let (a, b) = (time("12:00:00+01:00"), time("11:00:00Z"));
        assert_eq!(a, b);
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Equal));

        let state = RandomState::new();
        assert_eq!(state.hash_one(a), state.hash_one(b));

        // XSD 1.1 Part 2 §3.3.8.1.
        assert_eq!(time("05:00:00-03:00"), time("10:00:00+02:00"));
        assert_eq!(time("24:00:00Z"), time("00:00:00Z"));
        assert_ne!(time("12:00:00+01:00"), time("12:00:00Z"));
        assert_ne!(time("12:00:00"), time("12:00:00Z"));
    }

    #[test]
    fn order() {
        assert_eq!(time("10:00:00").partial_cmp(&time("10:00:00.000000001")), Some(Ordering::Less));
        assert_eq!(time("12:00:00+01:00").partial_cmp(&time("11:30:00Z")), Some(Ordering::Less));
        assert_eq!(time("12:00:00-01:00").partial_cmp(&time("12:30:00Z")), Some(Ordering::Greater));
    }

    #[test]
    fn order_near_midnight() {
        // No wrap-around: a time keeps the day its offset puts it on in UTC.
        // XSD 1.1 Part 2 §3.3.8.1: `23:00:00-03:00` is `02:00:00Z` of the
        // next day.
        assert_eq!(time("23:00:00-03:00").partial_cmp(&time("02:00:00Z")), Some(Ordering::Greater));
        assert_eq!(time("00:30:00+01:00").partial_cmp(&time("00:00:00Z")), Some(Ordering::Less));
        assert_eq!(time("23:30:00-01:00").partial_cmp(&time("23:59:59Z")), Some(Ordering::Greater));
        assert_eq!(time("00:00:00+14:00").partial_cmp(&time("23:59:59-14:00")), Some(Ordering::Less));
    }

    #[test]
    fn order_without_timezone() {
        // Without timezone, 00:00:00 is between 1972-12-30T10:00:00Z and
        // 1972-12-31T14:00:00Z.
        assert_eq!(time("00:00:00").partial_cmp(&time("00:00:00Z")), None);
        assert_eq!(time("00:00:00").partial_cmp(&time("13:59:59Z")), None);
        assert_eq!(time("00:00:00").partial_cmp(&time("14:00:00Z")), None);
        assert_eq!(time("00:00:00").partial_cmp(&time("14:00:01Z")), Some(Ordering::Less));
        assert_eq!(time("12:00:00").partial_cmp(&time("00:00:00+03:00")), Some(Ordering::Greater));
    }

    #[test]
    fn extremes() {
        let times = [civil::Time::MIN, civil::time(0, 30, 0, 0), civil::time(23, 30, 0, 0), civil::Time::MAX];
        let values: Vec<_> = times.iter().flat_map(|&t| EXTREME_OFFSETS.map(|offset| Time::new(t, offset))).collect();

        assert_consistent_order(&values);
    }
}
