//! Hexadecimal digits, 32 characters at a time.

use crate::kernel::{
    hex::{DIGITS, encode_octets},
    neon::load::{bytes_of, load, load_eight, load_halves, load_padded, load_table, marks, store},
    parts::{halves_of, write_ends},
};
use core::{
    arch::aarch64::{
        uint8x16_t,
        uint8x16x4_t,
        vandq_u8,
        vceqzq_u8,
        vdupq_n_u8,
        vgetq_lane_u32,
        vgetq_lane_u64,
        vminq_u8,
        vqtbl1q_u8,
        vqtbl4q_u8,
        vreinterpretq_u32_u8,
        vreinterpretq_u64_u8,
        vshrq_n_u8,
        vsliq_n_u8,
        vsubq_u8,
        vuzp1q_u8,
        vuzp2q_u8,
        vzip1q_u8,
        vzip2q_u8,
    },
    mem::MaybeUninit,
};

/// What the [portable form](crate::kernel::portable::hex::decode) promises.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn decode(text: &[u8], octets: &mut [MaybeUninit<u8>]) -> bool {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    text.len() == 2 * octets.len() && unsafe { decode_with_neon(text, octets) }
}

/// What the [portable form](crate::kernel::portable::hex::decode_two_pairs) promises.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn decode_two_pairs(first: &[u8; 32], second: &[u8; 32]) -> Option<[[u8; 16]; 2]> {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    unsafe { two_pairs(first, second) }
}

/// What the [portable form](crate::kernel::portable::hex::decode_two) promises.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn decode_two(first: &[u8; 16], second: &[u8; 16]) -> Option<[[u8; 8]; 2]> {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    unsafe { two_blocks(first, second) }
}

/// What the [portable form](crate::kernel::portable::hex::decode_two_halves) promises.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn decode_two_halves(first: [u8; 8], second: [u8; 8]) -> Option<[[u8; 4]; 2]> {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    unsafe { two_halves(first, second) }
}

/// What the [portable form](crate::kernel::portable::hex::encode) promises.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn encode(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    unsafe { encode_with_neon(octets, text) }
}

/// The value of each digit from `0` on with the bit 0x10, and 0 for each character that is none.
static VALUES: [u8; 64] = {
    let mut values = [0; 64];
    let mut rest = values.as_mut_slice();
    let mut character = b'0';
    while let [first, others @ ..] = rest {
        *first = match character {
            b'0'..=b'9' => 0x10 | (character - b'0'),
            b'A'..=b'F' => 0x10 | (character - b'A' + 10),
            b'a'..=b'f' => 0x10 | (character - b'a' + 10),
            _ => 0,
        };
        character += 1;
        rest = others;
    }
    values
};

/// The value of each digit with the bit 0x10, and 0 for each other character. An index beyond the table gives 0.
#[inline]
#[target_feature(enable = "neon")]
fn values(table: uint8x16x4_t, characters: uint8x16_t) -> uint8x16_t {
    vqtbl4q_u8(table, vsubq_u8(characters, vdupq_n_u8(b'0')))
}

/// The octets of two vectors of values.
#[inline]
#[target_feature(enable = "neon")]
fn joined(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
    // The insertion takes the four low bits of the second digit, and shifts the bit 0x10 of the first one out.
    vsliq_n_u8::<4>(vuzp2q_u8(a, b), vuzp1q_u8(a, b))
}

/// Reads 32 digits or more with the feature that it needs.
#[inline]
#[target_feature(enable = "neon")]
fn decode_with_neon(text: &[u8], octets: &mut [MaybeUninit<u8>]) -> bool {
    let (table, mut smallest) = (load_table(&VALUES), vdupq_n_u8(u8::MAX));
    let ((fours, rest), (places, places_of_rest)) = (text.as_chunks::<64>(), octets.as_chunks_mut::<32>());
    for (four, place) in fours.iter().zip(places) {
        if let ([first, second], [start, end]) = (four.as_chunks().0, place.as_chunks_mut().0) {
            smallest = vminq_u8(smallest, vminq_u8(decode_block(table, first, start), decode_block(table, second, end)));
        }
    }
    if let (Some(block), Some(place)) = (rest.first_chunk(), places_of_rest.first_chunk_mut()) {
        smallest = vminq_u8(smallest, decode_block(table, block, place));
    }
    // The last block overlaps the ones before.
    if !text.len().is_multiple_of(32) {
        let (Some(last), Some(place)) = (text.last_chunk(), octets.last_chunk_mut()) else {
            return false;
        };
        smallest = vminq_u8(smallest, decode_block(table, last, place));
    }
    marks(vceqzq_u8(smallest)) == 0
}

/// The octets of two pairs of blocks of digits.
#[inline]
#[target_feature(enable = "neon")]
fn two_pairs(first: &[u8; 32], second: &[u8; 32]) -> Option<[[u8; 16]; 2]> {
    let table = load_table(&VALUES);
    let ((first, smallest), (second, also_smallest)) = (octets_of(table, first), octets_of(table, second));
    (marks(vceqzq_u8(vminq_u8(smallest, also_smallest))) == 0).then(|| [bytes_of(first), bytes_of(second)])
}

/// The octets of two blocks of digits.
#[inline]
#[target_feature(enable = "neon")]
fn two_blocks(first: &[u8; 16], second: &[u8; 16]) -> Option<[[u8; 8]; 2]> {
    let table = load_table(&VALUES);
    let (first, second) = (values(table, load(first)), values(table, load(second)));
    if marks(vceqzq_u8(vminq_u8(first, second))) != 0 {
        return None;
    }
    let octets = vreinterpretq_u64_u8(joined(first, second));
    Some([vgetq_lane_u64::<0>(octets), vgetq_lane_u64::<1>(octets)].map(u64::to_le_bytes))
}

/// The octets of the digits in two halves of a block.
#[inline]
#[target_feature(enable = "neon")]
fn two_halves(first: [u8; 8], second: [u8; 8]) -> Option<[[u8; 4]; 2]> {
    let values = values(load_table(&VALUES), load_halves(first, second));
    if marks(vceqzq_u8(values)) != 0 {
        return None;
    }
    let octets = vreinterpretq_u32_u8(joined(values, values));
    Some([vgetq_lane_u32::<0>(octets), vgetq_lane_u32::<1>(octets)].map(u32::to_le_bytes))
}

/// Reads 32 digits and gives the smaller value of each two places, which is 0 for a character that is no digit.
#[inline]
#[target_feature(enable = "neon")]
fn decode_block(table: uint8x16x4_t, text: &[u8; 32], octets: &mut [MaybeUninit<u8>; 16]) -> uint8x16_t {
    let (joined, smallest) = octets_of(table, text);
    store(octets, joined);
    smallest
}

/// The octets of 32 digits, and the smaller value of each two places.
#[inline]
#[target_feature(enable = "neon")]
fn octets_of(table: uint8x16x4_t, text: &[u8; 32]) -> (uint8x16_t, uint8x16_t) {
    let (first, second) = halves_of(text);
    let (a, b) = (values(table, load(first)), values(table, load(second)));
    (joined(a, b), vminq_u8(a, b))
}

/// Writes the digits with the feature that it needs.
#[inline]
#[target_feature(enable = "neon")]
fn encode_with_neon(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    let table = load(DIGITS);
    if let (Some(last), Some(text)) = (octets.last_chunk::<16>(), text.get_mut(..2 * octets.len())) {
        let ((fours, rest), (places, places_of_rest)) = (octets.as_chunks::<64>(), text.as_chunks_mut::<128>());
        for (four, place) in fours.iter().zip(places) {
            for (block, place) in four.as_chunks().0.iter().zip(place.as_chunks_mut().0) {
                write_digits(table, load(block), place);
            }
        }
        for (block, place) in rest.as_chunks().0.iter().zip(places_of_rest.as_chunks_mut().0) {
            write_digits(table, load(block), place);
        }
        if let Some(place) = text.last_chunk_mut::<32>() {
            write_digits(table, load(last), place);
        }
    } else if let Some(place) = text.first_chunk_mut() {
        write_digits(table, load_padded(octets), place);
    } else {
        encode_short(table, octets, text);
    }
}

/// The same for fewer than 16 octets. The first and the last ones are all of them.
#[inline]
#[target_feature(enable = "neon")]
fn encode_short(table: uint8x16_t, octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    let Some(text) = text.get_mut(..2 * octets.len()) else {
        return;
    };
    if let (Some(first), Some(last)) = (octets.first_chunk::<8>(), octets.last_chunk::<8>()) {
        let (start, end) = digits(table, load_halves(*first, *last));
        if let Some(place) = text.first_chunk_mut::<16>() {
            store(place, start);
        }
        if let Some(place) = text.last_chunk_mut::<16>() {
            store(place, end);
        }
    } else if let (Some(first), Some(last)) = (octets.first_chunk::<4>(), octets.last_chunk::<4>()) {
        let octets = u64::from(u32::from_le_bytes(*first)) | u64::from(u32::from_le_bytes(*last)) << 32;
        write_ends(bytes_of(digits(table, load_eight(octets.to_le_bytes())).0), text);
    } else {
        encode_octets(octets, text);
    }
}

/// Writes the digits of 16 octets.
#[inline]
#[target_feature(enable = "neon")]
fn write_digits(table: uint8x16_t, octets: uint8x16_t, text: &mut [MaybeUninit<u8>; 32]) {
    let (start, end) = digits(table, octets);
    if let [low, high] = text.as_chunks_mut::<16>().0 {
        store(low, start);
        store(high, end);
    }
}

/// The digits of the first eight octets and those of the last eight.
#[inline]
#[target_feature(enable = "neon")]
fn digits(table: uint8x16_t, octets: uint8x16_t) -> (uint8x16_t, uint8x16_t) {
    let first = vqtbl1q_u8(table, vshrq_n_u8::<4>(octets));
    let second = vqtbl1q_u8(table, vandq_u8(octets, vdupq_n_u8(15)));
    (vzip1q_u8(first, second), vzip2q_u8(first, second))
}
