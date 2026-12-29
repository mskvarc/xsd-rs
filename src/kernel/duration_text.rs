//! The characters of a duration, made from its numbers.
#![expect(
    clippy::inline_always,
    reason = "a caller writes the numbers that it has, and what depends on the others is gone when the function is a part of it"
)]

use crate::kernel::{
    digits::eight_digits,
    two_digits::{pairs, word},
    word_text::WordText,
};

/// The seconds of a day.
const DAY: u32 = 86_400;

/// The same for a number of seconds that needs up to 128 bits.
const DAY_OF_LARGE: u128 = 86_400;

/// The first number with more than eight digits.
const NINE_DIGITS: u128 = 100_000_000;

impl<const ROOM: usize> WordText<'_, ROOM> {
    /// Adds the canonical text of a duration that is not zero. Its years and its days have at most four digits each, which is
    /// true for fewer than 120,000 months and 864,000,000 seconds. The nanoseconds are fewer than those of a second.
    ///
    /// Each part takes the same steps whether it is there or not. A part that is not there adds no character.
    #[inline(always)]
    pub(crate) fn push_duration(&mut self, is_negative: bool, months: u32, seconds: u32, nanosecond: u32) {
        self.push_sign(is_negative);
        self.push_part(months / 12, b'Y');
        self.push_part(months % 12, b'M');
        self.push_part(seconds / DAY, b'D');
        self.push_part_of_day(seconds % DAY, nanosecond);
    }

    /// Adds the canonical text of a duration of any size that is not zero. It has at most 80 characters. The nanoseconds are fewer
    /// than those of a second.
    pub(crate) fn push_large_duration(&mut self, is_negative: bool, months: u64, seconds: u128, nanosecond: u32) {
        self.push_sign(is_negative);
        self.push_large_part((months / 12).into(), b'Y');
        self.push_part((months % 12) as u32, b'M');
        self.push_large_part(seconds / DAY_OF_LARGE, b'D');
        self.push_part_of_day((seconds % DAY_OF_LARGE) as u32, nanosecond);
    }

    /// Adds the sign and the `P`.
    #[inline(always)]
    fn push_sign(&mut self, is_negative: bool) {
        self.push(if is_negative { word(b"-P") } else { word(b"P") }, if is_negative { 2 } else { 1 });
    }

    /// Adds the part of a day, or nothing when it is zero.
    #[inline(always)]
    fn push_part_of_day(&mut self, time: u32, nanosecond: u32) {
        self.push(b'T'.into(), usize::from(time != 0 || nanosecond != 0));
        self.push_part(time / 3600, b'H');
        self.push_part(time / 60 % 60, b'M');
        if nanosecond == 0 {
            self.push_part(time % 60, b'S');
        } else {
            let (digits, length) = digits_of(time % 60);
            self.push(digits, length);
            self.push_fraction(nanosecond);
            self.push(b'S'.into(), 1);
        }
    }

    /// Adds a number below 10,000 with its designator, or nothing for a zero.
    #[inline(always)]
    fn push_part(&mut self, number: u32, designator: u8) {
        let (digits, length) = digits_of(number);
        let part = digits | u64::from(designator) << (8 * length);
        self.push(part, if number == 0 { 0 } else { length + 1 });
    }

    /// Adds a number of any size with its designator, or nothing for a zero.
    fn push_large_part(&mut self, number: u128, designator: u8) {
        if number > 0 {
            self.push_number(number);
            self.push(designator.into(), 1);
        }
    }

    /// Adds the digits of a number that is not zero. Eight digits are made at once, so a number takes at most five rounds.
    fn push_number(&mut self, number: u128) {
        let digits = eight_digits((number % NINE_DIGITS) as u64);
        let characters = digits | word(b"00000000");
        if number < NINE_DIGITS {
            let zeros = digits.trailing_zeros() / 8;
            self.push(characters >> (8 * zeros), 8 - zeros as usize);
        } else {
            self.push_number(number / NINE_DIGITS);
            self.push(characters, 8);
        }
    }
}

/// The digits of a number below 10,000 without zeros before them, and how many there are, which is one for a zero.
#[inline(always)]
fn digits_of(number: u32) -> (u64, usize) {
    let digits = pairs(u64::from(number / 100) | u64::from(number % 100) << 16, 0x000F_000F);
    // The last digit stays even if it is a zero.
    let zeros = (digits | 1 << 24).trailing_zeros() / 8;
    ((digits | word(b"0000")) >> (8 * zeros), 4 - zeros as usize)
}
