//! Base64 with AVX2.

use crate::kernel::x86_64::{
    base64::ssse3::{self, TO_CHARACTER},
    load::{load, load_32, store_32},
};
use core::{
    arch::x86_64::{
        __m256i,
        _mm256_add_epi8,
        _mm256_and_si256,
        _mm256_broadcastsi128_si256,
        _mm256_cmpgt_epi8,
        _mm256_mulhi_epu16,
        _mm256_mullo_epi16,
        _mm256_or_si256,
        _mm256_set_m128i,
        _mm256_set1_epi8,
        _mm256_set1_epi32,
        _mm256_shuffle_epi8,
        _mm256_subs_epu8,
    },
    mem::MaybeUninit,
};

/// Writes the characters. `text` has room for them or more.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) fn encode(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    let (fours, rest) = octets.split_at(octets.len() / 96 * 96);
    let (places, text) = text.split_at_mut(fours.len() / 3 * 4);
    for (four, place) in fours.as_chunks::<96>().0.iter().zip(places.as_chunks_mut::<128>().0) {
        if let ([a, b, c, d], [first, second, third, fourth]) = (four.as_chunks().0, place.as_chunks_mut().0) {
            store_32(first, characters_of(a));
            store_32(second, characters_of(b));
            store_32(third, characters_of(c));
            store_32(fourth, characters_of(d));
        }
    }
    let (blocks, rest) = rest.split_at(rest.len() / 24 * 24);
    let (places, text) = text.split_at_mut(blocks.len() / 3 * 4);
    for (block, place) in blocks.as_chunks::<24>().0.iter().zip(places.as_chunks_mut::<32>().0) {
        store_32(place, characters_of(block));
    }
    ssse3::encode(rest, text);
}

/// The table in both halves of a vector.
#[inline]
#[target_feature(enable = "avx2")]
fn twice(table: &[u8; 16]) -> __m256i {
    _mm256_broadcastsi128_si256(load(table))
}

/// The places of `ssse3::PAIRS` for the first 12 octets of the lower half and the last 12 of the upper one, before which four
/// others stand.
const PAIRS: &[u8; 32] = &[
    1, 0, 2, 1, 4, 3, 5, 4, 7, 6, 8, 7, 10, 9, 11, 10, 5, 4, 6, 5, 8, 7, 9, 8, 11, 10, 12, 11, 14, 13, 15, 14,
];

/// The characters of 24 octets.
#[inline]
#[target_feature(enable = "avx2")]
fn characters_of(octets: &[u8; 24]) -> __m256i {
    // Each half gets 16 octets, eight of which are in both.
    let (first, last) = ends_of(octets);
    let octets = _mm256_set_m128i(load(last), load(first));
    // The steps are those for one half.
    let pairs = _mm256_shuffle_epi8(octets, load_32(PAIRS));
    let even = _mm256_mulhi_epu16(_mm256_and_si256(pairs, _mm256_set1_epi32(0x0FC0_FC00)), _mm256_set1_epi32(0x0400_0040));
    let odd = _mm256_mullo_epi16(_mm256_and_si256(pairs, _mm256_set1_epi32(0x003F_03F0)), _mm256_set1_epi32(0x0100_0010));
    let numbers = _mm256_or_si256(even, odd);
    let entries = _mm256_subs_epu8(numbers, _mm256_set1_epi8(51));
    let is_capital = _mm256_cmpgt_epi8(_mm256_set1_epi8(26), numbers);
    let entries = _mm256_or_si256(entries, _mm256_and_si256(is_capital, _mm256_set1_epi8(13)));
    _mm256_add_epi8(numbers, _mm256_shuffle_epi8(twice(TO_CHARACTER), entries))
}

/// The first and the last 16 octets of 24.
#[inline]
const fn ends_of(octets: &[u8; 24]) -> (&[u8; 16], &[u8; 16]) {
    match (octets.first_chunk(), octets.last_chunk()) {
        (Some(first), Some(last)) => (first, last),
        _ => const { (&[0; 16], &[0; 16]) },
    }
}
