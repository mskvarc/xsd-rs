//! A duration added to a date or time.

use crate::{
    Datatype,
    Error,
    error::Limit,
    temporal::{
        Date,
        DateTime,
        DateTimeStamp,
        DayTimeDuration,
        Duration,
        GYear,
        GYearMonth,
        Time,
        calendar::{CYCLE_DAYS, CYCLE_MONTHS, CalendarDate, days_in_month},
        duration::Magnitude,
        model::{DAY, Properties, TimeOfDay},
    },
};

/// The years after which the calendar repeats.
const CYCLE: i64 = 400;

/// The seconds of a cycle.
const CYCLE_SECONDS: u128 = CYCLE_DAYS * 86_400;

/// The nanoseconds of a second.
const SECOND: u32 = 1_000_000_000;

/// The sum of a date and time and a duration, `dateTimePlusDuration` (XSD 1.1 Part 2 section E.3.3).
///
/// The calendar repeats after 400 years, so whole cycles are counted apart. What is left is less than a cycle, and the count
/// of days takes the place of the loop of section E.3.1. No number overflows, whatever the size of the duration.
struct Sum {
    /// The whole cycles that the year of `date` leaves out.
    cycles: i128,
    /// The date, in a year of one of the first cycles.
    date: CalendarDate,
    /// The whole seconds from the start of the day.
    seconds: u64,
    /// The fraction of the second. `None` when nanoseconds cannot give it.
    nanosecond: Option<u32>,
}

impl Sum {
    /// Adds a duration to a value with these properties.
    ///
    /// An absent property has its smallest value, as the section says.
    fn new(start: Properties, duration: Duration) -> Sum {
        let duration = duration.magnitude();
        let signed = |number: i64| if duration.is_negative { -number } else { number };
        let start_year = start.year.unwrap_or(1);
        // The year in the second cycle, so that no month before it is negative.
        let (start_cycle, year) = (start_year.div_euclid(CYCLE) - 1, start_year.rem_euclid(CYCLE) + CYCLE);

        let months = 12 * year + i64::from(start.month.unwrap_or(1)) - 1;
        let months = (months + signed((duration.months % CYCLE_MONTHS).cast_signed())).cast_unsigned();
        let (year, month) = ((months / 12).cast_signed(), (months % 12) as u8 + 1);
        let day = start.day.unwrap_or(1).min(days_in_month(year, month));

        let time = start.time.unwrap_or_default();
        let (carry, nanosecond) = add_fraction(time.nanosecond, &duration);
        let seconds = DAY.cast_signed() * CalendarDate { year, month, day }.day_number() + time.seconds() + carry;
        let seconds = (seconds + signed((duration.seconds % CYCLE_SECONDS) as i64)).cast_unsigned();

        let cycles = i128::from(duration.months / CYCLE_MONTHS) + (duration.seconds / CYCLE_SECONDS).cast_signed();
        Sum {
            cycles: i128::from(start_cycle) + if duration.is_negative { -cycles } else { cycles },
            date: CalendarDate::from_day_number(seconds / DAY),
            seconds: seconds % DAY,
            nanosecond,
        }
    }

    /// The year.
    fn year(&self) -> Result<i64, Limit> {
        let year = i128::from(CYCLE) * self.cycles + i128::from(self.date.year);
        i32::try_from(year).map(i64::from).map_err(|_| Limit::Year)
    }

    /// The time of day.
    fn time(&self) -> Result<TimeOfDay, Limit> {
        let nanosecond = self.nanosecond.ok_or(Limit::SecondFraction)?;
        Ok(TimeOfDay::after(self.seconds, nanosecond))
    }
}

/// The fraction of the second after that of `duration` is added to `start` or taken from it, with the whole second that this
/// carries.
///
/// The fraction is `None` when the duration has a part of a nanosecond. The carry counts that part all the same, because a
/// date is the day before as soon as anything is taken from its first moment.
fn add_fraction(start: u32, duration: &Magnitude) -> (i64, Option<u32>) {
    let fraction = duration.nanosecond;
    let (carry, nanosecond) = if duration.is_negative {
        if (fraction, duration.is_finer) > (start, false) {
            (-1, SECOND + start - fraction)
        } else {
            (0, start - fraction)
        }
    } else if start + fraction >= SECOND {
        (1, start + fraction - SECOND)
    } else {
        (0, start + fraction)
    };
    (carry, (!duration.is_finer).then_some(nanosecond))
}

/// The sum with the properties that `start` has. The error is the limit that keeps the crate from holding it.
fn checked_sum(start: Properties, duration: Duration) -> Result<Properties, Limit> {
    let sum = Sum::new(start, duration);
    Ok(Properties {
        year: start.year.map(|_| sum.year()).transpose()?,
        month: start.month.and(Some(sum.date.month)),
        day: start.day.and(Some(sum.date.day)),
        time: start.time.map(|_| sum.time()).transpose()?,
    })
}

/// Writes `checked_add` for each type with a year, with an example of its own.
macro_rules! checked_add {
    ($($(#[$example:meta])* $type:ident;)*) => {
        $(
            impl $type {
                /// Adds a duration, which can be negative (XSD 1.1 Part 2 section E.3.3).
                ///
                /// The months are added first and the seconds after them. If the month that this reaches doesn't have
                /// the day, the result is its last day. The offset stays the same.
                ///
                $(#[$example])*
                ///
                /// # Errors
                ///
                /// Returns [`Unsupported`](crate::error::ErrorKind::Unsupported) when the sum is in a year that doesn't
                /// fit an `i32`, and when its second needs more than nine fraction digits.
                pub fn checked_add(self, duration: impl Into<Duration>) -> Result<$type, Error> {
                    match checked_sum(self.properties(), duration.into()) {
                        Ok(sum) => Ok(self.with_properties(sum)),
                        Err(limit) => Err(Error::unsupported(Datatype::$type, limit)),
                    }
                }
            }
        )*
    };
}

checked_add! {
    /// ```
    /// use xsd_rs::temporal::{DateTime, Duration};
    ///
    /// let start: DateTime = xsd_rs::parse("2000-01-12T12:13:14Z")?;
    /// let duration: Duration = xsd_rs::parse("P1Y3M5DT7H10M3.3S")?;
    /// assert_eq!(start.checked_add(duration)?.to_string(), "2001-04-17T19:23:17.3Z");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    DateTime;
    /// ```
    /// use std::time::Duration;
    /// use xsd_rs::temporal::DateTimeStamp;
    ///
    /// let issued: DateTimeStamp = xsd_rs::parse("2024-02-28T23:30:00Z")?;
    /// let expires = issued.checked_add(Duration::from_secs(3600))?;
    /// assert_eq!(expires.to_string(), "2024-02-29T00:30:00Z");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    DateTimeStamp;
    /// The day counts from its first moment, so adding 23 hours gives the same day.
    ///
    /// ```
    /// use xsd_rs::temporal::{Date, YearMonthDuration};
    ///
    /// let date: Date = xsd_rs::parse("2000-03-31")?;
    /// assert_eq!(date.checked_add(YearMonthDuration::from_months(1)?)?.to_string(), "2000-04-30");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    Date;
    /// The missing day counts as the first of the month, so adding 27 days gives the same month.
    ///
    /// ```
    /// use xsd_rs::temporal::{GYearMonth, YearMonthDuration};
    ///
    /// let month: GYearMonth = xsd_rs::parse("2000-01")?;
    /// assert_eq!(month.checked_add(YearMonthDuration::from_months(-3)?)?.to_string(), "1999-10");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    GYearMonth;
    /// The missing month and day count as 1 January, so adding 364 days gives the same year.
    ///
    /// ```
    /// use xsd_rs::temporal::{GYear, YearMonthDuration};
    ///
    /// assert_eq!(GYear::new(2000)?.checked_add(YearMonthDuration::from_years(2)?)?, GYear::new(2002)?);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    GYear;
}

impl Time {
    /// Adds a duration, which can be negative, and starts again after midnight (XSD 1.1 Part 2 section E.3.3).
    ///
    /// A time has no date that months could move, so the duration is one without months. The offset stays the same. If you
    /// have a [`Duration`], `DayTimeDuration::try_from` converts it and refuses one with months.
    ///
    /// ```
    /// use xsd_rs::temporal::{DayTimeDuration, Time};
    ///
    /// let start: Time = xsd_rs::parse("22:00:00")?;
    /// let shift: DayTimeDuration = xsd_rs::parse("PT8H")?;
    /// assert_eq!(start.wrapping_add(shift)?.to_string(), "06:00:00");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Unsupported`](crate::error::ErrorKind::Unsupported) when the second of the sum needs more than nine
    /// fraction digits, which a duration can have. A duration of whole nanoseconds never fails.
    pub fn wrapping_add(self, duration: impl Into<DayTimeDuration>) -> Result<Time, Error> {
        let duration: DayTimeDuration = duration.into();
        match checked_sum(self.properties(), duration.into()) {
            Ok(sum) => Ok(self.with_properties(sum)),
            Err(limit) => Err(Error::unsupported(Datatype::Time, limit)),
        }
    }
}
