//! Base64 with SSSE3.

use crate::kernel::{
    base64::encode_groups,
    parts::copy_start,
    x86_64::load::{load, load_padded, store},
};
use core::{
    arch::x86_64::{
        __m128i,
        _mm_add_epi8,
        _mm_and_si128,
        _mm_cmpgt_epi8,
        _mm_mulhi_epu16,
        _mm_mullo_epi16,
        _mm_or_si128,
        _mm_set1_epi8,
        _mm_set1_epi32,
        _mm_shuffle_epi8,
        _mm_subs_epu8,
    },
    mem::MaybeUninit,
};

/// Writes the characters. `text` has room for them or more.
#[inline]
#[target_feature(enable = "ssse3")]
pub(super) fn encode(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    let (body, tail) = octets.split_at(octets.len() / 3 * 3);
    let (body_text, tail_text) = text.split_at_mut(body.len() / 3 * 4);
    for (group, place) in body.as_chunks::<12>().0.iter().zip(body_text.as_chunks_mut::<16>().0) {
        store(place, characters_of(load_padded(group)));
    }
    // The last 12 octets overlap the ones before.
    if let (Some(group), Some(place)) = (body.last_chunk::<12>(), body_text.last_chunk_mut::<16>()) {
        store(place, characters_of(load_padded(group)));
    } else if !body.is_empty() {
        let mut block = [MaybeUninit::uninit(); 16];
        store(&mut block, characters_of(load_padded(body)));
        copy_start(&block, body_text);
    }
    encode_groups(tail, tail_text);
}

/// The place of each octet of a group in two numbers of 16 bits, one with the first and the second octet and one with the second
/// and the third.
const PAIRS: &[u8; 16] = &[1, 0, 2, 1, 4, 3, 5, 4, 7, 6, 8, 7, 10, 9, 11, 10];

/// What is added to a number for its character. The entries are those of the small letters, of the ten digits, of `+` and `/`, and
/// of the capital letters.
pub(super) const TO_CHARACTER: &[u8; 16] = &{
    let mut table = [b'0'.wrapping_sub(52); 16];
    let [small, .., plus, slash, capital, _, _] = &mut table;
    *small = b'a' - 26;
    *plus = b'+'.wrapping_sub(62);
    *slash = b'/'.wrapping_sub(63);
    *capital = b'A';
    table
};

/// The 16 characters of the first 12 octets of a vector.
#[inline]
#[target_feature(enable = "ssse3")]
fn characters_of(octets: __m128i) -> __m128i {
    let pairs = _mm_shuffle_epi8(octets, load(PAIRS));
    // A product shifts each number of 16 bits by its own distance, up to its high half or down from it.
    let even = _mm_mulhi_epu16(_mm_and_si128(pairs, _mm_set1_epi32(0x0FC0_FC00)), _mm_set1_epi32(0x0400_0040));
    let odd = _mm_mullo_epi16(_mm_and_si128(pairs, _mm_set1_epi32(0x003F_03F0)), _mm_set1_epi32(0x0100_0010));
    let numbers = _mm_or_si128(even, odd);
    // The numbers from 52 on have an entry of their own. The others have the entry 0, and the capital letters get the entry 13.
    let entries = _mm_subs_epu8(numbers, _mm_set1_epi8(51));
    let is_capital = _mm_cmpgt_epi8(_mm_set1_epi8(26), numbers);
    let entries = _mm_or_si128(entries, _mm_and_si128(is_capital, _mm_set1_epi8(13)));
    _mm_add_epi8(numbers, _mm_shuffle_epi8(load(TO_CHARACTER), entries))
}
