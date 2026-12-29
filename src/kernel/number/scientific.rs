//! Decimal numbers of up to nineteen digits with an exponent.

use crate::kernel::{
    digits::{joined, others, values},
    number::{
        scaled::{decimal_of_several_words, decimal_of_word},
        split_sign,
        word::{POINT, last_bytes, last_in_word, last_other, without_point},
    },
};
use core::num::NonZeroI32;

/// A number as a text writes it, which is `digits` * 10^[`exponent`](Number::exponent) or its negative.
///
/// All but the digits stand in one word, so that a function returns the whole in two registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Number {
    /// The digits as one number.
    pub(crate) digits: u64,
    /// The exponent, one bit that is always set, and one for the sign.
    form: NonZeroI32,
}

impl Number {
    /// The bit of a number with a `-`.
    const NEGATIVE: i32 = 1;

    /// The bit that every number has.
    const ALWAYS: i32 = 2;

    /// The number of bits below the exponent.
    const SHIFT: u32 = 2;

    /// The number with these digits. `exponent` has less than 29 bits.
    #[inline]
    fn new(is_negative: bool, digits: u64, exponent: i32) -> Option<Number> {
        let negative = if is_negative { Number::NEGATIVE } else { 0 };
        let form = NonZeroI32::new(exponent << Number::SHIFT | Number::ALWAYS | negative)?;
        Some(Number { digits, form })
    }

    /// Whether there is a `-` before the digits, which zero can have too.
    #[inline]
    pub(crate) fn is_negative(self) -> bool {
        self.form.get() & Number::NEGATIVE != 0
    }

    /// The power of ten that the last digit counts.
    #[inline]
    pub(crate) fn exponent(self) -> i32 {
        self.form.get() >> Number::SHIFT
    }

    /// The number with its exponent changed by so much.
    #[inline]
    fn times_power_of_ten(self, exponent: i32) -> Option<Number> {
        let form = NonZeroI32::new(self.form.get() + (exponent << Number::SHIFT))?;
        Some(Number { form, ..self })
    }
}

/// The decimal number and the exponent of a text that has a number as [`decimal`] reads it and then perhaps an `E` or an `e`
/// with one to six digits, which can have a sign. `None` for every other text.
///
/// The digits can end in zeros behind a point.
#[inline(always)]
#[expect(clippy::inline_always, reason = "as a call it makes the reader of a number save its registers")]
pub(crate) fn scientific(text: &[u8]) -> Option<Number> {
    let (is_negative, unsigned) = split_sign(text);
    if unsigned.len() > 8 {
        return scientific_of_several_words(unsigned, is_negative);
    }
    let word = last_in_word(unsigned);
    let (marks, length) = (others(word), unsigned.len());
    if marks == 0 || last_other(word, marks) == POINT {
        return number_of_word(word, marks, length, is_negative);
    }
    let Exponent { exponent, characters } = exponent(word, marks)?;
    let shift = 8 * characters;
    let length = length.checked_sub(characters as usize)?;
    // The zeros behind the characters that move out make the rest a word like that of a shorter text.
    let mantissa = word.checked_shl(shift)?;
    number_of_word(mantissa, marks << shift, length, is_negative)?.times_power_of_ten(exponent)
}

/// The number of a word as for [`decimal_of_word`], with its `marks`. It can end in zeros behind the point.
#[inline]
fn number_of_word(word: u64, marks: u64, length: usize, is_negative: bool) -> Option<Number> {
    if marks == 0 {
        return Number::new(is_negative, joined(word).into(), 0).filter(|_| length > 0);
    }
    let places = (marks.leading_zeros() / 8).cast_signed();
    Number::new(is_negative, joined(without_point(word, marks)?).into(), -places).filter(|_| length > 1)
}

/// The same for a text of more than eight characters without its sign.
#[inline]
fn scientific_of_several_words(text: &[u8], is_negative: bool) -> Option<Number> {
    let word = values(*text.last_chunk::<8>()?);
    let marks = others(word);
    let (mantissa, exponent) = if marks == 0 || last_other(word, marks) == POINT {
        (text, 0)
    } else {
        let Exponent { exponent, characters } = exponent(word, marks)?;
        (text.get(..text.len() - characters as usize)?, exponent)
    };
    let number = if mantissa.len() > 8 {
        decimal_of_several_words(mantissa, is_negative)?
    } else {
        decimal_of_word(last_in_word(mantissa), mantissa.len(), is_negative)?
    };
    Number::new(is_negative, number.digits, exponent - i32::from(number.places()))
}

/// The exponent at the end of a text.
pub(in crate::kernel) struct Exponent {
    /// The number with its sign.
    exponent: i32,
    /// The number of its characters with those of the sign and of the letter.
    pub(in crate::kernel) characters: u32,
}

/// The exponent at the end of a word, for `marks` that are not zero. `None` for another end, and for more than six digits.
#[inline]
pub(in crate::kernel) fn exponent(word: u64, marks: u64) -> Option<Exponent> {
    /// The letter `E` with the character `0` taken from it. The bit that is set too is the one in which `e` differs.
    const LETTER: u64 = (b'E' ^ b'0') as u64 | 0x20;
    let count = marks.leading_zeros() / 8;
    let last = last_other(word, marks);
    let is_negative = last == u64::from(b'-' ^ b'0');
    let has_sign = is_negative || last == u64::from(b'+' ^ b'0');
    let letter = if has_sign { (word << ((8 * count + 8) & 63)) >> 56 } else { last };
    if letter | 0x20 != LETTER || !(1..=6).contains(&count) {
        return None;
    }
    let magnitude = if count == 1 {
        word >> 56
    } else {
        joined(word & last_bytes(count as usize)).into()
    };
    let magnitude = i32::try_from(magnitude).ok()?;
    Some(Exponent {
        exponent: if is_negative { -magnitude } else { magnitude },
        characters: count + 1 + u32::from(has_sign),
    })
}
