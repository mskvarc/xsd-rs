//! The nine date and time datatypes against the seven-property model as section E.3 of the Recommendation writes it.

use crate::{
    date_time_type::DateTimeType,
    random::random,
    seven_properties::{SECOND, SevenProperties, days_in_month},
    share::share,
};
use std::{
    cmp::Ordering,
    hash::{BuildHasher, BuildHasherDefault, DefaultHasher},
    ops::RangeInclusive,
    sync::atomic::{AtomicU64, Ordering::Relaxed},
};
use xsd_rs::{
    error::Limit,
    temporal::{Date, DateTime, DateTimeStamp, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time},
};

/// The random pairs of one part, and the parts. Those of a debug build are a sample.
const PAIRS: (u32, u32) = if cfg!(debug_assertions) { (100, 100) } else { (10_000, 1_000) };

/// The most minutes between a local time and UTC.
const WIDEST: i128 = 840;

/// The minutes of a day.
const DAY: i128 = 1440;

/// Makes the literals of one datatype.
pub(crate) struct Generator {
    /// The state of the random numbers.
    state: u64,
    /// The properties of an example. A property is present in every value, or absent in every value, as it is here.
    example: SevenProperties,
}

impl Generator {
    /// The generator of one part of a test, for the datatype that this value belongs to.
    pub(crate) fn new<T: DateTimeType>(part: u32, example: T) -> Generator {
        Generator {
            state: u64::from(part) << 32,
            example: example.properties(),
        }
    }

    /// A number below `bound`.
    pub(crate) fn below(&mut self, bound: u64) -> u64 {
        random(&mut self.state) % bound
    }

    /// A number of the range, which is often its first or its last one.
    pub(crate) fn number(&mut self, range: RangeInclusive<i128>) -> i128 {
        match self.below(8) {
            0 => *range.start(),
            1 => *range.end(),
            _ => range.start() + i128::from(self.below(u64::try_from(range.end() - range.start() + 1).unwrap())),
        }
    }

    /// A year, more often one near to a change in how it is written or of the time that people live in.
    fn year(&mut self) -> i128 {
        match self.below(5) {
            0 => self.number(i32::MIN.into()..=i32::MAX.into()),
            1 => self.number(-5..=5),
            2 => self.number(9_990..=10_010),
            3 => self.number(-10_010..=-9_990),
            _ => self.number(1_890..=2_110),
        }
    }

    /// An hour, a minute and a second in nanoseconds, with any number of digits behind its point. The hour can be 24.
    fn time(&mut self) -> [i128; 3] {
        if self.below(16) == 0 {
            return [24, 0, 0];
        }
        let places = u32::try_from(self.below(10)).unwrap();
        let fraction = self.number(0..=10_i128.pow(places) - 1) * 10_i128.pow(9 - places);
        [self.number(0..=23), self.number(0..=59), self.number(0..=59) * SECOND + fraction]
    }

    /// An offset, and none in a quarter of the cases when the datatype has values without one.
    fn offset(&mut self) -> Option<i128> {
        match self.below(4) {
            0 if self.example.timezone_offset.is_none() => None,
            1 => Some(0),
            _ => Some(self.number(-WIDEST..=WIDEST)),
        }
    }

    /// The numbers of the fragments of a literal.
    pub(crate) fn fragments(&mut self) -> SevenProperties {
        let example = self.example;
        let year = example.year.map(|_| self.year());
        let month = example.month.map(|_| self.number(1..=12));
        // A month without a year has the days of a leap year.
        let days = month.map_or(31, |month| days_in_month(year.or(Some(1972)), month));
        let day = example.day.map(|_| self.number(1..=days));
        let time = example.hour.map(|_| self.time());
        SevenProperties {
            year,
            month,
            day,
            hour: time.map(|[hour, _, _]| hour),
            minute: time.map(|[_, minute, _]| minute),
            second: time.map(|[_, _, second]| second),
            timezone_offset: self.offset(),
        }
    }

    /// The numbers of the fragments of a value whose place on the timeline is about 15 hours from that of `value` at most.
    /// Very often the distance is 14 hours or nothing, or one unit more or less.
    fn near(&mut self, value: SevenProperties) -> SevenProperties {
        let distance = match self.below(4) {
            0 => self.number(-900..=900),
            1 => 0,
            2 => WIDEST,
            _ => -WIDEST,
        };
        let unit = if self.below(2) == 0 { 0 } else { self.number(-1..=1) };
        let own_offset = value.timezone_offset.unwrap_or(0);
        let mut fragments = value;
        if let Some(second) = value.second {
            // The local time moves by the distance and by what the offsets differ in.
            fragments.timezone_offset = self.offset();
            let minutes = distance + fragments.timezone_offset.unwrap_or(0) - own_offset;
            fragments.second = Some(second + minutes * 60 * SECOND + unit);
        } else {
            // The local day moves by whole days, and the offset makes up for the rest.
            let days = if value.day.is_some() { self.number(-1..=1) } else { 0 };
            fragments.day = value.day.map(|day| day + days);
            let offset = own_offset + days * DAY - distance - unit;
            let is_offset = (-WIDEST..=WIDEST).contains(&offset) && self.below(8) > 0;
            fragments.timezone_offset = if is_offset { Some(offset) } else { self.offset() };
        }
        fragments.new_date_time()
    }

    /// A literal of the fragments, which is often not the canonical representation of the value.
    fn literal(&mut self, fragments: SevenProperties) -> String {
        let mut text = SevenProperties {
            timezone_offset: None,
            ..fragments
        }
        .canonical();
        if fragments.year == Some(0) && self.below(2) == 0 {
            text.insert(0, '-');
        }
        if fragments.second.is_some() && self.below(4) == 0 {
            let point = if text.contains('.') { "" } else { "." };
            text = format!("{text}{point}{}", "0".repeat(1 + usize::try_from(self.below(12)).unwrap()));
        }
        let zero = ["Z", "+00:00", "-00:00"][usize::try_from(self.below(3)).unwrap()];
        let offset = match fragments.timezone_offset {
            None => String::new(),
            Some(0) => zero.to_owned(),
            Some(minutes) => format!("{}{:02}:{:02}", if minutes < 0 { '-' } else { '+' }, minutes.abs() / 60, minutes.abs() % 60),
        };
        text + &offset
    }

    /// A value of the crate from a literal of these fragments, and the same value of the model. `None` when the value lies in
    /// a year that the crate does not hold, which it has to report.
    pub(crate) fn read<T: DateTimeType>(&mut self, fragments: SevenProperties) -> Option<(T, SevenProperties)> {
        let literal = self.literal(fragments);
        let expected = fragments.new_date_time();
        let is_held = expected.year.is_none_or(|year| i32::try_from(year).is_ok());
        let value = match xsd_rs::parse::<T>(&literal) {
            Ok(value) => value,
            Err(error) => {
                assert!(!is_held && error.limit() == Some(Limit::Year), "{literal:?} is {error}");
                return None;
            }
        };
        assert!(is_held, "{literal:?}");
        assert_eq!(value.properties(), expected, "{literal:?}");
        let canonical = value.to_string();
        assert_eq!(canonical, expected.canonical(), "{literal:?}");
        assert!(xsd_rs::parse::<T>(&canonical).is_ok_and(|again| again.identical(&value)), "{literal:?}");
        Some((value, expected))
    }
}

/// The hash of a value under fixed keys.
fn hash<T: DateTimeType>(value: T) -> u64 {
    BuildHasherDefault::<DefaultHasher>::default().hash_one(value)
}

/// Asserts the relations of two values, and returns their order.
fn assert_relations<T: DateTimeType>((value, properties): (T, SevenProperties), (other, others): (T, SevenProperties)) -> Option<Ordering> {
    let order = properties.order(others);
    assert_eq!(value.partial_cmp(&other), order, "{value} and {other}");
    assert_eq!(other.partial_cmp(&value), order.map(Ordering::reverse), "{other} and {value}");
    assert_eq!(value == other, order == Some(Ordering::Equal), "{value} and {other}");
    assert_eq!(value.identical(&other), properties == others, "{value} and {other}");
    if value == other {
        assert_eq!(hash(value), hash(other), "{value} and {other}");
    }
    order
}

/// Asserts that the crate and the model agree on random pairs of `T`. Half of them are near to each other. `example` is a
/// literal, which has no offset when the datatype has values without one.
fn assert_pairs<T: DateTimeType>(example: &str) {
    let example = xsd_rs::parse::<T>(example).unwrap();
    let (count, parts) = PAIRS;
    // How often a pair was less, equal, greater, and incomparable.
    let found = [const { AtomicU64::new(0) }; 4];
    let taken = share(&T::DATATYPE.to_string(), parts, |part| {
        let mut generator = Generator::new(part, example);
        for index in 0..count {
            let pair = loop {
                let fragments = generator.fragments();
                let Some(value) = generator.read::<T>(fragments) else { continue };
                let fragments = if index % 2 == 0 { generator.near(value.1) } else { generator.fragments() };
                if let Some(other) = generator.read::<T>(fragments) {
                    break (value, other);
                }
            };
            let place = match assert_relations(pair.0, pair.1) {
                Some(order) => usize::from(order.is_ge()) + usize::from(order.is_gt()),
                None => 3,
            };
            found[place].fetch_add(1, Relaxed);
        }
    });
    let found = found.map(AtomicU64::into_inner);
    println!("{}: {found:?} less, equal, greater and incomparable", T::DATATYPE);
    let is_partial = example.properties().timezone_offset.is_none();
    let least = u64::from(count) * u64::from(taken) / 100;
    assert!(found[..3].iter().all(|count| *count > least) && (found[3] > least) == is_partial, "{found:?}");
}

#[test]
fn pairs_of_date_time_agree_with_the_model() {
    assert_pairs::<DateTime>("2000-01-01T00:00:00");
}

#[test]
fn pairs_of_date_time_stamp_agree_with_the_model() {
    assert_pairs::<DateTimeStamp>("2000-01-01T00:00:00Z");
}

#[test]
fn pairs_of_date_agree_with_the_model() {
    assert_pairs::<Date>("2000-01-01");
}

#[test]
fn pairs_of_time_agree_with_the_model() {
    assert_pairs::<Time>("00:00:00");
}

#[test]
fn pairs_of_g_year_month_agree_with_the_model() {
    assert_pairs::<GYearMonth>("2000-01");
}

#[test]
fn pairs_of_g_year_agree_with_the_model() {
    assert_pairs::<GYear>("2000");
}

#[test]
fn pairs_of_g_month_day_agree_with_the_model() {
    assert_pairs::<GMonthDay>("--01-01");
}

#[test]
fn pairs_of_g_day_agree_with_the_model() {
    assert_pairs::<GDay>("---01");
}

#[test]
fn pairs_of_g_month_agree_with_the_model() {
    assert_pairs::<GMonth>("--01");
}
