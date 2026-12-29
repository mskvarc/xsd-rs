//! A word of eight characters, and the places in it that are no digits.

use crate::kernel::digits::{ZEROS, number_of, values};

/// The values of up to eight digits at the end of a word, whose lowest bytes are zeros in place of those that do not exist.
#[inline]
pub(in crate::kernel) fn last_in_word(text: &[u8]) -> u64 {
    // The number of bits that no character has. A word of eight characters is not moved.
    let missing = 8 * (text.len().wrapping_neg() & 7);
    if let (Some(first), Some(last)) = (text.first_chunk::<4>(), text.last_chunk::<4>()) {
        // Both halves have the same bytes where they overlap.
        let value = |characters: [u8; 4]| u64::from(u32::from_le_bytes(characters) ^ 0x3030_3030);
        return value(*first) << missing | value(*last) << 32;
    }
    let last = text.last().map_or(0, |last| u64::from(*last ^ b'0') << 56);
    match text.first_chunk::<2>() {
        Some(first) => u64::from(u16::from_le_bytes(*first) ^ 0x3030) << missing | last,
        None => last,
    }
}

/// The number of eight digits, whose values are the bytes, as [`number_of`] gives it.
#[inline]
pub(super) fn value(digits: u64) -> Option<u64> {
    number_of(digits).map(u64::from)
}

/// The last character of a word that is no digit, for `marks` that are not zero. It is in the lowest byte behind the shift, and
/// the character `0` was taken from it.
#[inline]
pub(in crate::kernel) const fn last_other(word: u64, marks: u64) -> u64 {
    (word << (marks.leading_zeros() & 0b11_1000)) >> 56
}

/// Whether the only character of a word that is no digit is a point, for `marks` that are not zero.
#[inline]
pub(in crate::kernel) const fn is_point(word: u64, marks: u64) -> bool {
    marks & marks.wrapping_sub(1) == 0 && last_other(word, marks) == POINT
}

/// The digits of a word without the point between them, whose high bit is the only one of `marks`. They stand at the end of
/// the word. `None` for another character than a point and for several marks.
#[inline]
pub(super) fn without_point(word: u64, marks: u64) -> Option<u64> {
    // The bytes below the point move up by one and take its place.
    let behind = !(u64::MAX >> (marks.leading_zeros() & 0b11_1000));
    is_point(word, marks).then_some((word & behind) | ((word << 8) & !behind))
}

/// The point with the character `0` taken from it.
pub(in crate::kernel) const POINT: u64 = (b'.' ^ b'0') as u64;

/// The eight characters of a text from `place` on, with the character `0` taken from each. A byte behind the end is no digit.
/// `None` for a text of fewer than eight characters.
#[inline]
pub(super) fn word_at(text: &[u8], place: usize) -> Option<u64> {
    if let Some(block) = text.get(place..).and_then(<[u8]>::first_chunk::<8>) {
        return Some(values(*block));
    }
    // The last characters move down over those before the place, and zeros follow them.
    let missing = place.min(text.len()) + 8 - text.len();
    let last = u64::from_le_bytes(*text.last_chunk::<8>()?);
    Some(last.checked_shr(8 * u32::try_from(missing).ok()?).unwrap_or_default() ^ ZEROS)
}

/// The bits of the last `count` bytes of a word, of which there are one to eight.
#[inline]
pub(super) const fn last_bytes(count: usize) -> u64 {
    // In one step the shift by all bytes would be one by none.
    !(u64::MAX >> 1 >> (8 * count - 1))
}
