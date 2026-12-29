//! The decimals that hold their digits as one binary number.

use crate::{
    kernel::{
        long_text::LongText,
        number::{POWERS_OF_TEN, whole},
        short_text::{self, FOURTEEN_DIGITS_END, ShortText},
    },
    scan::numeral::U64_DIGITS,
};
use core::cmp::Ordering;

/// The number of digits of 2^128.
const MOST_DIGITS: usize = 39;

/// The largest number of digits after the point.
const MOST_FRACTION_DIGITS: u8 = 38;

/// The number `unscaled` / 10^`scale`, or its negative.
///
/// Two equal numbers have equal fields. `unscaled` ends in no zero unless `scale` is 0, and zero is not negative.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct Small {
    /// Whether the value is below zero.
    negative: bool,
    /// The number of digits after the point, at most [`MOST_FRACTION_DIGITS`].
    scale: u8,
    /// The digits as one number.
    unscaled: u128,
}

/// The number with this sign and `unscaled` * 10^`digits` as its absolute value, for at most 18 digits.
#[inline]
fn scaled(negative: bool, unscaled: u64, digits: u8) -> Option<i128> {
    let magnitude = (u128::from(unscaled) * u128::from(*POWERS_OF_TEN.get(usize::from(digits))?)).cast_signed();
    Some(if negative { -magnitude } else { magnitude })
}

impl Small {
    /// The number `unscaled` / 10^`scale`, or its negative. `unscaled` ends in no zero unless `scale` is 0, and `scale` is
    /// one that [`scale_of`](Small::scale_of) gives.
    #[inline]
    pub(super) fn new(negative: bool, unscaled: u128, scale: u8) -> Small {
        debug_assert!(scale <= MOST_FRACTION_DIGITS, "a scale of {scale} belongs to the large form");
        debug_assert!(scale == 0 || !unscaled.is_multiple_of(10), "{unscaled} has a zero at its end after the point");
        Small {
            negative: negative && unscaled != 0,
            scale,
            unscaled,
        }
    }

    /// The integer `magnitude`, or its negative.
    pub(super) const fn integer(negative: bool, magnitude: u128) -> Small {
        Small {
            negative: negative && magnitude != 0,
            scale: 0,
            unscaled: magnitude,
        }
    }

    /// The scale of a value with so many digits after the point. `None` for too many.
    #[inline]
    pub(super) fn scale_of(fraction_digits: impl TryInto<u8>) -> Option<u8> {
        fraction_digits.try_into().ok().filter(|scale| *scale <= MOST_FRACTION_DIGITS)
    }

    /// The value of the digits before the point and of those after it, which end in no zero. `None` when they do not
    /// fit.
    pub(super) fn from_digits(negative: bool, integer: &[u8], fraction: &[u8]) -> Option<Small> {
        let scale = Small::scale_of(fraction.len())?;
        if integer.len() > MOST_DIGITS {
            return None;
        }
        let append = |number: u128, digits: &[u8]| {
            let chunk = u128::from(whole::integer(digits)?.digits);
            if number == 0 {
                return Some(chunk);
            }
            number.checked_mul((*POWERS_OF_TEN.get(digits.len())?).into())?.checked_add(chunk)
        };
        let unscaled = integer.chunks(U64_DIGITS).try_fold(0, append)?;
        Some(Small::new(negative, fraction.chunks(U64_DIGITS).try_fold(unscaled, append)?, scale))
    }

    /// Whether the value is below zero.
    pub(super) fn is_negative(&self) -> bool {
        self.negative
    }

    /// The number of digits after the point.
    pub(super) fn scale(&self) -> u8 {
        self.scale
    }

    /// The digits as one number.
    pub(super) fn unscaled(&self) -> u128 {
        self.unscaled
    }

    /// The number of digits of the unscaled number, at least 1.
    pub(super) fn digits(&self) -> u32 {
        1 + self.unscaled.checked_ilog10().unwrap_or_default()
    }

    /// The order of two integers below 2^127. `None` says nothing about it.
    #[inline]
    pub(super) fn cmp_integer(&self, other: &Small) -> Option<Ordering> {
        let signed = |number: &Small| {
            let magnitude = i128::try_from(number.unscaled).ok()?;
            Some(if number.negative { -magnitude } else { magnitude })
        };
        Some(signed(self)?.cmp(&signed(other)?))
    }

    /// The order of the two numbers, when neither has many digits. `None` says nothing about it.
    #[inline]
    pub(super) fn cmp_short(&self, other: &Small) -> Option<Ordering> {
        /// The most digits after the point. A number of 64 bits times this power of ten fits an `i128`.
        const FEW: u8 = 18;
        let (left, right) = (u64::try_from(self.unscaled).ok()?, u64::try_from(other.unscaled).ok()?);
        if self.scale.max(other.scale) > FEW {
            return None;
        }
        // The number with fewer digits after the point is written with as many as the other one. No branch asks which one it is or
        // which one is below zero, because the pairs of a sort come in any order.
        let left = scaled(self.negative, left, other.scale.saturating_sub(self.scale))?;
        let right = scaled(other.negative, right, self.scale.saturating_sub(other.scale))?;
        Some(left.cmp(&right))
    }

    /// The order of the absolute values.
    pub(super) fn cmp_magnitude(&self, other: &Small) -> Ordering {
        // The number with fewer digits after the point is written with as many as the other one. When it does not fit
        // then, it is above every number that does.
        let scaled = |unscaled: u128, digits: u8| unscaled.checked_mul(10_u128.pow(u32::from(digits)));
        match self.scale.cmp(&other.scale) {
            Ordering::Equal => self.unscaled.cmp(&other.unscaled),
            Ordering::Less => scaled(self.unscaled, other.scale - self.scale).map_or(Ordering::Greater, |unscaled| unscaled.cmp(&other.unscaled)),
            Ordering::Greater => scaled(other.unscaled, self.scale - other.scale).map_or(Ordering::Less, |unscaled| self.unscaled.cmp(&unscaled)),
        }
    }

    /// A number of characters that the canonical representation has at most.
    pub(super) fn text_room(&self) -> usize {
        // The digits, or as many zeros as there are places, with a sign, a point and a digit before it.
        let digits = if u64::try_from(self.unscaled).is_ok() { U64_DIGITS + 1 } else { MOST_DIGITS };
        3 + digits.max(self.scale.into())
    }

    /// The canonical representation without the sign.
    pub(super) fn magnitude(&self) -> LongText {
        LongText::new(false, self.unscaled, self.scale)
    }

    /// The canonical representation.
    pub(super) fn text(&self) -> LongText {
        LongText::new(self.negative, self.unscaled, self.scale)
    }

    /// The canonical representation of a number that has few enough digits.
    #[inline]
    pub(super) fn short_text(&self) -> Option<ShortText> {
        let unscaled = u64::try_from(self.unscaled).ok().filter(|unscaled| *unscaled < FOURTEEN_DIGITS_END)?;
        match self.scale {
            0 => Some(ShortText::of_integer(self.negative, unscaled)),
            1..=short_text::MOST_FRACTION_DIGITS => Some(ShortText::of_decimal(self.negative, unscaled, self.scale)),
            _ => None,
        }
    }
}
