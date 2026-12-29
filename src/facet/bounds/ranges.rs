//! The bounds of a definition as ranges of plain numbers.
//!
//! A value in the range for its kind is within all bounds, and two comparisons find that out. A value outside is not yet
//! refused, because some ranges leave out values at their ends.

use crate::{
    Value,
    facet::bounds::Bound,
    temporal::rank::{Limit, Rank},
};
use alloc::boxed::Box;

/// The most digits behind the point of a decimal number that has a range.
const MOST_SCALE: usize = 9;

/// The values that all bounds of a definition surely allow.
#[derive(Clone, Debug)]
pub(super) enum Ranges {
    /// None of them.
    Unknown,
    /// The decimal numbers, as the integers that their digits write, by the number of the digits behind the point.
    Decimals(Box<[Range<i128>; MOST_SCALE + 1]>),
    /// The numbers of `xs:double`.
    Doubles(Range<f64>),
    /// The numbers of `xs:float`.
    Floats(Range<f32>),
    /// The dates, times and durations of either kind by their ranks.
    Ranks([Range<i64>; 2]),
}

/// The numbers from `first` to `last`. There are none when `first` is above `last`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Range<N> {
    /// The smallest number.
    first: N,
    /// The largest number.
    last: N,
}

impl<N: Copy + PartialOrd> Range<N> {
    /// Whether the number is in the range.
    #[inline]
    fn has(self, number: N) -> bool {
        self.first <= number && number <= self.last
    }

    /// The part of the range up to `end`, or from it on for a lower bound.
    fn up_to(self, bound: Bound, end: N) -> Range<N> {
        if bound.is_upper() && end < self.last {
            Range { last: end, ..self }
        } else if !bound.is_upper() && end > self.first {
            Range { first: end, ..self }
        } else {
            self
        }
    }
}

impl Ranges {
    /// The ranges between these bounds, whose values are all of one primitive datatype.
    pub(super) fn between(bounds: &[(Bound, Value)]) -> Ranges {
        let ranges = match bounds.first() {
            Some((_, Value::Decimal(_))) => decimals(bounds).map(Ranges::Decimals),
            Some((_, Value::Double(_))) => doubles(bounds).map(Ranges::Doubles),
            Some((_, Value::Float(_))) => floats(bounds).map(Ranges::Floats),
            _ => ranks(bounds).map(Ranges::Ranks),
        };
        ranges.unwrap_or(Ranges::Unknown)
    }

    /// Whether the value is surely within all bounds. `false` says nothing.
    #[inline]
    pub(super) fn have(&self, value: &Value) -> bool {
        match (self, value) {
            (Ranges::Decimals(ranges), Value::Decimal(number)) => number
                .in_128_bits()
                .and_then(|(unscaled, scale)| Some(ranges.get(usize::from(scale))?.has(unscaled)))
                .unwrap_or(false),
            (Ranges::Doubles(range), Value::Double(number)) => range.has(number.get()),
            (Ranges::Floats(range), Value::Float(number)) => range.has(number.get()),
            (Ranges::Ranks(ranges), _) => rank(value)
                .and_then(|Rank { number, kind }| Some(ranges.get(kind)?.has(number)))
                .unwrap_or(false),
            (Ranges::Unknown | Ranges::Decimals(_) | Ranges::Doubles(_) | Ranges::Floats(_), _) => false,
        }
    }
}

/// Asks a value for something that every date, time and duration has, as an `Option`. Another value has `None`.
macro_rules! of_time {
    ($value:expr, $place:ident => $of_place:expr, $duration:ident => $of_duration:expr) => {
        of_time! { $value, $place => $of_place, $duration => $of_duration; DateTime Time Date GYearMonth GYear GMonthDay GDay GMonth }
    };
    ($value:expr, $place:ident => $of_place:expr, $duration:ident => $of_duration:expr; $($name:ident)*) => {
        match $value {
            $(Value::$name(value) => {
                let $place = value.place();
                Some($of_place)
            })*
            Value::Duration($duration) => $of_duration,
            Value::String(_)
            | Value::Boolean(_)
            | Value::Decimal(_)
            | Value::Float(_)
            | Value::Double(_)
            | Value::HexBinary(_)
            | Value::Base64Binary(_)
            | Value::AnyUri(_)
            | Value::QName(_)
            | Value::Notation(_)
            | Value::List(_) => None,
        }
    };
}

/// The rank of a date, a time or a duration.
#[inline]
fn rank(value: &Value) -> Option<Rank> {
    of_time!(value, place => place.rank(), duration => duration.rank())
}

/// A date, a time or a duration as a limit.
fn limit(value: &Value) -> Option<Limit> {
    of_time!(value, place => place.limit(), duration => duration.limit())
}

/// The ranges of the ranks between bounds that are dates, times or durations.
fn ranks(bounds: &[(Bound, Value)]) -> Option<[Range<i64>; 2]> {
    let all = Range {
        first: i64::MIN,
        last: i64::MAX,
    };
    bounds.iter().try_fold([all; 2], |[one, other], (bound, value)| {
        let Limit { rank, distances } = limit(value)?;
        let end = |distance: i64| match bound {
            // One value alone has an even rank.
            Bound::MaxInclusive | Bound::MinInclusive if distance == 0 && rank % 2 == 0 => rank,
            Bound::MaxInclusive | Bound::MaxExclusive => rank - distance - 1,
            Bound::MinInclusive | Bound::MinExclusive => rank + distance + 1,
        };
        let [of_one, of_other] = distances.map(end);
        Some([one.up_to(*bound, of_one), other.up_to(*bound, of_other)])
    })
}

/// The ranges of the numbers with each scale between bounds that are decimal numbers. A scale has none when 128 bits do not
/// hold one of its ends. `None` when they do not hold a bound.
fn decimals(bounds: &[(Bound, Value)]) -> Option<Box<[Range<i128>; MOST_SCALE + 1]>> {
    let all = Range {
        first: i128::MIN,
        last: i128::MAX,
    };
    let mut ranges = [all; MOST_SCALE + 1];
    for (bound, value) in bounds {
        let Value::Decimal(limit) = value else { return None };
        let limit = limit.in_128_bits()?;
        for (scale, range) in (0..).zip(&mut ranges) {
            *range = match end_at_scale(*bound, limit, scale) {
                Some(end) => range.up_to(*bound, end),
                None => Range { first: 1, last: 0 },
            };
        }
    }
    Some(Box::new(ranges))
}

/// The last integer on the right side of a bound when each integer stands for one with `scale` digits behind the point. The
/// limit is an integer with a number of such digits, the last of which is not a zero.
fn end_at_scale(bound: Bound, (limit, limit_scale): (i128, u8), scale: u8) -> Option<i128> {
    if let Some(finer) = limit_scale.checked_sub(scale).filter(|finer| *finer > 0) {
        // The limit lies between two of the numbers.
        let below = limit.div_euclid(10_i128.checked_pow(finer.into())?);
        return Some(if bound.is_upper() { below } else { below + 1 });
    }
    let limit = limit.checked_mul(10_i128.checked_pow((scale - limit_scale).into())?)?;
    match bound {
        Bound::MaxInclusive | Bound::MinInclusive => Some(limit),
        Bound::MaxExclusive => limit.checked_sub(1),
        Bound::MinExclusive => limit.checked_add(1),
    }
}

/// Writes the function that gives the range between bounds that are floating-point numbers. `None` for a bound that is not a
/// number, and for one that no number is beyond.
macro_rules! floating_point {
    ($($name:ident: $variant:ident $number:ident;)*) => {
        $(
            #[doc = concat!("The range between bounds of `xs:", stringify!($name), "`. `None` when a bound is NaN or leaves no number.")]
            fn $name(bounds: &[(Bound, Value)]) -> Option<Range<$number>> {
                let all = Range {
                    first: $number::NEG_INFINITY,
                    last: $number::INFINITY,
                };
                bounds.iter().try_fold(all, |range, (bound, value)| {
                    let Value::$variant(limit) = value else { return None };
                    let limit = limit.get();
                    let end = match bound {
                        Bound::MaxInclusive | Bound::MinInclusive => limit,
                        Bound::MaxExclusive => limit.next_down(),
                        Bound::MinExclusive => limit.next_up(),
                    };
                    // The number next to an infinite one can be that number itself.
                    let is_exclusive = matches!(bound, Bound::MaxExclusive | Bound::MinExclusive);
                    (!limit.is_nan() && !(is_exclusive && limit.is_infinite())).then(|| range.up_to(*bound, end))
                })
            }
        )*
    };
}

floating_point! {
    doubles: Double f64;
    floats: Float f32;
}

#[cfg(test)]
mod tests;
