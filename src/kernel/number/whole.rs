//! Integers of up to nineteen digits.

use crate::kernel::{
    digits::{high_halves, joined, values},
    number::{
        split_sign,
        word::{last_in_word, value},
    },
};

/// An integer as a text writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Whole {
    /// Whether there is a `-` before the digits, which zero can have too.
    pub(crate) is_negative: bool,
    /// The digits as one number.
    pub(crate) digits: u64,
}

/// The integer that a text of 1 to 19 digits with an optional sign writes. `None` for every other text.
#[inline(always)]
#[expect(clippy::inline_always, reason = "a short number is read in fewer instructions than a call takes")]
pub(crate) fn integer(text: &[u8]) -> Option<Whole> {
    let (is_negative, digits) = split_sign(text);
    Some(Whole {
        is_negative,
        digits: number(digits)?,
    })
}

/// The same for a datatype whose largest integer has five digits or fewer.
///
/// Its literals come in all lengths from one to five, so fewer lengths have a way of their own here.
#[inline(always)]
#[expect(clippy::inline_always, reason = "a short number is read in fewer instructions than a call takes")]
pub(crate) fn small_integer(text: &[u8]) -> Option<Whole> {
    let (is_negative, digits) = split_sign(text);
    let digits = if (4..8).contains(&digits.len()) {
        value(last_in_word(digits))
    } else {
        number(digits)
    }?;
    Some(Whole { is_negative, digits })
}

/// The number that 1 to 19 digits write.
#[inline(always)]
#[expect(clippy::inline_always, reason = "a short number is read in fewer instructions than a call takes")]
pub(super) fn number(digits: &[u8]) -> Option<u64> {
    if digits.len() < 4 {
        return few_digits(digits);
    }
    // A year has four digits and a day without hyphens has eight, and both fill a word.
    if let Ok(digits) = <[u8; 4]>::try_from(digits) {
        return four_digits(digits).map(u64::from);
    }
    if let Ok(digits) = <[u8; 8]>::try_from(digits) {
        return value(values(digits));
    }
    if digits.len() < 8 {
        return value(last_in_word(digits));
    }
    let (first, last) = (values(*digits.first_chunk::<8>()?), values(*digits.last_chunk::<8>()?));
    if digits.len() <= 16 {
        // The first word has the digits that the last one lacks, and zeros in front of them.
        let first = first << (8 * (digits.len().wrapping_neg() & 7));
        let is_valid = high_halves(first) | high_halves(last) == 0;
        return is_valid.then(|| 100_000_000 * u64::from(joined(first)) + u64::from(joined(last)));
    }
    if digits.len() > 19 {
        return None;
    }
    let middle = values(*digits.get(digits.len() - 16..)?.first_chunk::<8>()?);
    let first = first << (8 * (24 - digits.len()));
    let is_valid = high_halves(first) | high_halves(middle) | high_halves(last) == 0;
    is_valid.then(|| 100_000_000 * (100_000_000 * u64::from(joined(first)) + u64::from(joined(middle))) + u64::from(joined(last)))
}

/// The number that one to three digits write.
#[inline]
fn few_digits(digits: &[u8]) -> Option<u64> {
    // What the first digit and the middle one count, by the number of digits. A digit that is there twice counts as the last one
    // alone.
    const WEIGHTS: [(u32, u32); 4] = [(0, 0), (0, 0), (10, 0), (100, 10)];
    let digit = |character: u8| u32::from(character).wrapping_sub(b'0'.into());
    let (first, middle, last) = (digit(*digits.first()?), digit(*digits.get(digits.len() / 2)?), digit(*digits.last()?));
    let (of_first, of_middle) = *WEIGHTS.get(digits.len())?;
    (first <= 9 && middle <= 9 && last <= 9).then(|| (of_first * first + of_middle * middle + last).into())
}

/// The number that four digits write.
#[inline]
pub(crate) fn four_digits(digits: [u8; 4]) -> Option<u16> {
    // The steps are those for eight digits. Four of them fit a word whose masks are part of an instruction.
    let digits = u32::from_le_bytes(digits) ^ 0x3030_3030;
    if (digits | digits.wrapping_add(0x0606_0606)) & 0xF0F0_F0F0 != 0 {
        return None;
    }
    // The first number of two digits is in the lowest byte, and the other one two bytes above it.
    let pairs = (10 * digits + (digits >> 8)) & 0x00FF_00FF;
    Some(((pairs.wrapping_mul((100 << 16) + 1) >> 16) & 0xFFFF) as u16)
}
