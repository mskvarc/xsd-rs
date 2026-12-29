//! The canonical representations (XSD 1.1 Part 2 section E.3.6).
//!
//! A text is made of words of eight characters. Two digits of each number are found for all numbers of a word at once.

use crate::{
    canonical_text::pad,
    kernel::{
        digits::eight_digits,
        two_digits::word,
        word_text::{self, WordText, written},
    },
    temporal::{
        TimezoneOffset,
        model::{Properties, TimeOfDay},
    },
};
use alloc::string::String;
use core::fmt;

impl Properties {
    /// Whether the literal that writes these properties and this offset is the canonical representation of its value.
    ///
    /// The grammar leaves few other spellings. They are a fraction that ends in a zero, `24:00:00`, an offset of zero that is
    /// not `Z`, and the year `-0000`.
    #[inline]
    pub(super) fn is_canonical(self, literal: &str, timezone_offset: impl Into<Option<TimezoneOffset>>) -> bool {
        let literal = literal.as_bytes();
        let has_no_other_year = !literal.starts_with(b"-") || self.year != Some(0);
        let before_offset = match (timezone_offset.into(), literal) {
            (None, literal) | (Some(TimezoneOffset::UTC), [literal @ .., b'Z']) => literal,
            (Some(TimezoneOffset::UTC), _) => return false,
            (Some(_), [literal @ .., _, _, _, _, _, _]) => literal,
            (Some(_), _) => return false,
        };
        let is_time_canonical = self.time.is_none_or(|time| match (time.nanosecond, before_offset) {
            // The seconds end the text, or a point with zeros stands behind them.
            (0, [.., before_second, _, _]) => time.hour < 24 && *before_second == b':',
            (_, [.., last]) => *last != b'0',
            (_, []) => false,
        });
        has_no_other_year && is_time_canonical
    }
}

/// The room for the text of a date and a time, which has at most 42 characters.
const ROOM: usize = 48;

/// Adds the canonical representation of the value that has the properties and the offset that `value` returns.
///
/// The forms of the nine datatypes are cut out of one, `yearFrag-monthFrag-dayFragThourFrag:minuteFrag:secondFrag`. An absent
/// year leaves a hyphen in its place and an absent month nothing, so `---15` is the day alone.
///
/// It takes a closure, because each datatype then has a function of its own, in which the properties that it lacks are gone.
#[inline]
fn push(text: &mut WordText<'_, ROOM>, value: impl FnOnce() -> (Properties, Option<TimezoneOffset>)) {
    let (properties, timezone_offset) = value();
    match (properties.year, properties.month, properties.day) {
        (Some(year), month, day) => {
            let last_four = match u16::try_from(year) {
                Ok(year @ 0..=9999) => year,
                _ => push_first_digits(text, year),
            };
            text.push_year(last_four, month, day, properties.time.is_some());
        }
        (None, Some(month), Some(day)) => text.push_month_and_day(month, day),
        (None, Some(month), None) => text.push_month(month),
        (None, None, Some(day)) => text.push_day(day),
        (None, None, None) => {}
    }
    if let Some(TimeOfDay {
        hour,
        minute,
        second,
        nanosecond,
    }) = properties.time
    {
        text.push_time(hour, minute, second, nanosecond);
    }
    if let Some(offset) = timezone_offset {
        text.push_offset(offset.minutes());
    }
}

/// Adds what stands before the last four digits of a year below 0 or beyond 9999, and returns these four.
#[cold]
fn push_first_digits(text: &mut WordText<'_, ROOM>, year: i64) -> u16 {
    if year < 0 {
        text.push(b'-'.into(), 1);
    }
    let year = year.unsigned_abs();
    // A year that fits an `i32` has six more digits at most.
    let first = eight_digits(year / 10_000);
    let zeros = first.trailing_zeros() / 8;
    if zeros < 8 {
        text.push((first | word(b"00000000")) >> (8 * zeros), 8 - zeros as usize);
    }
    (year % 10_000) as u16
}

/// Writes the canonical representation of the value that has the properties and the offset that `value` returns.
#[inline]
pub(super) fn write(f: &mut fmt::Formatter<'_>, value: impl FnOnce() -> (Properties, Option<TimezoneOffset>)) -> fmt::Result {
    pad(f, written(|text| push(text, value)).as_str())
}

/// Appends the canonical representation of the value that has the properties and the offset that `value` returns.
#[inline]
pub(super) fn append(text: &mut String, value: impl FnOnce() -> (Properties, Option<TimezoneOffset>)) {
    word_text::append(text, |text| push(text, value));
}

/// Writes `Z` for UTC, and otherwise the sign, the hours and the minutes, as in `+05:30`. A width and a fill apply, and
/// a precision has no effect.
impl fmt::Display for TimezoneOffset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        pad(f, written::<8>(|text| text.push_offset(self.minutes())).as_str())
    }
}

#[cfg(test)]
mod tests;
