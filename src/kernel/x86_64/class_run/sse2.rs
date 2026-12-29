//! How far a class goes with SSE2, which has no lookup in a table. Each range of the class is a comparison.

use crate::kernel::{
    blocks::run_in_blocks,
    byte_class::ByteClass,
    comparisons::{CASE, Comparison, Comparisons, Finds},
    x86_64::load::{load, load_padded, marks},
};
use core::arch::x86_64::{
    __m128i,
    _mm_and_si128,
    _mm_andnot_si128,
    _mm_cmpeq_epi8,
    _mm_cmpgt_epi8,
    _mm_max_epu8,
    _mm_min_epu8,
    _mm_or_si128,
    _mm_set1_epi8,
    _mm_setzero_si128,
    _mm_slli_si128,
    _mm_sub_epi8,
};

/// The number of bytes at the start of the text that belong to the class.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn class_run<C: ByteClass>(text: &[u8]) -> usize {
    if text.len() <= 16 {
        // The zeros behind the text end a run too, and the bit behind the block does behind 16 bytes.
        (marks(stops_at_start::<C>(load_padded(text))) | 1 << 16).trailing_zeros() as usize
    } else {
        run::<C>(text)
    }
}

/// Whether all bytes of a text of 1 to 16 bytes belong to the class.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn is_short_run<C: ByteClass>(text: &[u8]) -> bool {
    // The marks of the zeros behind the text leave the number at its upper end.
    let shift = 32_usize.wrapping_sub(text.len()) & 31;
    marks(stops_at_start::<C>(load_padded(text))) << shift == 0
}

/// Whether all bytes of a text of more than 16 bytes belong to the class.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn is_long_run<C: ByteClass>(text: &[u8]) -> bool {
    is_run::<C>(text)
}

/// The bytes of a block.
type Vector = __m128i;

run_in_blocks!("sse2", 16, 1, load, stops, stops_at_start, _mm_or_si128, marks, are_ascii_from);

/// Whether every byte is an ASCII character from `first` on.
///
/// SSE2 has no smallest signed byte. A byte beyond ASCII has its high bit in the sum of all, and for the others the signs do
/// not matter.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn are_ascii_from(first: u8, [a, b, c, d]: [__m128i; 4]) -> bool {
    let all = _mm_or_si128(_mm_or_si128(a, b), _mm_or_si128(c, d));
    let least = _mm_min_epu8(_mm_min_epu8(a, b), _mm_min_epu8(c, d));
    marks(_mm_or_si128(all, _mm_cmpgt_epi8(_mm_set1_epi8(first.cast_signed()), least))) == 0
}

/// The places where a run ends in the first block of a text.
#[inline]
#[target_feature(enable = "sse2")]
fn stops_at_start<C: ByteClass>(bytes: __m128i) -> __m128i {
    stops::<C>(bytes, _mm_slli_si128::<1>(bytes))
}

/// 0xFF for each byte where a run ends, and 0 for the others. `before` has the byte before each of them.
#[inline]
#[target_feature(enable = "sse2")]
fn stops<C: ByteClass>(bytes: __m128i, before: __m128i) -> __m128i {
    or_pairs::<C>(compared(const { &Comparisons::of::<C>() }, bytes), bytes, before)
}

/// The stops, and 0xFF for each byte that is the second one of a pair of the class.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn or_pairs<C: ByteClass>(mut stops: __m128i, bytes: __m128i, before: __m128i) -> __m128i {
    for (first, (from, to)) in C::PAIRS {
        let is_first = _mm_cmpeq_epi8(before, _mm_set1_epi8(first.cast_signed()));
        let is_second = holds(Comparison::of(*from, *to), bytes);
        stops = _mm_or_si128(stops, _mm_and_si128(is_first, is_second));
    }
    stops
}

/// 0xFF for each byte outside the class of these comparisons, and 0 for the others.
#[inline]
#[target_feature(enable = "sse2")]
pub(in crate::kernel::x86_64) fn compared(comparisons: &'static Comparisons, bytes: __m128i) -> __m128i {
    match comparisons.finds {
        Finds::Members => {
            let mut others = _mm_set1_epi8(-1);
            for comparison in comparisons.list() {
                others = outside(*comparison, bytes, others);
            }
            others
        }
        Finds::Others => {
            let mut others = _mm_setzero_si128();
            for comparison in comparisons.list() {
                others = _mm_or_si128(others, holds(*comparison, bytes));
            }
            others
        }
    }
}

/// Those of `others` for which the comparison does not hold.
#[inline]
#[target_feature(enable = "sse2")]
fn outside(comparison: Comparison, bytes: __m128i, others: __m128i) -> __m128i {
    let (bytes, first, last) = match comparison {
        Comparison::Is(byte) => {
            return _mm_andnot_si128(_mm_cmpeq_epi8(bytes, _mm_set1_epi8(byte.cast_signed())), others);
        }
        Comparison::From(first) => (bytes, first, u8::MAX),
        Comparison::UpTo(last) => (bytes, 0, last),
        Comparison::Between(first, last) => (bytes, first, last),
        Comparison::InEitherCase(first, last) => (_mm_or_si128(bytes, _mm_set1_epi8(CASE.cast_signed())), first, last),
    };
    // The distance from the first byte of the range, less 128. So the signed order of these numbers is that of the distances.
    let distance = _mm_sub_epi8(bytes, _mm_set1_epi8((first ^ 0x80).cast_signed()));
    let is_outside = _mm_cmpgt_epi8(distance, _mm_set1_epi8(((last - first) ^ 0x80).cast_signed()));
    _mm_and_si128(is_outside, others)
}

/// 0xFF for each byte for which the comparison holds, and 0 for the others.
#[inline]
#[target_feature(enable = "sse2")]
fn holds(comparison: Comparison, bytes: __m128i) -> __m128i {
    match comparison {
        Comparison::Is(byte) => _mm_cmpeq_epi8(bytes, _mm_set1_epi8(byte.cast_signed())),
        Comparison::From(first) => _mm_cmpeq_epi8(_mm_max_epu8(bytes, _mm_set1_epi8(first.cast_signed())), bytes),
        Comparison::UpTo(last) => _mm_cmpeq_epi8(_mm_min_epu8(bytes, _mm_set1_epi8(last.cast_signed())), bytes),
        Comparison::Between(first, last) => {
            // The distance from the first byte of the range is at most the width of the range.
            let distance = _mm_sub_epi8(bytes, _mm_set1_epi8(first.cast_signed()));
            _mm_cmpeq_epi8(_mm_min_epu8(distance, _mm_set1_epi8((last - first).cast_signed())), distance)
        }
        Comparison::InEitherCase(first, last) => holds(Comparison::Between(first, last), _mm_or_si128(bytes, _mm_set1_epi8(CASE.cast_signed()))),
    }
}
