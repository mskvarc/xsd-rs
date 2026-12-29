//! `xs:date`.

use crate::{
    Datatype,
    Error,
    error::{ErrorKind, cause::Requirement},
    temporal::{
        DateTime,
        Time,
        TimezoneOffset,
        model::Properties,
        timeline::Moment,
        value::{date_time_value, optional_offset, with_properties},
    },
    xsd_type::total_cmp,
};

/// A value of `xs:date`, a day of the Gregorian calendar with an optional offset (XSD 1.1 Part 2 section 3.3.9).
///
/// ```
/// use xsd_rs::temporal::{Date, TimezoneOffset};
///
/// let date: Date = xsd_rs::parse("2002-10-10+00:00")?;
/// assert_eq!((date.year(), date.month(), date.day()), (2002, 10, 10));
/// assert_eq!(
///     date,
///     Date::new(2002, 10, 10)?.replace_timezone_offset(TimezoneOffset::UTC)
/// );
/// assert_eq!(date.to_string(), "2002-10-10Z");
/// assert!(Date::new(2001, 2, 29).is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct Date {
    /// The value.
    moment: Moment,
}

impl Date {
    /// The date with this year, month and day, without an offset. Months and days count from 1.
    ///
    /// ```
    /// use xsd_rs::{
    ///     error::{ErrorKind, Limit},
    ///     temporal::Date,
    /// };
    ///
    /// // The age of the universe, as RDF data has it. No year has a 30 February.
    /// let refused = |month, day| {
    ///     let error = Date::new(-13_798_000_000, month, day).err();
    ///     error.map(|error| (error.kind(), error.limit()))
    /// };
    /// assert_eq!(
    ///     refused(1, 1),
    ///     Some((ErrorKind::Unsupported, Some(Limit::Year)))
    /// );
    /// assert_eq!(refused(2, 30), Some((ErrorKind::ValueSpace, None)));
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](crate::error::ErrorKind::ValueSpace) if the calendar has no such day, and
    /// [`Unsupported`](crate::error::ErrorKind::Unsupported) for any other day in a year that doesn't fit an `i32`.
    #[doc(alias = "from_ymd")]
    pub fn new(year: i64, month: u8, day: u8) -> Result<Date, Error> {
        let properties = Properties {
            year: Some(year),
            month: Some(month),
            day: Some(day),
            time: None,
        };
        properties.checked_value(Datatype::Date, None).map(|moment| Date { moment })
    }

    /// This day at a time of day (XQuery 1.0 and XPath 2.0 Functions and Operators section 5.2).
    ///
    /// The result has the offset that both have, or that one of them has. If neither has one, it has none.
    /// [`DateTime::date`] and [`DateTime::time`] are the way back.
    ///
    /// ```
    /// use xsd_rs::temporal::{Date, Time, TimezoneOffset};
    ///
    /// let day = Date::new(2025, 6, 1)?;
    /// let opening: Time = xsd_rs::parse("09:30:00+02:00")?;
    /// assert_eq!(day.at(opening)?.to_string(), "2025-06-01T09:30:00+02:00");
    ///
    /// let day_in_utc = day.replace_timezone_offset(TimezoneOffset::UTC);
    /// assert!(day_in_utc.at(opening).is_err());
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](ErrorKind::ValueSpace) if the two have different offsets.
    #[doc(alias("and_time", "combine"))]
    pub fn at(self, time: Time) -> Result<DateTime, Error> {
        match (self.timezone_offset(), time.timezone_offset()) {
            (Some(of_date), Some(of_time)) if of_date != of_time => Err(Error::because(ErrorKind::ValueSpace, Datatype::DateTime, Requirement::OneOffset)),
            (of_date, of_time) => Ok(DateTime::from_parts(self, time, of_date.or(of_time))),
        }
    }

    /// The day of these properties, which can have a time of day too.
    pub(super) fn of(properties: Properties, timezone_offset: Option<TimezoneOffset>) -> Date {
        Date {
            moment: Moment::new(Properties { time: None, ..properties }, timezone_offset),
        }
    }

    /// The day with these fields, which the caller knows to be one of the calendar.
    #[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
    pub(crate) fn from_parts(year: i32, month: u8, day: u8) -> Date {
        let properties = Properties {
            year: Some(year.into()),
            month: Some(month),
            day: Some(day),
            time: None,
        };
        Date::of(properties, None)
    }
}

date_time_value! {
    Date: date, year month day;
}

optional_offset!(Date: "2025-06-01");

with_properties!(Date);

total_cmp! {
    temporal::Date: "2025-06-02", "2025-06-01";
}
