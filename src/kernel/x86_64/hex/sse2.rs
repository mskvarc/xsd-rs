//! Hexadecimal digits with SSE2.

use crate::kernel::{
    hex::encode_octets,
    parts::{halves_of, write_ends},
    x86_64::load::{bytes_of, load, load_eight, load_halves, load_padded, marks, store},
};
use core::{
    arch::x86_64::{
        __m128i,
        _mm_add_epi8,
        _mm_adds_epu8,
        _mm_and_si128,
        _mm_cmpgt_epi8,
        _mm_cvtsi128_si64,
        _mm_min_epu8,
        _mm_or_si128,
        _mm_packus_epi16,
        _mm_set1_epi8,
        _mm_set1_epi16,
        _mm_setzero_si128,
        _mm_slli_epi16,
        _mm_srli_epi16,
        _mm_sub_epi8,
        _mm_subs_epu8,
        _mm_unpackhi_epi8,
        _mm_unpackhi_epi64,
        _mm_unpacklo_epi8,
    },
    mem::MaybeUninit,
};

/// Reads 32 digits or more. `octets` has half the length of `text`.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn decode(text: &[u8], octets: &mut [MaybeUninit<u8>]) -> bool {
    let mut seen = _mm_setzero_si128();
    for (block, place) in text.as_chunks().0.iter().zip(octets.as_chunks_mut().0) {
        seen = _mm_or_si128(seen, decode_block(block, place));
    }
    // The last block overlaps the ones before.
    if !text.len().is_multiple_of(32) {
        let (Some(last), Some(place)) = (text.last_chunk(), octets.last_chunk_mut()) else {
            return false;
        };
        seen = _mm_or_si128(seen, decode_block(last, place));
    }
    are_values(seen)
}

/// The octets of two pairs of blocks of digits.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn two_pairs(first: &[u8; 32], second: &[u8; 32]) -> Option<[[u8; 16]; 2]> {
    let ((first, seen), (second, also_seen)) = (octets_of(first), octets_of(second));
    are_values(_mm_or_si128(seen, also_seen)).then(|| [bytes_of(first), bytes_of(second)])
}

/// The octets of two blocks of digits.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn two_blocks(first: &[u8; 16], second: &[u8; 16]) -> Option<[[u8; 8]; 2]> {
    let (first, second) = (values(load(first)), values(load(second)));
    if !are_values(_mm_or_si128(first, second)) {
        return None;
    }
    let octets = joined(first, second);
    let (low, high) = (_mm_cvtsi128_si64(octets), _mm_cvtsi128_si64(_mm_unpackhi_epi64(octets, octets)));
    Some([low, high].map(i64::to_le_bytes))
}

/// The octets of the digits in two halves of a block.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn two_halves(first: [u8; 8], second: [u8; 8]) -> Option<[[u8; 4]; 2]> {
    let values = values(load_halves(first, second));
    if !are_values(values) {
        return None;
    }
    let octets = _mm_cvtsi128_si64(joined(values, values)).to_le_bytes();
    let (halves, _) = octets.as_chunks::<4>();
    halves.first_chunk::<2>().copied()
}

/// Reads 32 digits and gives the bits of all their values.
#[inline]
#[target_feature(enable = "sse2")]
fn decode_block(text: &[u8; 32], octets: &mut [MaybeUninit<u8>; 16]) -> __m128i {
    let (joined, seen) = octets_of(text);
    store(octets, joined);
    seen
}

/// The octets of 32 digits, and the bits of all their values.
#[inline]
#[target_feature(enable = "sse2")]
fn octets_of(text: &[u8; 32]) -> (__m128i, __m128i) {
    let (first, second) = halves_of(text);
    let (a, b) = (values(load(first)), values(load(second)));
    (joined(a, b), _mm_or_si128(a, b))
}

/// The value of each digit, and a number of 16 or more for each other character.
#[inline]
#[target_feature(enable = "sse2")]
fn values(characters: __m128i) -> __m128i {
    // The digits end at 255 and stay the largest ones when all come down by 6. So only they end up below 16.
    let from_the_end = _mm_add_epi8(characters, _mm_set1_epi8((u8::MAX - b'9').cast_signed()));
    let digits = _mm_sub_epi8(_mm_subs_epu8(from_the_end, _mm_set1_epi8(6)), _mm_set1_epi8(0xF0_u8.cast_signed()));
    // Without the bit 0x20 a letter is a capital one, and a sum beyond 255 stays there.
    let capitals = _mm_and_si128(characters, _mm_set1_epi8(0xDF_u8.cast_signed()));
    let letters = _mm_adds_epu8(_mm_sub_epi8(capitals, _mm_set1_epi8(b'A'.cast_signed())), _mm_set1_epi8(10));
    _mm_min_epu8(digits, letters)
}

/// Whether all of these are values of digits, and also of the values that they were joined from.
#[inline]
#[target_feature(enable = "sse2")]
fn are_values(values: __m128i) -> bool {
    marks(_mm_adds_epu8(values, _mm_set1_epi8(0x70))) == 0
}

/// The octets of two vectors of values.
#[inline]
#[target_feature(enable = "sse2")]
fn joined(a: __m128i, b: __m128i) -> __m128i {
    _mm_packus_epi16(in_16_bits(a), in_16_bits(b))
}

/// The octet of each two values, in 16 bits.
#[inline]
#[target_feature(enable = "sse2")]
fn in_16_bits(values: __m128i) -> __m128i {
    // The first digit is in the low byte. It goes up by four bits, and the second one comes down beside it.
    let both = _mm_or_si128(_mm_slli_epi16::<4>(values), _mm_srli_epi16::<8>(values));
    _mm_and_si128(both, _mm_set1_epi16(0xFF))
}

/// Writes the digits to the start of `text`, which has twice the length of `octets` or more.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn encode(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    if let (Some(last), Some(text)) = (octets.last_chunk::<16>(), text.get_mut(..2 * octets.len())) {
        for (block, place) in octets.as_chunks::<16>().0.iter().zip(text.as_chunks_mut::<32>().0) {
            write_digits(load(block), place);
        }
        if let Some(place) = text.last_chunk_mut::<32>() {
            write_digits(load(last), place);
        }
    } else if let Some(place) = text.first_chunk_mut() {
        write_digits(load_padded(octets), place);
    } else {
        encode_short(octets, text);
    }
}

/// The same for fewer than 16 octets. The first and the last ones are all of them.
#[inline]
#[target_feature(enable = "sse2")]
fn encode_short(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    let Some(text) = text.get_mut(..2 * octets.len()) else {
        return;
    };
    if let (Some(first), Some(last)) = (octets.first_chunk::<8>(), octets.last_chunk::<8>()) {
        let (start, end) = digits_of(load_halves(*first, *last));
        if let Some(place) = text.first_chunk_mut::<16>() {
            store(place, start);
        }
        if let Some(place) = text.last_chunk_mut::<16>() {
            store(place, end);
        }
    } else if let (Some(first), Some(last)) = (octets.first_chunk::<4>(), octets.last_chunk::<4>()) {
        let octets = u64::from(u32::from_le_bytes(*first)) | u64::from(u32::from_le_bytes(*last)) << 32;
        write_ends(bytes_of(digits_of(load_eight(octets.to_le_bytes())).0), text);
    } else {
        encode_octets(octets, text);
    }
}

/// Writes the digits of 16 octets.
#[inline]
#[target_feature(enable = "sse2")]
fn write_digits(octets: __m128i, text: &mut [MaybeUninit<u8>; 32]) {
    let (start, end) = digits_of(octets);
    if let [low, high] = text.as_chunks_mut::<16>().0 {
        store(low, start);
        store(high, end);
    }
}

/// The digits of the first eight octets and those of the last eight.
#[inline]
#[target_feature(enable = "sse2")]
fn digits_of(octets: __m128i) -> (__m128i, __m128i) {
    let mask = _mm_set1_epi8(15);
    let (first, second) = (_mm_and_si128(_mm_srli_epi16::<4>(octets), mask), _mm_and_si128(octets, mask));
    (digits(_mm_unpacklo_epi8(first, second)), digits(_mm_unpackhi_epi8(first, second)))
}

/// The digit of each value.
#[inline]
#[target_feature(enable = "sse2")]
fn digits(values: __m128i) -> __m128i {
    // The letters stand seven places behind the digits.
    let gap = _mm_and_si128(_mm_cmpgt_epi8(values, _mm_set1_epi8(9)), _mm_set1_epi8(7));
    _mm_add_epi8(_mm_add_epi8(values, _mm_set1_epi8(0x30)), gap)
}
