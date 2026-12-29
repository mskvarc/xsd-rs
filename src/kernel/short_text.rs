//! Texts of up to sixteen ASCII characters that are made in registers.

use crate::kernel::{
    ascii::Ascii,
    digits::{SIXTEEN_ZEROS, sixteen_digits},
};
use alloc::string::String;

/// 10^14. The numbers below it have at most fourteen digits, which leave room for a point and a sign.
pub(crate) const FOURTEEN_DIGITS_END: u64 = 100_000_000_000_000;

/// The most digits after the point for which sixteen characters also have room for the point, a digit before it and a
/// sign.
pub(crate) const MOST_FRACTION_DIGITS: u8 = 13;

/// A text of at most sixteen ASCII characters.
pub(crate) struct ShortText {
    /// The characters with others behind them.
    characters: Ascii<16>,
    /// The number of characters.
    length: usize,
}

impl ShortText {
    /// The characters.
    #[inline]
    pub(crate) fn as_str(&self) -> &str {
        self.characters.start(self.length)
    }

    /// Appends the characters to another text.
    #[inline]
    pub(crate) fn append_to(&self, text: &mut String) {
        self.characters.append_start(self.length, text);
    }

    /// The canonical text of an integer below [`FOURTEEN_DIGITS_END`], or of its negative.
    #[inline]
    pub(crate) fn of_integer(is_negative: bool, integer: u64) -> ShortText {
        let digits = sixteen_digits(integer);
        // The last digit is written even if it is a zero.
        let zeros = (digits | 1 << 120).trailing_zeros() / 8;
        ShortText::of_number(is_negative, digits | SIXTEEN_ZEROS, zeros)
    }

    /// The canonical text of `unscaled` / 10^`scale`, or of its negative, for an `unscaled` below [`FOURTEEN_DIGITS_END`] and a
    /// `scale` from 1 to [`MOST_FRACTION_DIGITS`].
    #[inline]
    pub(crate) fn of_decimal(is_negative: bool, unscaled: u64, scale: u8) -> ShortText {
        let digits = sixteen_digits(unscaled);
        // The digits before the point move down by one character, and the point takes the place that they leave.
        let point = 8 * (15 - u32::from(scale));
        let fraction = digits & (!0 << point) << 8;
        let integer = (digits ^ fraction) >> 8;
        let zeros = (integer | 1 << (point - 8)).trailing_zeros() / 8;
        let characters = (integer | fraction | SIXTEEN_ZEROS) ^ u128::from(b'0' ^ b'.') << point;
        ShortText::of_number(is_negative, characters, zeros)
    }

    /// The text of the characters behind `zeros` ones that are a `0`, with a `-` for the last of these when the number is below
    /// zero.
    #[inline]
    fn of_number(is_negative: bool, characters: u128, zeros: u32) -> ShortText {
        let skipped = zeros - u32::from(is_negative);
        let sign = if is_negative { b'0' ^ b'-' } else { 0 };
        ShortText {
            characters: Ascii::of_block(characters >> (8 * skipped) ^ u128::from(sign)),
            length: 16 - skipped as usize,
        }
    }
}
