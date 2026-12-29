//! Octets as characters of Base64, read and written.

use crate::kernel::target;
use alloc::string::String;
use core::mem::MaybeUninit;

/// The number of characters for so many octets.
const fn length_of(octets: usize) -> usize {
    octets.div_ceil(3) * 4
}

/// Writes octets as Base64 with padding behind a text.
#[expect(unsafe_code, reason = "the memory behind the text is not set to zero before the characters are written")]
pub(crate) fn append(octets: &[u8], text: &mut String) {
    let length = length_of(octets.len());
    text.reserve(length);
    // SAFETY: the characters that are added below are ASCII alone, and until then the text does not change.
    let characters = unsafe { text.as_mut_vec() };
    if let Some(place) = characters.spare_capacity_mut().get_mut(..length) {
        target::base64::encode(octets, place);
        let end = characters.len() + length;
        // SAFETY: the kernel has written each of these characters, and the vector has room for them.
        unsafe { characters.set_len(end) };
    }
}

/// Writes octets as Base64 with padding to the start of the buffer. `None` when it is too short.
#[expect(unsafe_code, reason = "the buffer is not set to zero before the characters are written")]
pub(crate) fn encode<'b>(octets: &[u8], buffer: &'b mut [MaybeUninit<u8>]) -> Option<&'b str> {
    let length = length_of(octets.len());
    if buffer.len() < length {
        return None;
    }
    target::base64::encode(octets, buffer);
    // SAFETY: the kernel has written each of these characters.
    let text = unsafe { buffer.get(..length)?.assume_init_ref() };
    // SAFETY: the kernel writes characters of ASCII alone.
    Some(unsafe { str::from_utf8_unchecked(text) })
}

/// The characters for the numbers from 0 to 63 (RFC 3548 section 3).
pub(super) const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Writes one group after the other, as a kernel does it for many at once.
pub(super) fn encode_groups(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    for (group, place) in octets.chunks(3).zip(text.as_chunks_mut::<4>().0) {
        place.write_copy_of_slice(&encode_group(group));
    }
}

/// The characters of one to three octets.
fn encode_group(group: &[u8]) -> [u8; 4] {
    let octet = |place: usize| group.get(place).copied().unwrap_or_default();
    let bits = u32::from_be_bytes([0, octet(0), octet(1), octet(2)]);
    let character = |place: usize, shift: u32| {
        if place > group.len() {
            b'='
        } else {
            ALPHABET.get((bits >> shift & 63) as usize).copied().unwrap_or_default()
        }
    };
    [character(0, 18), character(1, 12), character(2, 6), character(3, 0)]
}
