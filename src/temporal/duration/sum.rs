//! The sums and the differences of durations.

use crate::{
    Datatype,
    Error,
    error::{ErrorKind, Limit, cause::Requirement},
    temporal::duration::{DayTimeDuration, Duration, YearMonthDuration, magnitude_of_months, sign},
};
use core::cmp::Ordering;
use tempora::xsd;

/// The most fraction digits that the seconds of a duration have.
const MOST_FRACTION_DIGITS: u8 = 38;

/// The units of a fraction in a second, each of 10^−38 seconds.
const SECOND: u128 = 10_u128.pow(38);

/// The absolute value of the seconds of a duration, in two numbers.
///
/// With one number for both, a sum could overflow on the way although it ends in few digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Seconds {
    /// The whole seconds.
    whole: u128,
    /// The fraction in units of 10^−38 seconds, less than a [`SECOND`] of them.
    fraction: u128,
}

impl Seconds {
    /// No seconds.
    const ZERO: Seconds = Seconds { whole: 0, fraction: 0 };

    /// The seconds of a duration, without its sign.
    fn of(duration: Duration) -> Seconds {
        let seconds = duration.0.seconds();
        let fraction = seconds.fractional_part();
        Seconds {
            whole: seconds.integer_part(),
            fraction: fraction.mantissa() * 10_u128.pow(u32::from(MOST_FRACTION_DIGITS - fraction.scale())),
        }
    }

    /// The sum. `None` when 128 bits do not hold its whole seconds.
    fn plus(self, other: Seconds) -> Option<Seconds> {
        // 2 × 10^38 is less than 2^128.
        let fraction = self.fraction + other.fraction;
        Some(Seconds {
            whole: self.whole.checked_add(other.whole)?.checked_add(fraction / SECOND)?,
            fraction: fraction % SECOND,
        })
    }

    /// The difference to seconds that are not more than these.
    fn minus(self, other: Seconds) -> Seconds {
        let whole = self.whole - other.whole;
        if self.fraction < other.fraction {
            Seconds {
                whole: whole - 1,
                fraction: self.fraction + SECOND - other.fraction,
            }
        } else {
            Seconds {
                whole,
                fraction: self.fraction - other.fraction,
            }
        }
    }

    /// The seconds as one number. `None` when 128 bits do not hold its digits.
    fn to_decimal(self) -> Option<tempora::Decimal> {
        let fraction = tempora::Decimal::new(self.fraction, MOST_FRACTION_DIGITS).ok()?;
        let whole = self.whole.checked_mul(10_u128.pow(u32::from(fraction.scale())))?;
        tempora::Decimal::new(whole.checked_add(fraction.mantissa())?, fraction.scale()).ok()
    }
}

/// The sum of the seconds of two durations, as its order to zero and its absolute value. The value is `None` when no duration
/// holds it.
fn sum_of_seconds(left: Duration, right: Duration) -> (Ordering, Option<tempora::Decimal>) {
    let (left_seconds, right_seconds) = (Seconds::of(left), Seconds::of(right));
    let (is_negative, larger, smaller) = if left_seconds < right_seconds {
        (right.is_negative(), right_seconds, left_seconds)
    } else {
        (left.is_negative(), left_seconds, right_seconds)
    };
    let sum = if left.is_negative() == right.is_negative() {
        larger.plus(smaller)
    } else {
        Some(larger.minus(smaller))
    };
    let order = match sum {
        Some(Seconds::ZERO) => Ordering::Equal,
        Some(_) | None if is_negative => Ordering::Less,
        Some(_) | None => Ordering::Greater,
    };
    (order, sum.and_then(Seconds::to_decimal))
}

/// The error for a sum in `datatype` whose seconds have too many digits.
fn too_many_digits(datatype: Datatype) -> Error {
    Error::unsupported(datatype, Limit::DurationSeconds)
}

impl Duration {
    /// Adds the months to the months and the seconds to the seconds.
    ///
    /// Moving a date by the sum can give another day than moving it by one duration after the other, because the months
    /// always come first.
    ///
    /// ```
    /// use xsd_rs::temporal::Duration;
    ///
    /// let notice: Duration = xsd_rs::parse("P1M")?;
    /// let grace: Duration = xsd_rs::parse("P1Y14DT12H")?;
    /// assert_eq!(notice.checked_add(grace)?.to_string(), "P1Y1M14DT12H");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](ErrorKind::ValueSpace) if one of the two sums is positive and the other negative, as for
    /// `P1M` and `-P1D`. Returns [`Unsupported`](ErrorKind::Unsupported) for a sum beyond a
    /// [`Limit`](crate::error::Limit).
    pub fn checked_add(self, other: impl Into<Duration>) -> Result<Duration, Error> {
        let other: Duration = other.into();
        let months = self.total_months() + other.total_months();
        let (order, seconds) = sum_of_seconds(self, other);
        if months < 0 && order.is_gt() || months > 0 && order.is_lt() {
            return Err(Error::because(ErrorKind::ValueSpace, Datatype::Duration, Requirement::SameSign));
        }
        let magnitude = magnitude_of_months(months, Datatype::Duration)?;
        let seconds = seconds.ok_or_else(|| too_many_digits(Datatype::Duration))?;
        Ok(Duration(xsd::Duration::new(sign(months < 0 || order.is_lt()), magnitude, seconds)))
    }

    /// Subtracts the months from the months and the seconds from the seconds.
    ///
    /// ```
    /// use xsd_rs::temporal::Duration;
    ///
    /// let term: Duration = xsd_rs::parse("P1Y14D")?;
    /// let month: Duration = xsd_rs::parse("P1M")?;
    /// assert_eq!(term.checked_sub(month)?.to_string(), "P11M14D");
    ///
    /// // A month has no fixed length, so no duration is a month without a day.
    /// let day: Duration = xsd_rs::parse("P1D")?;
    /// assert!(month.checked_sub(day).is_err());
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`checked_add`](Duration::checked_add).
    pub fn checked_sub(self, other: impl Into<Duration>) -> Result<Duration, Error> {
        let other: Duration = other.into();
        self.checked_add(other.negated())
    }

    /// The duration of the same length in the other direction.
    pub(crate) fn negated(self) -> Duration {
        Duration(xsd::Duration::new(sign(!self.is_negative()), self.0.months(), self.0.seconds()))
    }
}

impl YearMonthDuration {
    /// Adds the months.
    ///
    /// ```
    /// use xsd_rs::temporal::YearMonthDuration;
    ///
    /// let warranty: YearMonthDuration = xsd_rs::parse("P2Y")?;
    /// let extension: YearMonthDuration = xsd_rs::parse("P18M")?;
    /// assert_eq!(warranty.checked_add(extension)?.to_string(), "P3Y6M");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Unsupported`](ErrorKind::Unsupported) for a sum beyond `u64::MAX` months either way.
    pub fn checked_add(self, other: YearMonthDuration) -> Result<YearMonthDuration, Error> {
        YearMonthDuration::from_months(self.total_months() + other.total_months())
    }

    /// Subtracts the months.
    ///
    /// ```
    /// use xsd_rs::temporal::YearMonthDuration;
    ///
    /// let year: YearMonthDuration = xsd_rs::parse("P1Y")?;
    /// let month: YearMonthDuration = xsd_rs::parse("P1M")?;
    /// assert_eq!(month.checked_sub(year)?.to_string(), "-P11M");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`checked_add`](YearMonthDuration::checked_add).
    pub fn checked_sub(self, other: YearMonthDuration) -> Result<YearMonthDuration, Error> {
        YearMonthDuration::from_months(self.total_months() - other.total_months())
    }
}

impl DayTimeDuration {
    /// Adds the seconds. The sum is exact.
    ///
    /// ```
    /// use std::time;
    /// use xsd_rs::temporal::DayTimeDuration;
    ///
    /// let shift: DayTimeDuration = xsd_rs::parse("PT7H30M")?;
    /// let overtime = time::Duration::from_secs(5400);
    /// assert_eq!(shift.checked_add(overtime)?.to_string(), "PT9H");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Unsupported`](ErrorKind::Unsupported) for a sum beyond a [`Limit`](crate::error::Limit).
    pub fn checked_add(self, other: impl Into<DayTimeDuration>) -> Result<DayTimeDuration, Error> {
        let other: DayTimeDuration = other.into();
        DayTimeDuration::sum(self.into(), other.into())
    }

    /// Subtracts the seconds. The difference is exact.
    ///
    /// ```
    /// use xsd_rs::temporal::DayTimeDuration;
    ///
    /// let budget: DayTimeDuration = xsd_rs::parse("PT8H")?;
    /// let spent: DayTimeDuration = xsd_rs::parse("PT8H0.5S")?;
    /// assert_eq!(budget.checked_sub(spent)?.to_string(), "-PT0.5S");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`checked_add`](DayTimeDuration::checked_add).
    pub fn checked_sub(self, other: impl Into<DayTimeDuration>) -> Result<DayTimeDuration, Error> {
        let other: DayTimeDuration = other.into();
        DayTimeDuration::sum(self.into(), other.negated().into())
    }

    /// The duration of the same length in the other direction.
    pub(crate) fn negated(self) -> DayTimeDuration {
        DayTimeDuration(xsd::DayTimeDuration::new(sign(!Duration::from(self).is_negative()), self.0.seconds()))
    }

    /// The sum of two durations, both without months.
    fn sum(left: Duration, right: Duration) -> Result<DayTimeDuration, Error> {
        let (order, seconds) = sum_of_seconds(left, right);
        let seconds = seconds.ok_or_else(|| too_many_digits(Datatype::DayTimeDuration))?;
        Ok(DayTimeDuration(xsd::DayTimeDuration::new(sign(order.is_lt()), seconds)))
    }
}
