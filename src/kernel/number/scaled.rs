//! Decimal numbers of up to nineteen digits with a point.

use crate::kernel::{
    digits::{joined, others, values},
    number::{
        POWERS_OF_TEN,
        split_sign,
        whole::number,
        word::{last_bytes, last_in_word, value, without_point, word_at},
    },
};
use core::num::NonZeroU32;

/// A decimal number as a text writes it, which is `digits` / 10^[`places`](Scaled::places) or its negative.
///
/// All but the digits stand in one word, so that a function returns the whole in two registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Scaled {
    /// The digits as one number.
    pub(crate) digits: u64,
    /// The number of digits behind the point in the lowest byte, one bit for the sign, and one that is always set.
    form: NonZeroU32,
}

impl Scaled {
    /// The bit of a number with a `-`.
    const NEGATIVE: u32 = 1 << 8;

    /// The bit that every number has.
    const ALWAYS: u32 = 1 << 9;

    /// The number with at most nineteen `places`.
    #[inline]
    fn new(is_negative: bool, digits: u64, places: u32) -> Option<Scaled> {
        let negative = if is_negative { Scaled::NEGATIVE } else { 0 };
        let form = NonZeroU32::new(places | Scaled::ALWAYS | negative)?;
        Some(Scaled { digits, form })
    }

    /// Whether there is a `-` before the digits, which zero can have too.
    #[inline]
    pub(crate) fn is_negative(self) -> bool {
        self.form.get() & Scaled::NEGATIVE != 0
    }

    /// The number of digits behind the point, which is at most nineteen.
    #[inline]
    pub(crate) fn places(self) -> u8 {
        let [places, ..] = self.form.get().to_le_bytes();
        places
    }
}

/// The decimal number that a text of up to nineteen digits writes, with an optional sign and at most one point. `None` for
/// every other text.
///
/// There is a digit on one side of the point at least. The number has no zeros at the end of those behind it.
#[inline]
pub(crate) fn decimal(text: &[u8]) -> Option<Scaled> {
    let (is_negative, unsigned) = split_sign(text);
    if unsigned.len() > 8 {
        return decimal_of_several_words(unsigned, is_negative);
    }
    if let Some(digits) = one_place(unsigned) {
        return Scaled::new(is_negative, digits.into(), 1);
    }
    decimal_of_word(last_in_word(unsigned), unsigned.len(), is_negative)
}

/// The digits of a number such as `4.5` or `36.6`, which has one or two digits before the point and one that is not zero behind
/// it. `None` says nothing about another text.
#[inline]
fn one_place(text: &[u8]) -> Option<u32> {
    let (before, last) = match text {
        [first, b'.', last] => (digit(*first)?, last),
        [first, second, b'.', last] => (10 * digit(*first)? + digit(*second)?, last),
        [..] => return None,
    };
    Some(10 * before + digit(*last).filter(|last| *last > 0)?)
}

/// The value of a digit.
#[inline]
fn digit(character: u8) -> Option<u32> {
    let value = u32::from(character).wrapping_sub(b'0'.into());
    (value <= 9).then_some(value)
}

/// The number that `length` bytes at the end of a word write, from which the character `0` was taken. The others are zeros.
#[inline]
pub(super) fn decimal_of_word(word: u64, length: usize, is_negative: bool) -> Option<Scaled> {
    let marks = others(word);
    if marks == 0 {
        return Scaled::new(is_negative, joined(word).into(), 0).filter(|_| length > 0);
    }
    let digits = without_point(word, marks)?;
    let places = marks.leading_zeros() / 8;
    // The last digit is in the highest byte.
    if digits >> 56 != 0 {
        return Scaled::new(is_negative, joined(digits).into(), places);
    }
    let zeros = (digits.leading_zeros() / 8).min(places);
    Scaled::new(is_negative, joined(digits << (8 * zeros)).into(), places - zeros).filter(|_| length > 1)
}

/// The number of a text of more than eight characters without its sign.
#[inline]
pub(super) fn decimal_of_several_words(text: &[u8], is_negative: bool) -> Option<Scaled> {
    let (first, others_behind) = text.split_first_chunk::<8>()?;
    let first = values(*first);
    let marks = others(first);
    if marks == 0 || others_behind.len() > 12 {
        return decimal_with_late_point(text, is_negative);
    }
    let mut digits = u64::from(joined(without_point(first, marks)?));
    let places = marks.leading_zeros() as usize / 8 + others_behind.len();
    let mut count = others_behind.len();
    if count > 8 {
        digits = 100_000_000 * digits + value(values(*others_behind.first_chunk::<8>()?))?;
        count -= 8;
    }
    // The last word has digits of the one before it in front of its own.
    let last = values(*text.last_chunk::<8>()?) & last_bytes(count);
    without_zeros(is_negative, digits * POWERS_OF_TEN.get(count)? + value(last)?, places)
}

/// A number with so many digits behind its point, without the zeros at their end.
#[inline]
fn without_zeros(is_negative: bool, mut digits: u64, mut places: usize) -> Option<Scaled> {
    while places > 0 && digits.is_multiple_of(10) {
        digits /= 10;
        places -= 1;
    }
    Scaled::new(is_negative, digits, places.try_into().ok()?)
}

/// The same for a text that starts with eight digits.
#[inline(never)]
fn decimal_with_late_point(text: &[u8], is_negative: bool) -> Option<Scaled> {
    // A point and nineteen digits.
    if text.len() > 20 {
        return None;
    }
    let digits_from = |place: usize| word_at(text, place).map(|word| (others(word).trailing_zeros() / 8) as usize);
    let mut point = 8 + digits_from(8)?;
    if point == 16 {
        point += digits_from(16)?;
    }
    if text.get(point) != Some(&b'.') {
        return Scaled::new(is_negative, number(text)?, 0);
    }
    let (count, places) = (text.len() - 1, text.len() - 1 - point);
    let first = values(*text.first_chunk::<8>()?);
    let digits = if count > 16 {
        let first = u64::from(joined(first << (8 * (24 - count))));
        let middle = value(word_without_point(text, text.len() - 8, places.saturating_sub(8))?)?;
        100_000_000 * first + middle
    } else if count > 8 {
        joined(first << (8 * (16 - count))).into()
    } else {
        return Scaled::new(is_negative, joined(first).into(), 0);
    };
    let last = value(word_without_point(text, text.len(), places)?)?;
    without_zeros(is_negative, 100_000_000 * digits + last, places)
}

/// The last eight digits of a text up to `end`, of which `places` or all are behind a point.
#[inline]
fn word_without_point(text: &[u8], end: usize, places: usize) -> Option<u64> {
    let word_before = |end: usize| Some(values(*text.get(..end)?.last_chunk::<8>()?));
    // The digits before the point are those of the word that ends one place before.
    let before = u64::MAX.checked_shr(8 * u32::try_from(places).ok()?).unwrap_or_default();
    Some((word_before(end)? & !before) | (word_before(end - 1)? & before))
}
