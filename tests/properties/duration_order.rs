//! The order of durations against the definition of section 3.3.6.1, with the model of dates and times.

use crate::{
    generator::Random,
    seven_properties::{SECOND, SevenProperties},
};
use std::cmp::Ordering;
use xsd_rs::{numeric::Decimal, temporal::Duration};

/// The years and the months of the four dates that the section adds the durations to. Each is the first moment of a month.
const DATES: [(i128, i128); 4] = [(1696, 9), (1697, 2), (1903, 3), (1903, 7)];

/// A duration as its months and its nanoseconds, which have one sign.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Properties {
    months: i128,
    nanoseconds: i128,
}

impl Properties {
    /// The order of the sums with the four dates. Only identical durations are equal, whatever the sums are.
    fn order(self, other: Properties) -> Option<Ordering> {
        if self == other {
            return Some(Ordering::Equal);
        }
        let [first, rest @ ..] = DATES.map(|(year, month)| {
            let date = SevenProperties {
                year: Some(year),
                month: Some(month),
                day: Some(1),
                hour: Some(0),
                minute: Some(0),
                second: Some(0),
                timezone_offset: Some(0),
            };
            let place = |duration: Properties| date.plus_duration(duration.months, duration.nanoseconds).time_on_timeline();
            place(self).cmp(&place(other))
        });
        (first.is_ne() && rest.iter().all(|order| *order == first)).then_some(first)
    }

    /// The same length in the other direction.
    fn negated(self) -> Properties {
        Properties {
            months: -self.months,
            nanoseconds: -self.nanoseconds,
        }
    }

    /// The duration of the crate, whose numbers and parts have to be these.
    fn duration(self) -> Duration {
        let duration = Duration::from_months_and_seconds(self.months, Decimal::new(self.nanoseconds, 9).unwrap()).unwrap();
        assert_eq!(duration.total_months(), self.months);
        assert_eq!(duration.total_seconds(), Decimal::new(self.nanoseconds, 9).unwrap());
        assert_eq!((duration.years(), duration.months()), (self.months / 12, self.months % 12));
        let minutes = self.nanoseconds / (60 * SECOND);
        assert_eq!(
            (duration.days(), duration.hours(), duration.minutes()),
            (minutes / 1_440, minutes / 60 % 24, minutes % 60),
            "{duration}"
        );
        assert_eq!(duration.seconds(), Decimal::new(self.nanoseconds % (60 * SECOND), 9).unwrap(), "{duration}");
        assert_eq!(xsd_rs::parse(&duration.to_string()), Ok(duration));
        duration
    }
}

/// A duration of these months and up to 70 days, and one in which `moved` of the months are days. Those are up to two days
/// more or less than on average.
fn alike(random: &mut Random, months: u64, moved: u64) -> [Properties; 2] {
    let day = 86_400 * SECOND;
    let (months, moved) = (i128::from(months), i128::from(moved));
    let mut below = |bound: u64| i128::from(random.number_below(bound));
    let days = below(70);
    let first = Properties {
        months,
        nanoseconds: days * day + below(3) * SECOND / 2,
    };
    let nanoseconds = (moved * 146_097 / 4_800 + days + below(5) - 2) * day + (below(5) - 2) * SECOND / 2;
    let second = Properties {
        months: months - moved,
        nanoseconds: nanoseconds.max(0),
    };
    [first, second]
}

/// A duration of up to 420 years, and one of about the same length.
fn pair(random: &mut Random) -> [Properties; 2] {
    let most_months = [3, 30, 5_040][random.below(3)];
    let months = random.number_below(most_months);
    let moved = random.number_below(months + 1);
    let [first, second] = alike(random, months, moved);
    match random.below(8) {
        0 => [first, second.negated()],
        1..=4 => [first, second],
        _other => [first.negated(), second.negated()],
    }
}

/// Two durations of up to the largest number of months, which are at most 40 months apart and have about the same length.
fn long_pair(random: &mut Random) -> [Properties; 2] {
    let most_months = [1 << 16, 1 << 32, u64::MAX][random.below(3)];
    let most_moved = [0, 3, 40][random.below(3)];
    let moved = random.number_below(most_moved + 1);
    let months = match random.below(4) {
        0 => u64::MAX,
        _other => moved + random.number_below(most_months - 40),
    };
    let durations = alike(random, months, moved);
    if random.below(2) == 0 {
        durations
    } else {
        durations.map(Properties::negated)
    }
}

/// Asserts that 20,000 pairs have the order of the definition, and that every order is among them.
fn assert_orders(seed: u64, pair: impl Fn(&mut Random) -> [Properties; 2]) {
    let mut random = Random::new(seed);
    let mut found = [0; 4];
    for _ in 0..20_000 {
        let [first, second] = pair(&mut random);
        let (duration, other) = (first.duration(), second.duration());
        let order = first.order(second);
        assert_eq!(duration.partial_cmp(&other), order, "{duration} and {other}");
        assert_eq!(other.partial_cmp(&duration), order.map(Ordering::reverse), "{other} and {duration}");
        assert_eq!(duration == other, first == second, "{duration} and {other}");
        found[order.map_or(3, |order| usize::from(order.is_ge()) + usize::from(order.is_gt()))] += 1;
    }
    assert!(found.iter().all(|count| *count > 100), "{found:?} less, equal, greater and incomparable");
}

#[test]
fn durations_have_the_order_of_the_sums_with_four_dates() {
    assert_orders(0x5dee_ce66_d129_3b47, pair);
}

#[test]
fn long_durations_have_the_order_of_the_sums_with_four_dates() {
    assert_orders(0x2545_f491_4f6c_dd1d, long_pair);
}
