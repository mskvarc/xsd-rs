//! How far a class goes with SSSE3. Two lookups test 16 bytes against a class of any shape.

use crate::kernel::{
    blocks::run_in_blocks,
    byte_class::ByteClass,
    comparisons::Comparisons,
    halves::Halves,
    x86_64::{
        class_run::{
            FEW,
            sse2::{are_ascii_from, compared, or_pairs},
        },
        load::{load, load_padded, marks},
    },
};
use core::arch::x86_64::{
    __m128i,
    _mm_and_si128,
    _mm_cmpeq_epi8,
    _mm_or_si128,
    _mm_set1_epi8,
    _mm_setzero_si128,
    _mm_shuffle_epi8,
    _mm_slli_si128,
    _mm_srli_epi16,
};

/// The number of bytes at the start of the text that belong to the class.
#[inline]
#[target_feature(enable = "ssse3")]
pub(super) fn class_run<C: ByteClass>(text: &[u8]) -> usize {
    if text.len() <= 16 {
        // The zeros behind the text end a run too, and the bit behind the block does behind 16 bytes.
        (marks(stops_at_start::<C>(load_padded(text))) | 1 << 16).trailing_zeros() as usize
    } else {
        run::<C>(text)
    }
}

/// Whether all bytes of a text of more than 16 bytes belong to the class.
#[inline]
#[target_feature(enable = "ssse3")]
pub(super) fn is_long_run<C: ByteClass>(text: &[u8]) -> bool {
    is_run::<C>(text)
}

/// The bytes of a block.
type Vector = __m128i;

run_in_blocks!("ssse3", 16, 1, load, stops, stops_at_start, _mm_or_si128, marks, are_ascii_from);

/// The places where a run ends in the first block of a text.
#[inline]
#[target_feature(enable = "ssse3")]
fn stops_at_start<C: ByteClass>(bytes: __m128i) -> __m128i {
    stops::<C>(bytes, _mm_slli_si128::<1>(bytes))
}

/// 0xFF for each byte where a run ends, and 0 for the others. `before` has the byte before each of them.
#[inline]
#[target_feature(enable = "ssse3")]
fn stops<C: ByteClass>(bytes: __m128i, before: __m128i) -> __m128i {
    or_pairs::<C>(others::<C>(bytes), bytes, before)
}

/// 0xFF for each byte outside the class, and 0 for the others.
#[inline]
#[target_feature(enable = "ssse3")]
fn others<C: ByteClass>(bytes: __m128i) -> __m128i {
    let comparisons = const { &Comparisons::of::<C>() };
    if const { Comparisons::of::<C>().cost() } <= FEW {
        return compared(comparisons, bytes);
    }
    let (halves, mask) = (const { &Halves::of::<C>() }, _mm_set1_epi8(15));
    let low = _mm_shuffle_epi8(load(&halves.low), _mm_and_si128(bytes, mask));
    // The shift goes over pairs of bytes, so the mask takes what comes from the neighbour.
    let high = _mm_shuffle_epi8(load(&halves.high), _mm_and_si128(_mm_srli_epi16::<4>(bytes), mask));
    _mm_cmpeq_epi8(_mm_and_si128(low, high), _mm_setzero_si128())
}
