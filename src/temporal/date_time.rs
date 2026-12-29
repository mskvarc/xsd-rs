//! `xs:dateTime` and `xs:dateTimeStamp`.

use crate::{
    Datatype,
    Error,
    error::{ErrorKind, cause::Requirement},
    scan::fault::Expected,
    temporal::{
        Date,
        DayTimeDuration,
        Time,
        TimezoneOffset,
        model::{Properties, TimeOfDay},
        timeline::Moment,
        value::{date_time_value, optional_offset, with_properties},
    },
    xsd_type::total_cmp,
};
use core::cmp::Ordering;

/// A value of `xs:dateTime`, a date and a time of day with an optional offset (XSD 1.1 Part 2 section 3.3.7).
///
/// `T24:00:00` is a valid way to write midnight, and it reads as `T00:00:00` of the next day. There are no leap
/// seconds.
///
/// ```
/// use xsd_rs::temporal::{DateTime, TimezoneOffset};
///
/// let noon: DateTime = xsd_rs::parse("2002-10-10T12:00:00-05:00")?;
/// assert_eq!((noon.day(), noon.hour()), (10, 12));
/// assert_eq!(noon.timezone_offset(), TimezoneOffset::from_minutes(-300));
///
/// let evening = DateTime::new(2002, 10, 10, 17, 0, 0)?;
/// assert_eq!(noon, evening.replace_timezone_offset(TimezoneOffset::UTC));
/// assert_eq!(noon.partial_cmp(&evening), None);
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct DateTime {
    /// The value.
    moment: Moment,
}

/// A value of `xs:dateTimeStamp`, a date and a time of day with an offset (XSD 1.1 Part 2 section 3.4.28).
///
/// Any two values can be compared, so the type has `Ord`. To compare one with a [`DateTime`], convert it with
/// `DateTime::from`.
///
/// ```
/// use xsd_rs::temporal::{DateTimeStamp, TimezoneOffset};
///
/// let mut log: Vec<DateTimeStamp> = vec![
///     xsd_rs::parse("2002-10-10T12:00:00-05:00")?,
///     xsd_rs::parse("2002-10-10T12:00:00Z")?,
/// ];
/// log.sort();
/// assert_eq!(
///     log[0],
///     DateTimeStamp::new(2002, 10, 10, 12, 0, 0, TimezoneOffset::UTC)?
/// );
/// assert!(xsd_rs::parse::<DateTimeStamp>("2002-10-10T12:00:00").is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[doc(alias("Timestamp", "Instant"))]
#[derive(Clone, Copy)]
pub struct DateTimeStamp {
    /// The value.
    moment: Moment<TimezoneOffset>,
}

/// The date and the whole second that a constructor is given.
fn properties(year: i64, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Properties {
    Properties {
        year: Some(year),
        month: Some(month),
        day: Some(day),
        time: Some(TimeOfDay::whole_second(hour, minute, second)),
    }
}

impl DateTime {
    /// The date and time of day at a whole second, without an offset.
    ///
    /// ```
    /// use xsd_rs::temporal::{DateTime, TimezoneOffset};
    ///
    /// let start = DateTime::new(2025, 6, 1, 9, 30, 0)?
    ///     .with_nanosecond(250_000_000)?
    ///     .replace_timezone_offset(TimezoneOffset::UTC);
    /// assert_eq!(start.to_string(), "2025-06-01T09:30:00.25Z");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](ErrorKind::ValueSpace) if the calendar has no such day, for an hour above 23, and for a
    /// minute or a second above 59. Returns [`Unsupported`](ErrorKind::Unsupported) for any other date and time in a
    /// year that doesn't fit an `i32`.
    pub fn new(year: i64, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Result<DateTime, Error> {
        let properties = properties(year, month, day, hour, minute, second);
        properties.checked_value(Datatype::DateTime, None).map(|moment| DateTime { moment })
    }

    /// The date, with the offset of the value.
    ///
    /// The offset stays, as in a cast from `xs:dateTime` to `xs:date` (XQuery 1.0 and XPath 2.0 Functions and Operators
    /// section 17.1.5). The day is the one on the clock at that offset, and in UTC it can be another one. To drop the
    /// offset, call [`without_timezone_offset`](Date::without_timezone_offset).
    ///
    /// Two dates with the same day of the calendar and different offsets are two values. To count by day, bring every
    /// value to one offset first, as below. The dates of `chrono` and `jiff` have no offset, so they refuse a date with
    /// one. [`Date::at`] joins the date and a time again.
    ///
    /// ```
    /// use xsd_rs::temporal::{DateTime, TimezoneOffset};
    ///
    /// let late: DateTime = xsd_rs::parse("2002-10-10T22:00:00-05:00")?;
    /// assert_eq!(late.date().to_string(), "2002-10-10-05:00");
    /// let utc = late.at_timezone_offset(TimezoneOffset::UTC)?;
    /// assert_eq!(utc.date().to_string(), "2002-10-11Z");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn date(self) -> Date {
        Date::of(self.properties(), self.timezone_offset())
    }

    /// The time of day, with the offset of the value.
    ///
    /// The offset stays, as in a cast from `xs:dateTime` to `xs:time` (XQuery 1.0 and XPath 2.0 Functions and Operators
    /// section 17.1.5). To drop it, call [`without_timezone_offset`](Time::without_timezone_offset).
    ///
    /// ```
    /// use xsd_rs::temporal::DateTime;
    ///
    /// let late: DateTime = xsd_rs::parse("2002-10-10T22:00:00.5-05:00")?;
    /// let time = late.time();
    /// assert_eq!(time.to_string(), "22:00:00.5-05:00");
    /// assert_eq!(time.without_timezone_offset().to_string(), "22:00:00.5");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn time(self) -> Time {
        Time::of(self.moment.time(), self.timezone_offset())
    }

    /// The value with the fields of a day and of a time of day, and with this offset in place of theirs.
    pub(crate) fn from_parts(date: Date, time: Time, timezone_offset: Option<TimezoneOffset>) -> DateTime {
        let properties = Properties {
            time: time.properties().time,
            ..date.properties()
        };
        DateTime {
            moment: Moment::new(properties, timezone_offset),
        }
    }

    /// The value with its own offset, or with `implicit_timezone` if it has none.
    ///
    /// Values without an offset can't always be compared with those that have one. If you know where they come from,
    /// say so here, and you get values that are always in order. If nobody knows it,
    /// [`total_cmp`](crate::XsdType::total_cmp) sorts them all the same.
    ///
    /// ```
    /// use xsd_rs::temporal::{DateTime, DateTimeStamp, TimezoneOffset};
    ///
    /// let literals = [
    ///     "2002-10-10T12:00:00",
    ///     "2002-10-10T11:00:00Z",
    ///     "2002-10-10T12:00:00-05:00",
    /// ];
    /// let mut stamps = Vec::new();
    /// for literal in literals {
    ///     let read: DateTime = xsd_rs::parse(literal)?;
    ///     stamps.push(read.assume_timezone_offset(TimezoneOffset::UTC));
    /// }
    /// stamps.sort();
    /// assert_eq!(stamps[0].to_string(), "2002-10-10T11:00:00Z");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn assume_timezone_offset(self, implicit_timezone: TimezoneOffset) -> DateTimeStamp {
        let offset = self.moment.timezone_offset().unwrap_or(implicit_timezone);
        DateTimeStamp {
            moment: self.moment.replace_timezone_offset(offset),
        }
    }

    /// The same instant at another offset from UTC. The clock moves, and the value stays equal.
    ///
    /// ```
    /// use xsd_rs::temporal::{DateTime, TimezoneOffset};
    ///
    /// let noon: DateTime = xsd_rs::parse("2002-10-10T12:00:00-05:00")?;
    /// let utc = noon.at_timezone_offset(TimezoneOffset::UTC)?;
    /// assert_eq!(utc.to_string(), "2002-10-10T17:00:00Z");
    /// assert_eq!(utc, noon);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`NoCounterpart`](ErrorKind::NoCounterpart) for a value without an offset, which isn't an instant, and
    /// [`Unsupported`](ErrorKind::Unsupported) for a year that doesn't fit an `i32`.
    #[doc(alias("to_utc", "with_timezone"))]
    pub fn at_timezone_offset(self, offset: TimezoneOffset) -> Result<DateTime, Error> {
        if self.timezone_offset().is_none() {
            return Err(Error::no_counterpart(Datatype::DateTime, Requirement::Instant));
        }
        let moved = DateTimeStamp::try_from(self)?.at_timezone_offset(offset);
        moved.map(DateTime::from).map_err(|error| error.of_part_of(Datatype::DateTime))
    }
}

impl DateTimeStamp {
    /// The date and time of day at a whole second, with an offset.
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](ErrorKind::ValueSpace) if the calendar has no such day, for an hour above 23, and for a
    /// minute or a second above 59. Returns [`Unsupported`](ErrorKind::Unsupported) for any other date and time in a
    /// year that doesn't fit an `i32`.
    pub fn new(year: i64, month: u8, day: u8, hour: u8, minute: u8, second: u8, offset: TimezoneOffset) -> Result<DateTimeStamp, Error> {
        let properties = properties(year, month, day, hour, minute, second);
        properties.checked_value(Datatype::DateTimeStamp, offset).map(|moment| DateTimeStamp { moment })
    }

    /// The date, with the offset of the value, as [`DateTime::date`] gives it.
    ///
    /// ```
    /// use xsd_rs::temporal::DateTimeStamp;
    ///
    /// let logged: DateTimeStamp = xsd_rs::parse("2025-06-01T09:30:00+02:00")?;
    /// assert_eq!(logged.date().to_string(), "2025-06-01+02:00");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn date(self) -> Date {
        DateTime::from(self).date()
    }

    /// The time of day, with the offset of the value, as [`DateTime::time`] gives it.
    ///
    /// ```
    /// use xsd_rs::temporal::DateTimeStamp;
    ///
    /// let logged: DateTimeStamp = xsd_rs::parse("2025-06-01T09:30:00+02:00")?;
    /// assert_eq!(logged.time().to_string(), "09:30:00+02:00");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn time(self) -> Time {
        DateTime::from(self).time()
    }

    /// The offset from UTC.
    #[must_use]
    pub fn timezone_offset(self) -> TimezoneOffset {
        self.moment.timezone_offset()
    }

    /// The value with another offset from UTC. The clock stays, and the instant changes.
    ///
    /// Every field but the offset stays the same.
    ///
    /// ```
    /// use xsd_rs::temporal::{DateTimeStamp, TimezoneOffset};
    ///
    /// // A clock wrote the local time of Berlin and called it UTC.
    /// let logged: DateTimeStamp = xsd_rs::parse("2025-01-15T09:30:00Z")?;
    /// if let Some(berlin) = TimezoneOffset::from_minutes(60) {
    ///     let corrected = logged.replace_timezone_offset(berlin);
    ///     assert_eq!(corrected.to_string(), "2025-01-15T09:30:00+01:00");
    ///     assert!(corrected < logged);
    /// }
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// [`at_timezone_offset`](DateTimeStamp::at_timezone_offset) keeps the instant and moves the clock.
    #[must_use]
    pub fn replace_timezone_offset(self, offset: TimezoneOffset) -> DateTimeStamp {
        DateTimeStamp {
            moment: self.moment.replace_timezone_offset(offset),
        }
    }

    /// The same instant at another offset from UTC. The clock moves, and the value stays equal.
    ///
    /// ```
    /// use xsd_rs::temporal::{DateTimeStamp, TimezoneOffset};
    ///
    /// let berlin: DateTimeStamp = xsd_rs::parse("2025-06-01T09:30:00+02:00")?;
    /// let utc = berlin.at_timezone_offset(TimezoneOffset::UTC)?;
    /// assert_eq!(utc.to_string(), "2025-06-01T07:30:00Z");
    /// assert_eq!(utc, berlin);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Unsupported`](ErrorKind::Unsupported) for a year that doesn't fit an `i32`.
    #[doc(alias("to_utc", "with_timezone"))]
    pub fn at_timezone_offset(self, offset: TimezoneOffset) -> Result<DateTimeStamp, Error> {
        let minutes = i32::from(offset.minutes()) - i32::from(self.timezone_offset().minutes());
        let moved = self.checked_add(DayTimeDuration::from_minutes(minutes)?)?;
        Ok(moved.replace_timezone_offset(offset))
    }
}

date_time_value! {
    DateTime: date_time, year month day time;
    DateTimeStamp: date_time_stamp, year month day time;
}

optional_offset!(DateTime: "2025-06-01T09:30:00");

with_properties!(DateTime, DateTimeStamp);

total_cmp! {
    temporal::DateTime: "2025-06-01T12:00:00Z", "2025-06-01T09:30:00";
    temporal::DateTimeStamp: "2025-06-01T12:00:00Z", "2025-06-01T12:00:00+02:00";
}

/// The order of the instants.
impl Ord for DateTimeStamp {
    fn cmp(&self, other: &DateTimeStamp) -> Ordering {
        self.moment.order_of_instants(other.moment)
    }
}

impl PartialOrd for DateTimeStamp {
    fn partial_cmp(&self, other: &DateTimeStamp) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The same value. Every `xs:dateTimeStamp` is an `xs:dateTime`.
impl From<DateTimeStamp> for DateTime {
    fn from(stamp: DateTimeStamp) -> DateTime {
        DateTime {
            moment: stamp.moment.replace_timezone_offset(Some(stamp.timezone_offset())),
        }
    }
}

/// The same value. A value without an offset is refused.
impl TryFrom<DateTime> for DateTimeStamp {
    type Error = Error;

    fn try_from(value: DateTime) -> Result<DateTimeStamp, Error> {
        match value.timezone_offset() {
            Some(offset) => Ok(DateTimeStamp {
                moment: value.moment.replace_timezone_offset(offset),
            }),
            None => Err(Error::because(ErrorKind::ValueSpace, Datatype::DateTimeStamp, Expected::MissingOffset)),
        }
    }
}
