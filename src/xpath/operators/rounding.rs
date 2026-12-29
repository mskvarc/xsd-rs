//! Rounding to fewer digits (XQuery 1.0 and XPath 2.0 Functions and Operators sections 6.4 and 17.1.3.4).

use crate::{
    numeric::Decimal,
    xpath::{budget::Budget, failure::Failure, operators::numeric::digits},
};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::cmp::Ordering;

/// The rounding mode, which chooses between the two nearest numbers with fewer digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::xpath) enum Rounding {
    /// Takes the one closer to zero.
    TowardZero,
    /// Takes the smaller one.
    Down,
    /// Takes the larger one.
    Up,
    /// Takes the closer one. A number halfway between them goes to the larger one.
    HalfUp,
    /// Takes the closer one. A number halfway between them goes to the one with an even last digit.
    HalfToEven,
}

/// The facts about a number that decide in which direction it is rounded.
struct RoundingCase {
    /// Whether the number is negative.
    is_negative: bool,
    /// How the digits that are dropped compare with one half of the last digit that is kept.
    rest: Ordering,
    /// Whether the last digit that is kept is odd.
    is_odd: bool,
}

impl Rounding {
    /// Whether the number is rounded to the one farther from zero.
    fn goes_away_from_zero(self, number: &RoundingCase) -> bool {
        match self {
            Rounding::TowardZero => false,
            Rounding::Down => number.is_negative,
            Rounding::Up => !number.is_negative,
            Rounding::HalfUp => number.rest.is_gt() || number.rest.is_eq() && !number.is_negative,
            Rounding::HalfToEven => number.rest.is_gt() || number.rest.is_eq() && number.is_odd,
        }
    }

    /// Rounds a binary number to a whole one. The sign is kept, even for a zero. NaN and the infinities stay as they are.
    pub(in crate::xpath) fn whole_binary(self, number: f64) -> f64 {
        let fraction = number % 1.0;
        let Some(rest) = fraction.abs().partial_cmp(&0.5).filter(|_| fraction != 0.0) else {
            return number;
        };
        // A number with a fraction is so small that both steps are exact.
        let whole = number - fraction;
        let between = RoundingCase {
            is_negative: number < 0.0,
            rest,
            is_odd: whole % 2.0 != 0.0,
        };
        let away = if self.goes_away_from_zero(&between) { 1.0 } else { 0.0 };
        (whole + f64::copysign(away, number)).copysign(number)
    }

    /// Rounds a decimal number to a whole one.
    pub(in crate::xpath) fn whole(self, number: &Decimal, budget: &mut Budget) -> Result<Decimal, Failure> {
        self.to_places(number, 0, budget)
    }

    /// Rounds a decimal number to this many digits after the point. A negative number of places rounds in front of the point.
    ///
    /// The time is linear in the number of digits. When the place is in front of the first digit, the result is 0. That is
    /// only right for the modes that round to the nearest number or toward zero, and no other one is used with such a place.
    pub(in crate::xpath) fn to_places(self, number: &Decimal, places: i64, budget: &mut Budget) -> Result<Decimal, Failure> {
        budget.build_text(digits(number))?;
        let fraction_digits = i64::try_from(number.fraction_digits()).unwrap_or(i64::MAX);
        if places >= fraction_digits {
            return Ok(number.clone());
        }
        let dropped = usize::try_from(fraction_digits.saturating_sub(places)).unwrap_or(usize::MAX);
        // The zero at the start takes a carry out of the first digit.
        let text = number.to_string();
        let mut kept = b"0".iter().copied().chain(text.bytes().filter(u8::is_ascii_digit)).collect::<Vec<_>>();
        let Some(length) = kept.len().checked_sub(dropped) else {
            return Ok(Decimal::from(0));
        };
        let rest = kept.split_off(length);
        if let Some(rest) = compared_with_half(&rest) {
            let between = RoundingCase {
                is_negative: number.is_negative(),
                rest,
                is_odd: kept.last().is_some_and(|digit| digit % 2 == 1),
            };
            if self.goes_away_from_zero(&between) {
                add_one(&mut kept);
            }
        }
        // A digit that is dropped in front of the point is replaced by a zero.
        let zeros = usize::try_from(places.saturating_neg()).unwrap_or_default();
        kept.resize(length + zeros, b'0');
        let point = kept.len() - usize::try_from(places).unwrap_or_default();
        let mut literal = String::with_capacity(kept.len() + 2);
        if number.is_negative() {
            literal.push('-');
        }
        literal.extend(kept.iter().take(point).copied().map(char::from));
        literal.push('.');
        literal.extend(kept.iter().skip(point).copied().map(char::from));
        literal.parse().map_err(Failure::from)
    }
}

/// Compares a fraction with these digits with one half. `None` when the fraction is zero.
fn compared_with_half(digits: &[u8]) -> Option<Ordering> {
    let (first, others) = digits.split_first()?;
    let has_others = others.iter().any(|digit| *digit != b'0');
    match (first, has_others) {
        (b'0', false) => None,
        (b'5', true) => Some(Ordering::Greater),
        (first, _) => Some(first.cmp(&b'5')),
    }
}

/// Adds one to the last digit of a number. The first digit has to be a zero, which takes the carry.
fn add_one(digits: &mut [u8]) {
    for digit in digits.iter_mut().rev() {
        if *digit < b'9' {
            *digit += 1;
            return;
        }
        *digit = b'0';
    }
}
