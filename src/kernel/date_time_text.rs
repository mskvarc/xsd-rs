//! The characters of a date and a time of day, made from the numbers of the fields.
#![expect(
    clippy::inline_always,
    reason = "a caller writes the fields that it has, and what depends on the others is gone when the function is a part of it"
)]

use crate::kernel::{
    digits::eight_digits,
    two_digits::{pairs, word},
    word_text::WordText,
};

impl<const ROOM: usize> WordText<'_, ROOM> {
    /// Adds the last four digits of a year, then a month and a day where there are any, each behind a hyphen. A `T` follows a day
    /// before a time.
    #[inline(always)]
    pub(crate) fn push_year(&mut self, last_four: u16, month: Option<u8>, day: Option<u8>, has_time: bool) {
        let numbers = u64::from(last_four / 100) | u64::from(last_four % 100) << 16 | u64::from(month.unwrap_or_default()) << 40;
        let length = match (month, day) {
            (None, _) => 4,
            (Some(_), None) => 7,
            (Some(_), Some(_)) => 8,
        };
        self.push(pairs(numbers, 0x0000_0F00_000F_000F) | word(b"0000-00-"), length);
        if let Some(day) = day {
            self.push(pairs(day.into(), 0x0F) | word(b"00T"), if has_time { 3 } else { 2 });
        }
    }

    /// Adds a month and a day behind the hyphens that stand for a year.
    #[inline(always)]
    pub(crate) fn push_month_and_day(&mut self, month: u8, day: u8) {
        let numbers = u64::from(month) << 16 | u64::from(day) << 40;
        self.push(pairs(numbers, 0x0000_0F00_000F_0000) | word(b"--00-00"), 7);
    }

    /// Adds a month behind the hyphens that stand for a year.
    #[inline(always)]
    pub(crate) fn push_month(&mut self, month: u8) {
        self.push(pairs(u64::from(month) << 16, 0x000F_0000) | word(b"--00"), 4);
    }

    /// Adds a day behind the hyphens that stand for a year and a month.
    #[inline(always)]
    pub(crate) fn push_day(&mut self, day: u8) {
        self.push(pairs(u64::from(day) << 24, 0x0F00_0000) | word(b"---00"), 5);
    }

    /// Adds the hour, the minute and the second, and the nanoseconds as a fraction where there are any.
    #[inline(always)]
    pub(crate) fn push_time(&mut self, hour: u8, minute: u8, second: u8, nanosecond: u32) {
        let numbers = u64::from(hour) | u64::from(minute) << 24 | u64::from(second) << 48;
        self.push(pairs(numbers, 0x000F_0000_0F00_000F) | word(b"00:00:00"), 8);
        if nanosecond != 0 {
            self.push_fraction(nanosecond);
        }
    }

    /// Adds a point with the digits of nanoseconds, which are not zero, up to the last one that is not zero.
    #[inline(always)]
    pub(crate) fn push_fraction(&mut self, nanosecond: u32) {
        // The digit before the first seven ones is a zero, whose place the point takes.
        let first = eight_digits(u64::from(nanosecond) / 100);
        let characters = first | word(b".0000000");
        match nanosecond % 100 {
            0 => self.push(characters, 8 - first.leading_zeros() as usize / 8),
            last => {
                self.push(characters, 8);
                self.push(pairs(last.into(), 0x0F) | word(b"00"), if last % 10 == 0 { 1 } else { 2 });
            }
        }
    }

    /// Adds an offset of these minutes, a `Z` for none, and otherwise the sign, the hours and the minutes.
    #[inline(always)]
    pub(crate) fn push_offset(&mut self, minutes: i16) {
        let sign = if minutes < 0 { b'-' } else { b'+' };
        let minutes = minutes.unsigned_abs();
        if minutes == 0 {
            self.push(b'Z'.into(), 1);
        } else {
            let numbers = u64::from(minutes / 60) << 8 | u64::from(minutes % 60) << 32;
            self.push(pairs(numbers, 0x000F_0000_0F00) | word(&[0, b'0', b'0', b':', b'0', b'0']) | u64::from(sign), 6);
        }
    }
}
