//! The fields of a date and a time of day as numbers.
//!
//! A text has the usual form when its year has four digits, its hour is at most 23, and a fraction of its second has one to nine
//! digits. It can end with an offset from UTC, which is `Z` or a sign with hours and minutes. A function answers `None` for
//! every other text.
//!
//! The fields before a fraction have fixed places, and the offset has one before the end. What lies between the two is the
//! fraction.
#![expect(
    clippy::inline_always,
    reason = "a caller drops the numbers that it does not need, and none of them goes through memory"
)]

use crate::kernel::{
    digits::{ZEROS, number_of},
    form::{Form, numbers, numbers_of_eight, numbers_of_halves},
    two_digits::{numbers_of, word},
};

/// The fields as numbers. One that a form does not have is 0.
///
/// The month is from 1 to 12 and the day from 1 to 31. Whether the month has the day is left open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Fields {
    /// The year.
    pub(crate) year: u16,
    /// The month.
    pub(crate) month: u8,
    /// The day of the month.
    pub(crate) day: u8,
    /// The hour, up to 23.
    pub(crate) hour: u8,
    /// The minute, up to 59.
    pub(crate) minute: u8,
    /// The whole second, up to 59.
    pub(crate) second: u8,
    /// The fraction of the second in nanoseconds.
    pub(crate) nanosecond: u32,
    /// The minutes of the offset, up to 99 hours and 59 minutes either way. `None` for a text without one.
    pub(crate) offset: Option<i16>,
    /// Whether the text has a zero that says nothing, which is one at the end of a fraction or an offset of zero minutes that is
    /// not `Z`.
    pub(crate) has_spare_zero: bool,
}

/// What follows the first three digits of the year in a `dateTime`. The day is one that some month has.
const MONTH_TO_SECOND: Form = Form {
    characters: *b"0-00-00T00:00:00",
    most: [9, 0, 9, 9, 0, 9, 9, 0, 9, 9, 0, 9, 9, 0, 9, 9],
    least: [0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    range: [255, 255, 11, 255, 255, 30, 255, 255, 23, 255, 255, 59, 255, 255, 59, 255],
};

/// The fields of `0000-00-00T00:00:00`, a fraction and an offset.
#[inline(always)]
pub(crate) fn date_and_time(text: &[u8]) -> Option<Fields> {
    let [[_, _, month, _, _, day, _, _], [hour, _, _, minute, _, _, second, _]] = numbers(text.get(3..)?.first_chunk()?, &MONTH_TO_SECOND)?;
    let year = year_of(at::<0, 4>(text)?)?;
    let (before_offset, offset, is_long_zero) = split_offset(text)?;
    Some(Fields {
        year,
        month: month + 1,
        day: day + 1,
        hour,
        minute,
        second,
        nanosecond: fraction::<19>(before_offset)?,
        offset,
        has_spare_zero: is_long_zero || ends_in_zero::<19>(before_offset),
    })
}

/// A time of day without its fraction.
const TIME: Form = Form {
    characters: *b"00:00:00\0\0\0\0\0\0\0\0",
    most: [9, 9, 0, 9, 9, 0, 9, 9, 0, 0, 0, 0, 0, 0, 0, 0],
    least: [0; 16],
    range: [23, 255, 255, 59, 255, 255, 59, 255, 255, 255, 255, 255, 255, 255, 255, 255],
};

/// The fields of `00:00:00`, a fraction and an offset.
#[inline(always)]
pub(crate) fn time(text: &[u8]) -> Option<Fields> {
    let [hour, _, _, minute, _, _, second, _] = numbers_of_eight(*text.first_chunk()?, &TIME)?;
    let (before_offset, offset, is_long_zero) = split_offset(text)?;
    Some(Fields {
        hour,
        minute,
        second,
        nanosecond: fraction::<8>(before_offset)?,
        offset,
        has_spare_zero: is_long_zero || ends_in_zero::<8>(before_offset),
        ..Fields::default()
    })
}

/// The first eight characters of a date, and behind them those from its third one on.
const DATE: Form = Form {
    characters: *b"0000-00-00-00-00",
    most: [9, 9, 9, 9, 0, 9, 9, 0, 9, 9, 0, 9, 9, 0, 9, 9],
    least: [0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0],
    range: [255, 255, 255, 255, 255, 11, 255, 255, 255, 255, 255, 255, 255, 255, 30, 255],
};

/// The fields of `0000-00-00` and an offset.
#[inline(always)]
pub(crate) fn date(text: &[u8]) -> Option<Fields> {
    let date = text.first_chunk::<10>()?;
    let [[century, _, year, _, _, month, _, _], [_, _, _, _, _, _, day, _]] = numbers_of_halves(*date.first_chunk()?, *date.last_chunk()?, &DATE)?;
    let fields = Fields {
        year: whole_year(century, year),
        month: month + 1,
        day: day + 1,
        ..Fields::default()
    };
    with_offset::<10>(fields, text)
}

/// The fields of `0000-00` and an offset.
#[inline(always)]
pub(crate) fn year_and_month(text: &[u8]) -> Option<Fields> {
    match numbers_of(at::<0, 7>(text)?, b"0000-00\0")? {
        [century, _, year, _, _, month @ 1..=12, ..] => {
            let fields = Fields {
                year: whole_year(century, year),
                month,
                ..Fields::default()
            };
            with_offset::<7>(fields, text)
        }
        [..] => None,
    }
}

/// The fields of `0000` and an offset.
#[inline(always)]
pub(crate) fn year(text: &[u8]) -> Option<Fields> {
    let fields = Fields {
        year: year_of(at::<0, 4>(text)?)?,
        ..Fields::default()
    };
    with_offset::<4>(fields, text)
}

/// The fields of `--00-00` and an offset.
#[inline(always)]
pub(crate) fn month_and_day(text: &[u8]) -> Option<Fields> {
    match numbers_of(at::<0, 7>(text)?, b"--00-00\0")? {
        [_, _, month @ 1..=12, _, _, day @ 1..=31, ..] => {
            let fields = Fields {
                month,
                day,
                ..Fields::default()
            };
            with_offset::<7>(fields, text)
        }
        [..] => None,
    }
}

/// The fields of `---00` and an offset.
#[inline(always)]
pub(crate) fn day(text: &[u8]) -> Option<Fields> {
    match numbers_of(at::<0, 5>(text)?, b"---00\0\0\0")? {
        [_, _, _, day @ 1..=31, ..] => {
            let fields = Fields { day, ..Fields::default() };
            with_offset::<5>(fields, text)
        }
        [..] => None,
    }
}

/// The fields of `--00` and an offset.
#[inline(always)]
pub(crate) fn month(text: &[u8]) -> Option<Fields> {
    match numbers_of(at::<0, 4>(text)?, b"--00\0\0\0\0")? {
        [_, _, month @ 1..=12, ..] => {
            let fields = Fields { month, ..Fields::default() };
            with_offset::<4>(fields, text)
        }
        [..] => None,
    }
}

/// The `N` characters at `PLACE` as a number whose lowest byte is the first one. `None` when the text ends before them.
#[inline(always)]
fn at<const PLACE: usize, const N: usize>(text: &[u8]) -> Option<u64> {
    text.get(PLACE..)?.first_chunk().map(word::<N>)
}

/// The last eight characters.
#[inline(always)]
fn at_end(text: &[u8]) -> Option<u64> {
    text.last_chunk().map(word::<8>)
}

/// The year that four digits write.
#[inline(always)]
fn year_of(text: u64) -> Option<u16> {
    let [century, _, year, ..] = numbers_of(text, b"0000\0\0\0\0")?;
    Some(whole_year(century, year))
}

/// The year of a century.
#[inline(always)]
fn whole_year(century: u8, year: u8) -> u16 {
    100 * u16::from(century) + u16::from(year)
}

/// The fields with the offset that follows the first `START` characters, which write these fields.
#[inline(always)]
fn with_offset<const START: usize>(fields: Fields, text: &[u8]) -> Option<Fields> {
    let (offset, has_spare_zero) = match text.get(START..)? {
        [] => (None, false),
        [b'Z'] => (Some(0), false),
        [sign @ (b'+' | b'-'), _, _, _, _, _] => {
            let minutes = minutes(*sign, at_end(text)?)?;
            (Some(minutes), minutes == 0)
        }
        [..] => return None,
    };
    Some(Fields {
        offset,
        has_spare_zero,
        ..fields
    })
}

/// The text before an offset, the minutes of the offset, and whether they are zero without being written as `Z`. The text has eight
/// characters or more.
///
/// A text that ends in no offset is returned whole. What follows its fields then decides whether it has the form.
#[inline(always)]
fn split_offset(text: &[u8]) -> Option<(&[u8], Option<i16>, bool)> {
    let end = at_end(text)?;
    let [_, _, sign, .., last] = end.to_le_bytes();
    if last == b'Z' {
        Some((text.split_last()?.1, Some(0), false))
    } else if matches!(sign, b'+' | b'-') {
        let minutes = minutes(sign, end)?;
        Some((text.split_last_chunk::<6>()?.0, Some(minutes), minutes == 0))
    } else {
        Some((text, None, false))
    }
}

/// The minutes of an offset with this sign, whose hours and minutes are the last five characters of `end`.
#[inline(always)]
fn minutes(sign: u8, end: u64) -> Option<i16> {
    let [hours, _, _, minutes @ 0..=59, ..] = numbers_of(end >> 24, b"00:00\0\0\0")? else {
        return None;
    };
    let minutes = 60 * i16::from(hours) + i16::from(minutes);
    Some(if sign == b'-' { -minutes } else { minutes })
}

/// The nanoseconds of the text from `START` on, which is empty or a point with one to nine digits.
#[inline(always)]
fn fraction<const START: usize>(text: &[u8]) -> Option<u32> {
    match text.len().checked_sub(START)? {
        0 => Some(0),
        length @ 2..=8 => {
            let characters = (at_end(text)? ^ ZEROS) >> (64 - 8 * length);
            // The point leaves a digit 0 before the others, and the zeros behind them are digits too.
            let digits = characters ^ u64::from(b'.' ^ b'0');
            let [0, ..] = digits.to_le_bytes() else {
                return None;
            };
            Some(100 * number_of(digits)?)
        }
        9 => Some(10 * eight_places(text.last_chunk()?)?),
        10 => {
            let (last, text) = text.split_last()?;
            let last = u32::from(last ^ b'0');
            (last <= 9).then_some(10 * eight_places(text.last_chunk()?)? + last)
        }
        _ => None,
    }
}

/// Whether a text with something from `START` on, which is a fraction, ends in a zero.
#[inline(always)]
fn ends_in_zero<const START: usize>(text: &[u8]) -> bool {
    text.len() > START && text.last() == Some(&b'0')
}

/// The number of the eight digits behind a point.
#[inline(always)]
fn eight_places([point, digits @ ..]: &[u8; 9]) -> Option<u32> {
    if *point == b'.' { number_of(word(digits) ^ ZEROS) } else { None }
}
