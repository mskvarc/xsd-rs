use jiff::{civil, tz::Offset};

use crate::{
    Datatype,
    DateTime,
    DisplayYear,
    ParseXsd,
    XsdValue,
    format_timezone,
    lexical::{InvalidDate, LexicalFormOf},
    macros::timeline_order,
    on_timeline,
};
use core::fmt;
use std::str::FromStr;

#[derive(Debug, thiserror::Error)]
#[error("invalid date value")]
/// Error raised when a lexical form denotes no valid date value.
pub struct InvalidDateValue;

#[derive(Debug, thiserror::Error)]
#[error("year outside the supported range -9999..=9999")]
/// Error raised when a lexical form has a year this crate cannot represent.
///
/// XSD sets no bound on years. This crate supports the years of
/// `jiff::civil::Date`, -9999 to 9999, which include the 0 to 9999 that
/// XSD 1.1 Part 2 §5.4 requires of every processor. A year outside this
/// range is not invalid: it is beyond what this crate can process.
pub struct UnsupportedYear;

/// Checks whether this crate supports `year`: whether it lies in
/// -9999..=9999, the years of `jiff::civil::Date`.
pub(crate) fn is_supported_year(year: i16) -> bool {
    (civil::Date::MIN.year()..=civil::Date::MAX.year()).contains(&year)
}

#[derive(Debug, thiserror::Error)]
/// Error raised when a lexical form cannot be turned into an `xsd:date`
/// value.
pub enum DateValueError {
    #[error(transparent)]
    /// The lexical form denotes no date value.
    Invalid(#[from] InvalidDateValue),

    #[error(transparent)]
    /// The year is outside the range this crate supports.
    UnsupportedYear(#[from] UnsupportedYear),
}

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:date` datatype: a calendar date with an
/// optional timezone offset.
///
/// Equality and order are those of the [`DateTime`] at `00:00:00` of the
/// date, with the same timezone offset (XSD 1.1 Part 2 §D.2.1).
pub struct Date {
    /// Calendar date.
    pub date: civil::Date,
    /// Timezone offset, if the lexical form carried one.
    pub offset: Option<Offset>,
}

impl Date {
    /// Creates a date from a naive date and an optional offset.
    pub fn new(date: civil::Date, offset: Option<Offset>) -> Self {
        Self { date, offset }
    }

    /// Returns the date-time at which this date starts, the place XSD 1.1
    /// gives it on the timeline.
    fn on_timeline(&self) -> DateTime {
        on_timeline(Some(self.date.year()), Some(self.date.month()), Some(self.date.day()), None, self.offset)
    }
}

timeline_order!(Date);

#[derive(Debug, thiserror::Error)]
/// Error raised when parsing a string as an `xsd:date` value.
pub enum DateFromStrError {
    #[error(transparent)]
    /// The string is not in the `xsd:date` lexical space.
    Syntax(#[from] InvalidDate<String>),

    #[error(transparent)]
    /// The string is a valid lexical form but denotes no date value this
    /// crate supports.
    Value(#[from] DateValueError),
}

impl FromStr for Date {
    type Err = DateFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lexical_value = crate::lexical::Date::new(s).map_err(|InvalidDate(s)| InvalidDate(s.to_owned()))?;
        lexical_value.try_as_value().map_err(Into::into)
    }
}

impl XsdValue for Date {
    fn datatype(&self) -> Datatype {
        Datatype::Date
    }
}

impl ParseXsd for Date {
    type LexicalForm = crate::lexical::Date;
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{:02}-{:02}", DisplayYear(self.date.year().into()), self.date.month(), self.date.day())?;

        format_timezone(self.offset, f)
    }
}

#[cfg(test)]
mod tests {
    use super::{Date, DateFromStrError};
    use crate::{EXTREME_OFFSETS, assert_consistent_order};
    use jiff::{civil, tz::Offset};
    use std::{
        cmp::Ordering,
        hash::{BuildHasher, RandomState},
    };

    fn date(s: &str) -> Date {
        s.parse().unwrap()
    }

    #[test]
    fn syntax_error_names_datatype_and_input() {
        let error = "2000-13-01".parse::<Date>().unwrap_err();

        assert!(matches!(error, DateFromStrError::Syntax(_)));
        assert_eq!(error.to_string(), "invalid xsd:date `2000-13-01`");
    }

    #[test]
    fn timeline_reference() {
        let on_timeline = date("2002-10-10+13:00").on_timeline();

        assert_eq!(on_timeline.date_time, civil::date(2002, 10, 10).at(0, 0, 0, 0));
        assert_eq!(on_timeline.offset, Some(Offset::constant(13)));
    }

    #[test]
    fn equality() {
        // XSD 1.1 Part 2 §3.3.9.1: both start at 1999-12-31T11:00:00Z.
        let (a, b) = (date("2000-01-01+13:00"), date("1999-12-31-11:00"));
        assert_eq!(a, b);
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Equal));

        let state = RandomState::new();
        assert_eq!(state.hash_one(a), state.hash_one(b));

        assert_ne!(date("2000-01-01+13:00"), date("2000-01-01-11:00"));
        assert_ne!(date("2000-01-01"), date("2000-01-01Z"));
    }

    #[test]
    fn order() {
        assert_eq!(date("2000-01-01Z").partial_cmp(&date("2000-01-02Z")), Some(Ordering::Less));
        assert_eq!(date("2000-01-02").partial_cmp(&date("2000-01-01")), Some(Ordering::Greater));
        // 2000-01-01T14:00:00Z against 2000-01-01T10:00:00Z.
        assert_eq!(date("2000-01-01-14:00").partial_cmp(&date("2000-01-02+14:00")), Some(Ordering::Greater));
    }

    #[test]
    fn order_without_timezone() {
        // Without timezone, 2000-01-01 starts between 1999-12-31T10:00:00Z
        // and 2000-01-01T14:00:00Z.
        assert_eq!(date("2000-01-01").partial_cmp(&date("2000-01-01Z")), None);
        assert_eq!(date("2000-01-01").partial_cmp(&date("2000-01-01-13:59")), None);
        assert_eq!(date("2000-01-01").partial_cmp(&date("2000-01-02Z")), Some(Ordering::Less));
        assert_eq!(date("2000-01-01").partial_cmp(&date("1999-12-31Z")), Some(Ordering::Greater));
    }

    #[test]
    fn extremes() {
        let days = [civil::Date::MIN, civil::date(-9999, 1, 2), civil::date(9999, 12, 30), civil::Date::MAX];
        let values: Vec<_> = days.iter().flat_map(|&day| EXTREME_OFFSETS.map(|offset| Date::new(day, offset))).collect();

        assert_consistent_order(&values);
        assert!(date("-9999-01-01+14:00") < date("9999-12-31-14:00"));
    }
}
