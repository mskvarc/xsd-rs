//! The order of two durations by the four dates that they are added to (XSD 1.1 Part 2 section 3.3.6.1).

use crate::temporal::{
    calendar::{CYCLE_DAYS, CYCLE_MONTHS, CalendarDate},
    duration::{DayTimeDuration, Duration, usual_form::POWERS_OF_TEN},
    model::DAY,
    rank::{Limit, Rank},
};
use core::cmp::Ordering;
use tempora::{Sign, xsd};

/// The years and the months of the four dates. Each date is the first moment of a month.
const STARTS: [(u64, u64); 4] = [(1696, 9), (1697, 2), (1903, 3), (1903, 7)];

/// The seconds of a month on average, which is a 4,800th of the seconds of 400 years.
const MONTH: i64 = 2_629_746;

/// Twice the seconds that the months of a duration can lead away from their average, which is less than five days.
const UNEVEN_MONTHS: i64 = 2 * 5 * 86_400;

/// The order that the sums with four reference dates agree on (XSD 1.1 Part 2 section 3.3.6.1).
///
/// `None` if they don't agree. It's also `None` if each date gives equal sums for two durations that differ, such as
/// `P400Y` and `P146097D`.
impl PartialOrd for Duration {
    fn partial_cmp(&self, other: &Duration) -> Option<Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

/// The order of the two numbers of seconds.
impl PartialOrd for DayTimeDuration {
    #[inline]
    fn partial_cmp(&self, other: &DayTimeDuration) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// By hand, because nearly every duration is a number of nanoseconds, and two such numbers are compared without a branch.
impl Ord for DayTimeDuration {
    #[inline]
    fn cmp(&self, other: &DayTimeDuration) -> Ordering {
        match (nanoseconds(self.0), nanoseconds(other.0)) {
            (Some(nanoseconds), Some(other)) => nanoseconds.cmp(&other),
            (Some(_) | None, Some(_) | None) => self.0.cmp(&other.0),
        }
    }
}

/// The nanoseconds of a duration. `None` for one whose digits do not fit 64 bits, and for more than nine digits of a second.
#[inline]
fn nanoseconds(duration: xsd::DayTimeDuration) -> Option<i128> {
    let seconds = duration.seconds();
    let digits = u64::try_from(seconds.mantissa()).ok()?;
    let unit = *POWERS_OF_TEN.get(9_usize.checked_sub(seconds.scale().into())?)?;
    let nanoseconds = (u128::from(digits) * u128::from(unit)).cast_signed();
    Some(if duration.sign() == Sign::Negative { -nanoseconds } else { nanoseconds })
}

/// How far a duration leads from the start of a month, in either direction. The parts are in the order of their weight.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Reach {
    /// Whether the whole seconds are 2^128 more than `seconds` says.
    is_beyond: bool,
    /// The whole seconds.
    seconds: u128,
    /// The fraction of a second.
    fraction: tempora::Decimal,
}

impl Duration {
    /// The place of two durations in one order of all durations, for [`XsdType::total_cmp`](crate::XsdType::total_cmp).
    pub(super) fn total_order(self, other: Duration) -> Ordering {
        // The partial order decides nearly every pair, and it is quicker. It leaves out only durations of one sign.
        self.partial_cmp(&other).unwrap_or_else(|| {
            let reaches = |duration: Duration| STARTS.map(|start| duration.reach(start));
            // Where all four are equal and the months too, so are the seconds.
            let order = reaches(self).cmp(&reaches(other)).then(self.0.months().cmp(&other.0.months()));
            if self.is_negative() { order.reverse() } else { order }
        })
    }

    /// The rank of the duration. `None` for one of 2^32 months, of 2^60 seconds, or longer.
    #[inline]
    pub(crate) fn rank(self) -> Option<Rank> {
        let seconds = self.0.seconds();
        let (whole, has_fraction) = if seconds.is_integer() {
            (seconds.mantissa(), false)
        } else {
            (seconds.integer_part(), true)
        };
        let whole = i64::try_from(whole).ok().filter(|seconds| *seconds < 1 << 60)?;
        let months = i64::from(u32::try_from(self.0.months()).ok()?);
        let number = 2 * (MONTH * months + whole) + i64::from(has_fraction);
        Some(Rank {
            number: if self.is_negative() { -number } else { number },
            kind: usize::from(months > 0),
        })
    }

    /// The duration as a limit. `None` as for [`rank`](Duration::rank).
    pub(crate) fn limit(self) -> Option<Limit> {
        let Rank { number, kind } = self.rank()?;
        Some(Limit {
            rank: number,
            distances: if kind == 0 { [0, UNEVEN_MONTHS] } else { [UNEVEN_MONTHS, 2 * UNEVEN_MONTHS] },
        })
    }

    /// How far the duration leads from the start of this month.
    fn reach(self, (year, month): (u64, u64)) -> Reach {
        // The calendar repeats after a cycle, so whole cycles are counted apart. The rest leads to no year before 1296.
        let (cycles, months) = (self.0.months() / CYCLE_MONTHS, self.0.months() % CYCLE_MONTHS);
        let start = 12 * year + month - 1;
        let end = if self.is_negative() { start - months } else { start + months };
        let days = u128::from(cycles) * CYCLE_DAYS + u128::from(first_day(end).abs_diff(first_day(start)));
        let (seconds, is_beyond) = (days * u128::from(DAY)).overflowing_add(self.0.seconds().integer_part());
        Reach {
            is_beyond,
            seconds,
            fraction: self.0.seconds().fractional_part(),
        }
    }
}

/// The number of the first day of a month, which counts from the first month of the year 0.
fn first_day(month: u64) -> i64 {
    let (year, month) = ((month / 12).cast_signed(), (month % 12) as u8 + 1);
    CalendarDate { year, month, day: 1 }.day_number()
}

#[cfg(test)]
mod tests {
    use crate::temporal::{
        calendar::CYCLE_MONTHS,
        duration::{
            DayTimeDuration,
            Duration,
            order::{MONTH, STARTS, UNEVEN_MONTHS},
        },
    };

    #[test]
    fn day_time_durations_have_the_order_of_their_seconds() {
        let literals = [
            "PT0S",
            "-PT0S",
            "PT1S",
            "-PT1S",
            "PT1.5S",
            "PT1.50S",
            "PT1.499999999S",
            "-PT1.5S",
            "PT0.000000001S",
            "PT0.0000000001S",
            "-PT0.0000000001S",
            "P1D",
            "PT86400S",
            "PT86399.999999999S",
            "PT18446744073709551615S",
            "PT18446744073709551616S",
            "PT18446744073.709551615S",
            "PT18446744073.709551616S",
            "-PT18446744073709551616S",
            "PT1.0000000000000000000000000001S",
        ];
        let values = literals.map(|literal| literal.parse::<DayTimeDuration>().unwrap());
        for one in values {
            for other in values {
                assert_eq!(one.cmp(&other), one.0.cmp(&other.0), "{one} and {other}");
                assert_eq!(one == other, one.0 == other.0, "{one} and {other}");
                let (one, other) = (Duration::from(one), Duration::from(other));
                assert_eq!(one == other, one.0 == other.0, "{one} and {other}");
            }
        }
    }

    #[test]
    fn durations_that_differ_in_one_part_are_not_equal() {
        let literals = ["P1M", "-P1M", "P2M", "P1MT1S", "P1MT0.1S", "P1MT0.01S", "PT1S", "P1MT18446744073709551617S"];
        let values = literals.map(|literal| literal.parse::<Duration>().unwrap());
        for (place, one) in values.iter().enumerate() {
            for (other_place, other) in values.iter().enumerate() {
                assert_eq!(one == other, place == other_place, "{one} and {other}");
            }
        }
    }

    #[test]
    fn months_lead_less_than_five_days_away_from_their_average() {
        assert_eq!(i128::from(MONTH) * i128::from(CYCLE_MONTHS), 146_097 * 86_400);
        for months in (0..=i128::from(CYCLE_MONTHS)).flat_map(|months| [months, -months]) {
            let duration = Duration::from_months_and_seconds(months, 0).unwrap();
            for start in STARTS {
                let seconds = i64::try_from(duration.reach(start).seconds).unwrap();
                let average = MONTH * i64::try_from(months.abs()).unwrap();
                assert!(2 * (seconds - average).abs() < UNEVEN_MONTHS, "{months} months from {start:?}");
            }
        }
    }
}
