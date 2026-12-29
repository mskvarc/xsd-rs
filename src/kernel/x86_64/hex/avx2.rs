//! Hexadecimal digits with AVX2.

use crate::kernel::{
    hex::DIGITS,
    parts::halves_of,
    x86_64::load::{load, load_32, marks_32, store_32},
};
use core::{
    arch::x86_64::{
        __m256i,
        _mm256_add_epi8,
        _mm256_adds_epu8,
        _mm256_and_si256,
        _mm256_broadcastsi128_si256,
        _mm256_maddubs_epi16,
        _mm256_min_epu8,
        _mm256_or_si256,
        _mm256_packus_epi16,
        _mm256_permute2x128_si256,
        _mm256_permute4x64_epi64,
        _mm256_set1_epi8,
        _mm256_set1_epi16,
        _mm256_setzero_si256,
        _mm256_shuffle_epi8,
        _mm256_srli_epi16,
        _mm256_sub_epi8,
        _mm256_subs_epu8,
        _mm256_unpackhi_epi8,
        _mm256_unpacklo_epi8,
    },
    mem::MaybeUninit,
};

/// Reads 64 digits or more. `octets` has half the length of `text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) fn decode(text: &[u8], octets: &mut [MaybeUninit<u8>]) -> bool {
    let mut seen = _mm256_setzero_si256();
    for (block, place) in text.as_chunks().0.iter().zip(octets.as_chunks_mut().0) {
        seen = _mm256_or_si256(seen, decode_block(block, place));
    }
    // The last block overlaps the ones before.
    if !text.len().is_multiple_of(64) {
        let (Some(last), Some(place)) = (text.last_chunk(), octets.last_chunk_mut()) else {
            return false;
        };
        seen = _mm256_or_si256(seen, decode_block(last, place));
    }
    are_values(seen)
}

/// Reads 64 digits and gives the bits of all their values.
#[inline]
#[target_feature(enable = "avx2")]
fn decode_block(text: &[u8; 64], octets: &mut [MaybeUninit<u8>; 32]) -> __m256i {
    let (first, second) = halves_of(text);
    let (a, b) = (values(load_32(first)), values(load_32(second)));
    // Each two values are a number of 16 bits, 16 times the first one and the second one.
    let weights = _mm256_set1_epi16(0x0110);
    let packed = _mm256_packus_epi16(_mm256_maddubs_epi16(a, weights), _mm256_maddubs_epi16(b, weights));
    // The packing works in halves of a vector, so the quarters come out as 0, 2, 1, 3.
    store_32(octets, _mm256_permute4x64_epi64::<0b11_01_10_00>(packed));
    _mm256_or_si256(a, b)
}

/// The value of each digit, and a number of 16 or more for each other character.
#[inline]
#[target_feature(enable = "avx2")]
fn values(characters: __m256i) -> __m256i {
    // The digits end at 255 and stay the largest ones when all come down by 6. So only they end up below 16.
    let from_the_end = _mm256_add_epi8(characters, _mm256_set1_epi8((u8::MAX - b'9').cast_signed()));
    let digits = _mm256_sub_epi8(_mm256_subs_epu8(from_the_end, _mm256_set1_epi8(6)), _mm256_set1_epi8(0xF0_u8.cast_signed()));
    // Without the bit 0x20 a letter is a capital one, and a sum beyond 255 stays there.
    let capitals = _mm256_and_si256(characters, _mm256_set1_epi8(0xDF_u8.cast_signed()));
    let letters = _mm256_adds_epu8(_mm256_sub_epi8(capitals, _mm256_set1_epi8(b'A'.cast_signed())), _mm256_set1_epi8(10));
    _mm256_min_epu8(digits, letters)
}

/// Whether all of these are values of digits, and also of the values that they were joined from.
#[inline]
#[target_feature(enable = "avx2")]
fn are_values(values: __m256i) -> bool {
    marks_32(_mm256_adds_epu8(values, _mm256_set1_epi8(0x70))) == 0
}

/// Writes the digits of 32 octets or more to the start of `text`, which has twice the length of `octets` or more.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) fn encode(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    let (Some(last), Some(text)) = (octets.last_chunk::<32>(), text.get_mut(..2 * octets.len())) else {
        return;
    };
    let ((pairs, rest), (places, places_of_rest)) = (octets.as_chunks::<64>(), text.as_chunks_mut::<128>());
    for (pair, place) in pairs.iter().zip(places) {
        if let ([first, second], [low, high]) = (pair.as_chunks().0, place.as_chunks_mut().0) {
            write_digits(load_32(first), low);
            write_digits(load_32(second), high);
        }
    }
    if let (Some(block), Some(place)) = (rest.first_chunk(), places_of_rest.first_chunk_mut()) {
        write_digits(load_32(block), place);
    }
    if let Some(place) = text.last_chunk_mut::<64>() {
        write_digits(load_32(last), place);
    }
}

/// Writes the digits of 32 octets.
#[inline]
#[target_feature(enable = "avx2")]
fn write_digits(octets: __m256i, text: &mut [MaybeUninit<u8>; 64]) {
    let (table, mask) = (_mm256_broadcastsi128_si256(load(DIGITS)), _mm256_set1_epi8(15));
    let first = _mm256_shuffle_epi8(table, _mm256_and_si256(_mm256_srli_epi16::<4>(octets), mask));
    let second = _mm256_shuffle_epi8(table, _mm256_and_si256(octets, mask));
    // The digits interleave in halves of a vector, so the lower halves of both results come first.
    let (low, high) = (_mm256_unpacklo_epi8(first, second), _mm256_unpackhi_epi8(first, second));
    if let [start, end] = text.as_chunks_mut::<32>().0 {
        store_32(start, _mm256_permute2x128_si256::<0x20>(low, high));
        store_32(end, _mm256_permute2x128_si256::<0x31>(low, high));
    }
}
