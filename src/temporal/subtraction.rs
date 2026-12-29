//! A duration taken from a date or a time, and the time between two of them.

use crate::{
    Datatype,
    Error,
    error::cause::Requirement,
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GYear, GYearMonth, Time},
};

/// Writes the way back by a duration for each type with a year, with an example of its own.
macro_rules! checked_sub {
    ($($(#[$example:meta])* $type:ident;)*) => {
        $(
            impl $type {
                #[doc = concat!("Subtracts a duration, which is [`checked_add`](", stringify!($type), "::checked_add) with the duration negated.")]
                ///
                /// The months come first here too. If the month that this reaches doesn't have the day, the result is
                /// its last day, so adding the same duration again doesn't always lead back to the start.
                ///
                $(#[$example])*
                ///
                /// # Errors
                ///
                #[doc = concat!("As [`checked_add`](", stringify!($type), "::checked_add).")]
                pub fn checked_sub(self, duration: impl Into<Duration>) -> Result<$type, Error> {
                    let duration: Duration = duration.into();
                    self.checked_add(duration.negated())
                }
            }
        )*
    };
}

checked_sub! {
    /// ```
    /// use xsd_rs::temporal::{DateTime, Duration};
    ///
    /// let end: DateTime = xsd_rs::parse("2001-04-17T19:23:17.3Z")?;
    /// let duration: Duration = xsd_rs::parse("P1Y3M5DT7H10M3.3S")?;
    /// assert_eq!(end.checked_sub(duration)?.to_string(), "2000-01-12T12:13:14Z");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    DateTime;
    /// ```
    /// use std::time::Duration;
    /// use xsd_rs::temporal::DateTimeStamp;
    ///
    /// let now: DateTimeStamp = xsd_rs::parse("2024-03-01T00:30:00Z")?;
    /// let oldest = now.checked_sub(Duration::from_secs(3600))?;
    /// assert_eq!(oldest.to_string(), "2024-02-29T23:30:00Z");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    DateTimeStamp;
    /// ```
    /// use xsd_rs::temporal::{Date, YearMonthDuration};
    ///
    /// let month = YearMonthDuration::from_months(1)?;
    /// let earlier = Date::new(2000, 3, 31)?.checked_sub(month)?;
    /// assert_eq!(earlier.to_string(), "2000-02-29");
    /// assert_eq!(earlier.checked_add(month)?.to_string(), "2000-03-29");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    Date;
    /// ```
    /// use xsd_rs::temporal::{GYearMonth, YearMonthDuration};
    ///
    /// let month: GYearMonth = xsd_rs::parse("2000-01")?;
    /// assert_eq!(month.checked_sub(YearMonthDuration::from_months(3)?)?.to_string(), "1999-10");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    GYearMonth;
    /// ```
    /// use xsd_rs::temporal::{GYear, YearMonthDuration};
    ///
    /// assert_eq!(GYear::new(2000)?.checked_sub(YearMonthDuration::from_years(2)?)?, GYear::new(1998)?);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    GYear;
}

impl Time {
    /// Subtracts a duration, which is [`wrapping_add`](Time::wrapping_add) with the duration negated.
    ///
    /// Before midnight it goes on from the end of the day.
    ///
    /// ```
    /// use xsd_rs::temporal::{DayTimeDuration, Time};
    ///
    /// let end: Time = xsd_rs::parse("06:00:00")?;
    /// let shift: DayTimeDuration = xsd_rs::parse("PT8H")?;
    /// assert_eq!(end.wrapping_sub(shift)?.to_string(), "22:00:00");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`wrapping_add`](Time::wrapping_add).
    pub fn wrapping_sub(self, duration: impl Into<DayTimeDuration>) -> Result<Time, Error> {
        let duration: DayTimeDuration = duration.into();
        self.wrapping_add(duration.negated())
    }
}

/// Writes the time between two values of each type whose offset is optional, with what it counts and an example.
macro_rules! since {
    ($($(#[$documentation:meta])* $type:ident;)*) => {
        $(
            impl $type {
                $(#[$documentation])*
                ///
                /// # Errors
                ///
                /// Returns [`NoCounterpart`]($crate::error::ErrorKind::NoCounterpart) when only one of the two values
                /// has an offset. The other one can then lie anywhere within 14 hours, so the time between them isn't
                /// known.
                pub fn since(self, earlier: $type) -> Result<DayTimeDuration, Error> {
                    if self.timezone_offset().is_some() == earlier.timezone_offset().is_some() {
                        Ok(self.place().since(&earlier.place()))
                    } else {
                        Err(Error::no_counterpart(Datatype::$type, Requirement::OffsetOfBoth))
                    }
                }
            }
        )*
    };
}

since! {
    /// The time from `earlier` to this value, negative if `earlier` is the later one (XQuery 1.0 and XPath 2.0
    /// Functions and Operators section 10.8.1).
    ///
    /// Two values with an offset are two instants, whatever their offsets are. Two values without one are taken from
    /// the same clock. There are no leap seconds, so each day has 24 hours.
    ///
    /// ```
    /// use xsd_rs::temporal::{DateTime, TimezoneOffset};
    ///
    /// let start: DateTime = xsd_rs::parse("1999-11-28T09:00:00Z")?;
    /// let end: DateTime = xsd_rs::parse("2000-10-30T06:12:00-05:00")?;
    /// assert_eq!(end.since(start)?.to_string(), "P337DT2H12M");
    /// assert!(end.since(start.without_timezone_offset()).is_err());
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias("duration_since", "difference"))]
    DateTime;
    /// The time from the start of the day `earlier` to the start of this day, negative if `earlier` is the later one
    /// (XQuery 1.0 and XPath 2.0 Functions and Operators section 10.8.2).
    ///
    /// Each day starts at its own offset, so between two different offsets the time may not be a whole number of days.
    ///
    /// ```
    /// use xsd_rs::temporal::Date;
    ///
    /// let days = Date::new(2000, 10, 30)?.since(Date::new(1999, 11, 28)?)?;
    /// assert_eq!(days.to_string(), "P337D");
    ///
    /// let (first, last): (Date, Date) = (xsd_rs::parse("2000-10-10+02:00")?, xsd_rs::parse("2000-10-15-05:00")?);
    /// assert_eq!(last.since(first)?.to_string(), "P5DT7H");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias("duration_since", "difference"))]
    Date;
    /// The time from `earlier` to this value on one day, negative if `earlier` is the later one (XQuery 1.0 and XPath
    /// 2.0 Functions and Operators section 10.8.3).
    ///
    /// Nothing starts again at midnight, so a shift from 22:00 to 06:00 gives a negative time.
    /// [`wrapping_sub`](Time::wrapping_sub) goes over midnight.
    ///
    /// ```
    /// use xsd_rs::temporal::Time;
    ///
    /// let (start, end) = (Time::new(22, 0, 0)?, Time::new(6, 0, 0)?);
    /// assert_eq!(end.since(start)?.to_string(), "-PT16H");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias("duration_since", "difference"))]
    Time;
}

impl DateTimeStamp {
    /// The time from `earlier` to this value, negative if `earlier` is the later one, as [`DateTime::since`] gives it.
    ///
    /// Both values have an offset, so the time between them is always known, and it always fits a duration.
    ///
    /// ```
    /// use xsd_rs::temporal::DateTimeStamp;
    ///
    /// let issued: DateTimeStamp = xsd_rs::parse("2024-02-28T23:30:00Z")?;
    /// let used: DateTimeStamp = xsd_rs::parse("2024-02-29T02:00:00.5+01:00")?;
    /// assert_eq!(used.since(issued).to_string(), "PT1H30M0.5S");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias("duration_since", "difference"))]
    #[must_use]
    pub fn since(self, earlier: DateTimeStamp) -> DayTimeDuration {
        DateTime::from(self).place().since(&DateTime::from(earlier).place())
    }
}
