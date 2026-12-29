//! The parts of a duration, and the durations of so many of one unit.

use crate::{
    Datatype,
    Error,
    error::Limit,
    numeric::Decimal,
    temporal::duration::{DayTimeDuration, Duration, YearMonthDuration, sign},
};
use tempora::xsd;

/// The months of a year.
const YEAR: i128 = 12;
/// The seconds of a minute.
const MINUTE: u128 = 60;
/// The seconds of an hour.
const HOUR: u128 = 60 * MINUTE;
/// The seconds of a day.
const DAY: u128 = 24 * HOUR;

impl Duration {
    /// The whole years (XQuery 1.0 and XPath 2.0 Functions and Operators section 10.5.1).
    ///
    /// In a negative duration, every part is zero or negative.
    ///
    /// ```
    /// use xsd_rs::temporal::Duration;
    ///
    /// let term: Duration = xsd_rs::parse("-P20Y18M")?;
    /// assert_eq!((term.years(), term.months()), (-21, -6));
    /// assert_eq!(term.total_months(), -258);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn years(self) -> i128 {
        self.total_months() / YEAR
    }

    /// The months beyond the whole years, at most 11 either way (XQuery 1.0 and XPath 2.0 Functions and Operators
    /// section 10.5.2). [`total_months`](Duration::total_months) counts them all.
    #[must_use]
    pub fn months(self) -> i128 {
        self.total_months() % YEAR
    }

    /// The whole days, each of 24 hours (XQuery 1.0 and XPath 2.0 Functions and Operators section 10.5.3).
    ///
    /// The months don't count, because a month has no fixed number of days.
    ///
    /// ```
    /// use xsd_rs::temporal::Duration;
    ///
    /// let term: Duration = xsd_rs::parse("P1MT55H61M2.5S")?;
    /// assert_eq!((term.days(), term.hours(), term.minutes()), (2, 8, 1));
    /// assert_eq!(term.seconds().to_string(), "2.5");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn days(self) -> i128 {
        self.whole(DAY)
    }

    /// The hours beyond the whole days, at most 23 either way (XQuery 1.0 and XPath 2.0 Functions and Operators section
    /// 10.5.4).
    #[must_use]
    pub fn hours(self) -> i128 {
        self.whole(HOUR) % 24
    }

    /// The minutes beyond the whole hours, at most 59 either way (XQuery 1.0 and XPath 2.0 Functions and Operators
    /// section 10.5.5).
    #[must_use]
    pub fn minutes(self) -> i128 {
        self.whole(MINUTE) % 60
    }

    /// The seconds beyond the whole minutes, with their fraction and less than 60 either way (XQuery 1.0 and XPath 2.0
    /// Functions and Operators section 10.5.6). [`total_seconds`](Duration::total_seconds) counts them all.
    #[must_use]
    pub fn seconds(self) -> Decimal {
        let seconds = self.0.seconds();
        let (whole, fraction) = (seconds.integer_part() % MINUTE, seconds.fractional_part());
        // This number is not above the digits of all the seconds, so it fits. It ends in the same digit, or it has no fraction.
        let unscaled = whole * 10_u128.pow(fraction.scale().into()) + fraction.mantissa();
        Decimal::from_parts(self.is_negative(), unscaled, fraction.scale())
    }

    /// The number of whole units of so many seconds, which are a minute or more.
    fn whole(self, unit: u128) -> i128 {
        // A 60th of any `u128` fits an `i128`.
        let count = (self.0.seconds().integer_part() / unit).cast_signed();
        if self.is_negative() { -count } else { count }
    }
}

impl YearMonthDuration {
    /// A duration of this many years, each of 12 months.
    ///
    /// ```
    /// use xsd_rs::temporal::{Date, YearMonthDuration};
    ///
    /// let signed = Date::new(2024, 2, 29)?;
    /// let expires = signed.checked_add(YearMonthDuration::from_years(10)?)?;
    /// assert_eq!(expires.to_string(), "2034-02-28");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Unsupported`](crate::error::ErrorKind::Unsupported) beyond `u64::MAX` months either way.
    pub fn from_years(years: impl Into<i128>) -> Result<YearMonthDuration, Error> {
        let months = years.into().checked_mul(YEAR);
        YearMonthDuration::from_months(months.ok_or_else(|| Error::unsupported(Datatype::YearMonthDuration, Limit::DurationMonths))?)
    }

    /// The whole years, as [`Duration::years`] gives them.
    #[must_use]
    pub fn years(self) -> i128 {
        Duration::from(self).years()
    }

    /// The months beyond the whole years, as [`Duration::months`] gives them.
    #[must_use]
    pub fn months(self) -> i128 {
        Duration::from(self).months()
    }
}

impl DayTimeDuration {
    /// A duration of this many days, each of 24 hours.
    ///
    /// ```
    /// use xsd_rs::temporal::{Date, DayTimeDuration};
    ///
    /// let due = Date::new(2024, 2, 20)?.checked_add(DayTimeDuration::from_days(14)?)?;
    /// assert_eq!(due.to_string(), "2024-03-05");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Unsupported`](crate::error::ErrorKind::Unsupported) beyond a [`Limit`](crate::error::Limit).
    pub fn from_days(days: impl Into<i128>) -> Result<DayTimeDuration, Error> {
        DayTimeDuration::from_units(days.into(), DAY)
    }

    /// A duration of this many hours.
    ///
    /// ```
    /// use xsd_rs::temporal::DayTimeDuration;
    ///
    /// assert_eq!(DayTimeDuration::from_hours(36)?.to_string(), "P1DT12H");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`from_days`](DayTimeDuration::from_days).
    pub fn from_hours(hours: impl Into<i128>) -> Result<DayTimeDuration, Error> {
        DayTimeDuration::from_units(hours.into(), HOUR)
    }

    /// A duration of this many minutes.
    ///
    /// ```
    /// use xsd_rs::temporal::DayTimeDuration;
    ///
    /// assert_eq!(DayTimeDuration::from_minutes(-90)?.to_string(), "-PT1H30M");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`from_days`](DayTimeDuration::from_days).
    pub fn from_minutes(minutes: impl Into<i128>) -> Result<DayTimeDuration, Error> {
        DayTimeDuration::from_units(minutes.into(), MINUTE)
    }

    /// The duration of so many units of so many seconds.
    fn from_units(count: i128, unit: u128) -> Result<DayTimeDuration, Error> {
        let seconds = count.unsigned_abs().checked_mul(unit);
        let seconds = seconds.ok_or_else(|| Error::unsupported(Datatype::DayTimeDuration, Limit::DurationSeconds))?;
        Ok(DayTimeDuration(xsd::DayTimeDuration::new(sign(count < 0), seconds.into())))
    }

    /// The whole days, as [`Duration::days`] gives them.
    #[must_use]
    pub fn days(self) -> i128 {
        Duration::from(self).days()
    }

    /// The hours beyond the whole days, as [`Duration::hours`] gives them.
    #[must_use]
    pub fn hours(self) -> i128 {
        Duration::from(self).hours()
    }

    /// The minutes beyond the whole hours, as [`Duration::minutes`] gives them.
    #[must_use]
    pub fn minutes(self) -> i128 {
        Duration::from(self).minutes()
    }

    /// The seconds beyond the whole minutes, as [`Duration::seconds`] gives them.
    #[must_use]
    pub fn seconds(self) -> Decimal {
        Duration::from(self).seconds()
    }
}
