//! The numbers of a duration, such as `P1Y2M3DT4H5M6.7S`.
//!
//! A text has the usual form when none of its numbers has more than eight digits, those with zeros at the start included, and its
//! second has at most nine digits behind the point. Every other text is refused. Whether a text has the usual
//! form never depends on the size of a number, so its size makes no text of the same length slower.
#![expect(
    clippy::inline_always,
    reason = "a caller drops the numbers that it does not need, and none of them goes through memory"
)]

use crate::kernel::{digits::number_of, padding::padded};
use core::slice;

/// What a duration writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Duration {
    /// Whether it starts with a `-`.
    pub(crate) is_negative: bool,
    /// The months, those of the years included.
    pub(crate) months: u64,
    /// The whole seconds, those of the days, the hours and the minutes included.
    pub(crate) seconds: u64,
    /// The digits behind the point of the seconds as one number, without zeros at the end.
    pub(crate) fraction: u32,
    /// The number of these digits.
    pub(crate) places: u8,
    /// Whether each number stands as the shortest text says it, without zeros at its start or at the end of a fraction, and is
    /// not zero and below one of the next larger unit. `false` is also the answer for some texts that are so.
    pub(crate) is_shortest: bool,
}

/// What a designator says about the number before it.
#[derive(Clone, Copy)]
struct Unit {
    /// The place among the designators, from 1. It is 0 for a character that is none.
    rank: u8,
    /// The months of one.
    months: u8,
    /// The number of them in one of the next larger unit, or 0 where there is none that a text would write.
    end: u16,
    /// The seconds of one.
    seconds: u32,
}

/// The rank of the `D`, which is the last one before a `T`.
const DAY: u8 = 3;

/// The rank of the `S`, which is the last one.
const SECOND: u8 = 6;

/// The first and the last rank of the designators of years and months.
pub(crate) const YEAR_TO_MONTH: (u8, u8) = (1, 2);

/// The first and the last rank of the designators from the day to the second.
pub(crate) const DAY_TO_SECOND: (u8, u8) = (DAY, SECOND);

/// The first and the last rank of all designators.
pub(crate) const YEAR_TO_SECOND: (u8, u8) = (1, SECOND);

/// The units before the `T` and those behind it, each at the last five bits of its designator.
static UNITS: [[Unit; 32]; 2] = [
    units(&[(b'Y', unit(1, 12, 0, 0)), (b'M', unit(2, 1, 12, 0)), (b'D', unit(3, 0, 0, 86_400))]),
    units(&[(b'H', unit(4, 0, 24, 3600)), (b'M', unit(5, 0, 60, 60)), (b'S', unit(SECOND, 0, 60, 1))]),
];

/// The unit with these parts.
const fn unit(rank: u8, months: u8, end: u16, seconds: u32) -> Unit {
    Unit { rank, months, end, seconds }
}

/// The table with these units.
const fn units(mut known: &[(u8, Unit)]) -> [Unit; 32] {
    let mut table = [unit(0, 0, 0, 0); 32];
    while let [(designator, unit), others @ ..] = known {
        if let Some(place) = table.as_mut_slice().split_at_mut((*designator & 31) as usize).1.first_mut() {
            *place = *unit;
        }
        known = others;
    }
    table
}

/// The numbers of a text whose designators have ranks from the first to the last one of `designators`.
#[inline(always)]
pub(crate) fn duration(text: &[u8], designators: (u8, u8)) -> Option<Duration> {
    parts::<()>(text, designators).ok()
}

/// The byte at which a text stops to be a duration, for a text that [`duration`] refuses. `None` when the text can be one all the
/// same, in another form.
#[cold]
pub(crate) fn fault(text: &[u8], designators: (u8, u8)) -> Option<usize> {
    parts::<Option<usize>>(text, designators).err().flatten()
}

/// What a refusal keeps of the byte at fault.
trait Refusal {
    /// The refusal at the byte that `position` finds. It is `None` where the text can be a duration in another form.
    fn at(position: impl FnOnce() -> Option<usize>) -> Self;
}

/// Nobody asks for the byte, so nothing looks for it, and the reading of a valid text has no trace of that work.
impl Refusal for () {
    #[inline(always)]
    fn at(_: impl FnOnce() -> Option<usize>) {}
}

impl Refusal for Option<usize> {
    #[inline(always)]
    fn at(position: impl FnOnce() -> Option<usize>) -> Option<usize> {
        position()
    }
}

/// The numbers of a text, or its refusal.
///
/// Each turn of the loop reads one number with its designator. It has no branch on whether there is a `T` before the number,
/// whether it has one digit or two, and which designator it has, because all of this differs from text to text.
#[inline(always)]
fn parts<R: Refusal>(text: &[u8], (first, last): (u8, u8)) -> Result<Duration, R> {
    let is_negative = text.first() == Some(&b'-');
    let Some((b'P', mut rest)) = text.get(usize::from(is_negative)..).and_then(<[u8]>::split_first) else {
        return Err(R::at(|| Some(is_negative.into())));
    };
    let other_form = || R::at(|| None);
    let mut duration = Duration {
        is_negative,
        months: 0,
        seconds: 0,
        fraction: 0,
        places: 0,
        is_shortest: true,
    };
    let (mut rank, mut is_time) = (first - 1, false);
    loop {
        let part = rest;
        let starts_time = part.first() == Some(&b'T');
        let is_second_start = starts_time & is_time;
        is_time |= starts_time;
        // The refusal at the first byte that no duration goes on with, when `rest` starts with the one that does not fit this part.
        let refused = |rest: &[u8]| {
            R::at(|| {
                let left = if starts_time && (is_second_start || last <= DAY) {
                    part.len()
                } else if rank < last.min(if is_time { SECOND } else { DAY }) {
                    rest.len()
                } else {
                    // No designator is left, so not even the number of the part can stand there.
                    part.len() - usize::from(starts_time)
                };
                Some(text.len() - left)
            })
        };
        let Some(number_and_more @ [tens, units, ..]) = part.get(usize::from(starts_time)..) else {
            // At most one byte is left, and behind a digit the designator is missing.
            return Err(refused(match part.last() {
                Some(byte) if part.len() > usize::from(starts_time) && !byte.is_ascii_digit() => slice::from_ref(byte),
                Some(_) | None => &[],
            }));
        };
        let (tens, units) = (tens.wrapping_sub(b'0'), units.wrapping_sub(b'0'));
        if tens > 9 || is_second_start {
            return Err(refused(number_and_more));
        }
        let has_two = units <= 9;
        let mut number = u32::from(if has_two { 10 * tens + units } else { tens });
        rest = number_and_more.get(1 + usize::from(has_two)..).ok_or_else(other_form)?;
        let mut designator = *rest.first().ok_or_else(|| refused(rest))?;
        if designator < b'A' {
            (number, rest) = more_digits(number, rest).ok_or_else(other_form)?;
            // Where the point can stand, what follows it decides.
            let wrong_fraction = |rest: &[u8]| {
                if is_time && rank < SECOND && last == SECOND {
                    R::at(|| fault_of_fraction(rest).map(|left| text.len() - left))
                } else {
                    refused(rest)
                }
            };
            if let [b'.', fraction @ .., b'S'] = rest {
                (duration.fraction, duration.places) = places(fraction).ok_or_else(|| wrong_fraction(rest))?;
                duration.seconds += u64::from(number);
                let is_zero_alone = number == 0 && !has_two;
                duration.is_shortest &= usize::from(duration.places) == fraction.len() && (is_zero_alone || tens > 0 && number < 60);
                // The number of seconds comes last, and once.
                return if is_time && rank < SECOND && last == SECOND {
                    Ok(duration)
                } else {
                    Err(wrong_fraction(rest))
                };
            }
            designator = *rest.first().ok_or_else(|| refused(rest))?;
            if designator == b'.' {
                return Err(wrong_fraction(rest));
            }
        }
        let units = UNITS.get(usize::from(is_time)).ok_or_else(other_form)?;
        let unit = units.get(usize::from(designator & 31)).ok_or_else(other_form)?;
        if unit.rank <= rank || unit.rank > last || designator >> 5 != b'A' >> 5 {
            return Err(refused(rest));
        }
        rank = unit.rank;
        duration.months += u64::from(number) * u64::from(unit.months);
        duration.seconds += u64::from(number) * u64::from(unit.seconds);
        // Without a limit the largest number stands for it.
        duration.is_shortest &= tens > 0 && number.wrapping_sub(1) < u32::from(unit.end).wrapping_sub(1);
        rest = rest.get(1..).ok_or_else(other_form)?;
        if rest.is_empty() {
            return Ok(duration);
        }
    }
}

/// The number of bytes that are left where the fraction at the start of this text and the `S` behind it stop to be those of a second.
/// `None` when nothing is wrong with them.
#[cold]
fn fault_of_fraction(text: &[u8]) -> Option<usize> {
    let digits = text.iter().skip(1).take_while(|byte| byte.is_ascii_digit()).count();
    match text.get(1 + digits..)? {
        [b'S'] if digits > 0 => None,
        // Nothing follows the seconds.
        [b'S', more @ ..] if digits > 0 => Some(more.len()),
        rest => Some(rest.len()),
    }
}

/// The number with up to six digits at the start of the text behind its own two, and what follows them. `None` for more.
#[inline]
fn more_digits(mut number: u32, mut text: &[u8]) -> Option<(u32, &[u8])> {
    let mut room = 6;
    while let [digit @ b'0'..=b'9', rest @ ..] = text {
        if room == 0 {
            return None;
        }
        room -= 1;
        number = 10 * number + u32::from(digit - b'0');
        text = rest;
    }
    Some((number, text))
}

/// The number that one to nine digits write without the zeros at their end, and how many are left. `None` for every other text.
#[inline]
fn places(fraction: &[u8]) -> Option<(u32, u8)> {
    let (eight, ninth) = match fraction {
        [eight @ .., ninth] if fraction.len() == 9 => (eight, ninth ^ b'0'),
        _ => (fraction, 0),
    };
    if !(1..=8).contains(&eight.len()) || ninth > 9 {
        return None;
    }
    // The zero bytes behind the characters stay zeros.
    let digits = (padded(eight).0 ^ u64::from_le_bytes([b'0'; 8])) & (u64::MAX >> (64 - 8 * eight.len()));
    if ninth > 0 {
        return Some((10 * number_of(digits)? + u32::from(ninth), 9));
    }
    let zeros = (digits.leading_zeros() / 8).min(7);
    let number = number_of(digits << (8 * zeros))?;
    Some((number, if number == 0 { 0 } else { ((8 - zeros) & 0x0F) as u8 }))
}
