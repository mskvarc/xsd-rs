//! The canonical texts of floating-point numbers.

use crate::kernel::{
    ascii::{Room, Written, append_written},
    digits::{SIXTEEN_ZEROS, eight_digits, sixteen_digits},
};
use alloc::string::String;

/// The characters that a text is written into, those behind it included.
const ROOM: usize = 32;

/// 10^15, the first number of sixteen digits.
const SIXTEEN_DIGITS: u64 = 1_000_000_000_000_000;

/// The number (`digits` + `last_digit` / 10) * 10^`exponent`, or its negative.
///
/// Its canonical text has one digit before the point, one or more behind it, and an exponent, such as `-1.25E2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Scientific {
    /// Whether the number is below zero.
    pub(crate) is_negative: bool,
    /// Fifteen or sixteen digits, which can end in zeros.
    pub(crate) digits: u64,
    /// The digit behind them.
    pub(crate) last_digit: u64,
    /// The power of ten that the last of the sixteen digits counts. The one that the first digit counts has at most three digits.
    pub(crate) exponent: i32,
}

impl Scientific {
    /// The canonical text.
    #[inline]
    pub(crate) fn text(self) -> ScientificText {
        ScientificText(Written::new(|room| self.write(room)))
    }

    /// Appends the canonical text to another one.
    #[inline]
    pub(crate) fn append_to(self, text: &mut String) {
        append_written(text, |room| self.write(room));
    }

    /// Writes the canonical text and returns its length, which is at most 24.
    #[inline]
    fn write(self, mut room: Room<'_, ROOM>) -> usize {
        debug_assert!(
            (SIXTEEN_DIGITS / 10..10 * SIXTEEN_DIGITS).contains(&self.digits),
            "{} has not fifteen or sixteen digits",
            self.digits
        );
        let start = usize::from(self.is_negative);
        // A number of fifteen digits has a zero before them.
        let zeros = usize::from(self.digits < SIXTEEN_DIGITS);
        let block = sixteen_digits(self.digits);
        let characters = block | SIXTEEN_ZEROS;
        room.put_two(0, b'-', b'0');
        // The digits stand one place behind their own, up to the first one. That one moves down, and the point takes its place.
        room.put_block(start + 1 - zeros, characters);
        let [first, second, ..] = characters.to_le_bytes();
        room.put_two(start, if zeros == 0 { first } else { second }, b'.');
        let (end, end_length) = exponent_characters(self.exponent + 15 - i32::from(zeros == 1));
        room.put_two(start + 17 - zeros, b'0' | (self.last_digit & 0x0F) as u8, b'0');
        // The number of digits behind the first one, without the zeros at their end. One of them is always written.
        let count = if self.last_digit == 0 {
            (15 - zeros).saturating_sub(block.leading_zeros() as usize / 8).max(1)
        } else {
            16 - zeros
        };
        room.put_word(start + 2 + count, end);
        start + 2 + count + end_length
    }
}

/// The canonical text of a [`Scientific`].
pub(crate) struct ScientificText(
    /// The characters.
    Written<ROOM>,
);

impl ScientificText {
    /// The characters.
    #[inline]
    pub(crate) fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

/// The characters of an exponent of at most three digits with the `E` before it, the first one in the lowest byte, and their
/// number.
#[inline]
fn exponent_characters(power: i32) -> (u64, usize) {
    let magnitude = u64::from(power.unsigned_abs());
    let (digits, count) = if magnitude < 10 {
        (magnitude | u64::from(b'0'), 1)
    } else {
        let digits = eight_digits(magnitude);
        let zeros = digits.trailing_zeros() & !7;
        ((digits | u64::from_le_bytes([b'0'; 8])) >> zeros, 8 - zeros as usize / 8)
    };
    if power < 0 {
        (digits << 16 | u64::from(u16::from_le_bytes(*b"E-")), count + 2)
    } else {
        (digits << 8 | u64::from(b'E'), count + 1)
    }
}
