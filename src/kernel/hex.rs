//! Octets as hexadecimal digits, read and written.

use crate::kernel::{
    byte_class::{ByteClass, is_member},
    padding::{joined_ends, padded},
    target,
};
use alloc::{string::String, vec::Vec};
use core::mem::MaybeUninit;

/// The hexadecimal digits with letters of either case.
pub(crate) struct HexDigits;

impl ByteClass for HexDigits {
    const RANGES: &'static [(u8, u8)] = &[(b'0', b'9'), (b'A', b'F'), (b'a', b'f')];
}

/// The octets that pairs of hexadecimal digits write, with letters of either case. `None` when a digit is missing or a
/// character is none.
#[expect(unsafe_code, reason = "the memory of the vector is not set to zero before the octets are written")]
pub(crate) fn decode(text: &[u8]) -> Option<Vec<u8>> {
    let Some(first) = text.first() else {
        return Some(Vec::new());
    };
    // A fault at the start is found before anything else.
    if !is_member::<HexDigits>(*first) || !text.len().is_multiple_of(2) {
        return None;
    }
    let length = text.len() / 2;
    if length <= 32 {
        return decode_short(text, length);
    }
    let mut octets = Vec::with_capacity(length);
    if !target::hex::decode(text, octets.spare_capacity_mut().get_mut(..length)?) {
        return None;
    }
    // SAFETY: the kernel has written each of these octets when it says so, and the vector has room for them.
    unsafe { octets.set_len(length) };
    Some(octets)
}

/// The same for a text of up to 64 digits, with memory for the octets once they are known.
#[inline]
fn decode_short(text: &[u8], length: usize) -> Option<Vec<u8>> {
    // A text of twice the size of a piece takes the two pieces of that size, which cost less than larger ones.
    if text.len() > 32
        && let (Some(first), Some(last)) = (text.first_chunk::<32>(), text.last_chunk::<32>())
    {
        let [first, last] = target::hex::decode_two_pairs(first, last)?;
        return joined_ends(first, last, length);
    }
    if text.len() > 16
        && let (Some(first), Some(last)) = (text.first_chunk::<16>(), text.last_chunk::<16>())
    {
        let [first, last] = target::hex::decode_two(first, last)?;
        return joined_ends(first, last, length);
    }
    if let (Some(first), Some(last)) = (text.first_chunk::<8>(), text.last_chunk::<8>()) {
        let [first, last] = target::hex::decode_two_halves(*first, *last)?;
        return joined_ends(first, last, length);
    }
    // Digits of zero stand behind up to six others.
    let digits = padded(text).0 | u64::from_le_bytes([b'0'; 8]) << (8 * text.len());
    let [octets, _] = target::hex::decode_two_halves(digits.to_le_bytes(), [b'0'; 8])?;
    let mut memory = Vec::with_capacity(length);
    memory.extend(octets.into_iter().take(length));
    Some(memory)
}

/// Writes two upper-case digits for each octet behind a text.
#[expect(unsafe_code, reason = "the memory behind the text is not set to zero before the characters are written")]
pub(crate) fn append(octets: &[u8], text: &mut String) {
    let length = 2 * octets.len();
    text.reserve(length);
    // SAFETY: the characters that are added below are ASCII alone, and until then the text does not change.
    let characters = unsafe { text.as_mut_vec() };
    if let Some(place) = characters.spare_capacity_mut().get_mut(..length) {
        target::hex::encode(octets, place);
        let end = characters.len() + length;
        // SAFETY: the kernel has written each of these characters, and the vector has room for them.
        unsafe { characters.set_len(end) };
    }
}

/// Writes two upper-case digits for each octet to the start of the buffer. `None` when it is too short.
#[expect(unsafe_code, reason = "the buffer is not set to zero before the digits are written")]
pub(crate) fn encode<'b>(octets: &[u8], buffer: &'b mut [MaybeUninit<u8>]) -> Option<&'b str> {
    if buffer.len() < 2 * octets.len() {
        return None;
    }
    target::hex::encode(octets, buffer);
    let place = buffer.get(..2 * octets.len())?;
    // SAFETY: the kernel has written each of these characters.
    let text = unsafe { place.assume_init_ref() };
    // SAFETY: the kernel writes digits and letters of ASCII alone.
    Some(unsafe { str::from_utf8_unchecked(text) })
}

/// The digits of the canonical representation.
pub(super) const DIGITS: &[u8; 16] = b"0123456789ABCDEF";

/// Writes one octet after the other, as a kernel does it for many at once.
pub(super) fn encode_octets(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    let digit = |half: u8| DIGITS.get(usize::from(half)).copied().unwrap_or_default();
    for (octet, [first, second]) in octets.iter().zip(text.as_chunks_mut::<2>().0) {
        first.write(digit(octet >> 4));
        second.write(digit(octet & 15));
    }
}
