//! The canonical texts of numbers of more digits than sixteen characters hold.

use crate::kernel::digits::{SIXTEEN_ZEROS, eight_digits, sixteen_digits};
use core::str;

/// The number of characters that there is room for. A number of 128 bits has at most 39 digits, and a point and a sign besides.
const ROOM: usize = 48;

/// 10^16, the first number of more than sixteen digits.
const BLOCK_END: u64 = 10_u64.pow(16);

/// The same number for a division of 128 bits.
const LONG_BLOCK_END: u128 = 10_u128.pow(16);

/// The most digits after the point for which there is room before them for a sign and a digit, with the point itself.
const MOST_PLACES: usize = ROOM - 3;

/// The canonical text of a number of up to 39 digits.
pub(crate) struct LongText {
    /// The characters at the end of the array, all of them ASCII, with a `0` in each place before them.
    characters: [u8; ROOM],
    /// The index of the first one.
    start: usize,
}

impl LongText {
    /// The text of `unscaled` / 10^`scale`, or of its negative. A `scale` above 45, which no small decimal has, counts as 45.
    #[inline(never)]
    pub(crate) fn new(is_negative: bool, unscaled: u128, scale: u8) -> LongText {
        // The digits in three blocks, of which the last one has the last sixteen. A division of 128 bits takes many
        // instructions, so a number of 64 bits goes without it.
        let blocks = if let Ok(short) = u64::try_from(unscaled) {
            [0, u128::from(eight_digits(short / BLOCK_END)) << 64, sixteen_digits(short % BLOCK_END)]
        } else {
            let digits = |number: u128| sixteen_digits((number % LONG_BLOCK_END) as u64);
            let above = unscaled / LONG_BLOCK_END;
            [digits(above / LONG_BLOCK_END), digits(above), digits(unscaled)]
        };
        let zeros = |digits: u128| digits.trailing_zeros() as usize / 8;
        let first = match blocks {
            [0, 0, low] => 32 + zeros(low),
            [0, middle, _] => 16 + zeros(middle),
            [high, ..] => zeros(high),
        };
        let mut characters = [b'0'; ROOM];
        for (place, digits) in characters.as_chunks_mut().0.iter_mut().zip(blocks) {
            *place = (digits | SIXTEEN_ZEROS).to_le_bytes();
        }
        // A digit stands before the point even if it is a zero.
        let places = usize::from(scale).min(MOST_PLACES);
        let last = ROOM - 1 - places;
        let mut start = first.min(last);
        if places > 0 {
            // The digits before the point move down by one character, and the point takes the place that they leave.
            characters.copy_within(start..=last, start - 1);
            start -= 1;
            if let Some(place) = characters.get_mut(last) {
                *place = b'.';
            }
        }
        if is_negative {
            start -= 1;
            if let Some(place) = characters.get_mut(start) {
                *place = b'-';
            }
        }
        LongText { characters, start }
    }

    /// The characters.
    #[inline]
    pub(crate) fn as_str(&self) -> &str {
        let text = self.characters.get(self.start..).unwrap_or(&self.characters);
        // SAFETY: `new` is the only place that writes the characters. Whatever number it is given, each of the three blocks is made
        // of a remainder below 10^16, or of the quotient of a `u64` by it, which is below 2,000. The digits of such a number are
        // bytes of at most 9, and with a `0` over them they are ASCII. What it writes besides is a point and a `-`. So any part of
        // the characters is UTF-8.
        #[expect(unsafe_code, reason = "the check of a text that is made here costs a third of making it")]
        unsafe {
            str::from_utf8_unchecked(text)
        }
    }
}
