//! How far a class goes with AVX2, 32 bytes at a time.

use crate::kernel::{
    blocks::run_in_blocks,
    byte_class::ByteClass,
    comparisons::{CASE, Comparison, Comparisons, Finds},
    halves::Halves,
    x86_64::{
        class_run::{FEW, ssse3},
        load::{load, load_32, marks_32},
    },
};
use core::arch::x86_64::{
    __m256i,
    _mm256_alignr_epi8,
    _mm256_and_si256,
    _mm256_andnot_si256,
    _mm256_broadcastsi128_si256,
    _mm256_cmpeq_epi8,
    _mm256_cmpgt_epi8,
    _mm256_max_epu8,
    _mm256_min_epi8,
    _mm256_min_epu8,
    _mm256_or_si256,
    _mm256_permute2x128_si256,
    _mm256_set1_epi8,
    _mm256_setzero_si256,
    _mm256_shuffle_epi8,
    _mm256_srli_epi16,
    _mm256_sub_epi8,
};

/// The number of bytes at the start of the text that belong to the class.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) fn class_run<C: ByteClass>(text: &[u8]) -> usize {
    if text.len() < 32 { ssse3::class_run::<C>(text) } else { run::<C>(text) }
}

/// Whether all bytes of a text of more than 16 bytes belong to the class.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) fn is_long_run<C: ByteClass>(text: &[u8]) -> bool {
    if text.len() <= 32 { ssse3::is_long_run::<C>(text) } else { is_run::<C>(text) }
}

/// The bytes of a block.
type Vector = __m256i;

run_in_blocks!(
    "avx2,bmi1,bmi2,lzcnt,popcnt",
    32,
    1,
    load_32,
    stops,
    stops_at_start,
    _mm256_or_si256,
    marks_32,
    are_ascii_from
);

/// Whether every byte is an ASCII character from `first` on. As signed numbers all other bytes are smaller.
#[inline]
#[target_feature(enable = "avx2")]
fn are_ascii_from(first: u8, [a, b, c, d]: [__m256i; 4]) -> bool {
    let least = _mm256_min_epi8(_mm256_min_epi8(a, b), _mm256_min_epi8(c, d));
    marks_32(_mm256_cmpgt_epi8(_mm256_set1_epi8(first.cast_signed()), least)) == 0
}

/// The places where a run ends in the first block of a text.
#[inline]
#[target_feature(enable = "avx2")]
fn stops_at_start<C: ByteClass>(bytes: __m256i) -> __m256i {
    // The upper half gets the last byte of the lower one, and the lower half a zero.
    let lower = _mm256_permute2x128_si256::<0x08>(bytes, bytes);
    stops::<C>(bytes, _mm256_alignr_epi8::<15>(bytes, lower))
}

/// 0xFF for each byte where a run ends, and 0 for the others. `before` has the byte before each of them.
#[inline]
#[target_feature(enable = "avx2")]
fn stops<C: ByteClass>(bytes: __m256i, before: __m256i) -> __m256i {
    let mut stops = others::<C>(bytes);
    for (first, (from, to)) in C::PAIRS {
        let is_first = _mm256_cmpeq_epi8(before, _mm256_set1_epi8(first.cast_signed()));
        let is_second = holds(Comparison::of(*from, *to), bytes);
        stops = _mm256_or_si256(stops, _mm256_and_si256(is_first, is_second));
    }
    stops
}

/// 0xFF for each byte outside the class, and 0 for the others.
#[inline]
#[target_feature(enable = "avx2")]
fn others<C: ByteClass>(bytes: __m256i) -> __m256i {
    let comparisons = const { &Comparisons::of::<C>() };
    // An instruction of AVX2 writes to a register of its own, so no comparison needs a copy.
    if const { Comparisons::of::<C>().cost() - Comparisons::of::<C>().list().len() } <= FEW {
        return compared(comparisons, bytes);
    }
    let (halves, mask) = (const { &Halves::of::<C>() }, _mm256_set1_epi8(15));
    let low = _mm256_shuffle_epi8(_mm256_broadcastsi128_si256(load(&halves.low)), _mm256_and_si256(bytes, mask));
    // The shift goes over pairs of bytes, so the mask takes what comes from the neighbour.
    let above = _mm256_and_si256(_mm256_srli_epi16::<4>(bytes), mask);
    let high = _mm256_shuffle_epi8(_mm256_broadcastsi128_si256(load(&halves.high)), above);
    _mm256_cmpeq_epi8(_mm256_and_si256(low, high), _mm256_setzero_si256())
}

/// 0xFF for each byte outside the class of these comparisons, and 0 for the others.
#[inline]
#[target_feature(enable = "avx2")]
fn compared(comparisons: &'static Comparisons, bytes: __m256i) -> __m256i {
    match comparisons.finds {
        Finds::Members => {
            let mut others = _mm256_set1_epi8(-1);
            for comparison in comparisons.list() {
                others = outside(*comparison, bytes, others);
            }
            others
        }
        Finds::Others => {
            let mut others = _mm256_setzero_si256();
            for comparison in comparisons.list() {
                others = _mm256_or_si256(others, holds(*comparison, bytes));
            }
            others
        }
    }
}

/// Those of `others` for which the comparison does not hold.
#[inline]
#[target_feature(enable = "avx2")]
fn outside(comparison: Comparison, bytes: __m256i, others: __m256i) -> __m256i {
    let (bytes, first, last) = match comparison {
        Comparison::Is(byte) => {
            return _mm256_andnot_si256(_mm256_cmpeq_epi8(bytes, _mm256_set1_epi8(byte.cast_signed())), others);
        }
        Comparison::From(first) => (bytes, first, u8::MAX),
        Comparison::UpTo(last) => (bytes, 0, last),
        Comparison::Between(first, last) => (bytes, first, last),
        Comparison::InEitherCase(first, last) => (_mm256_or_si256(bytes, _mm256_set1_epi8(CASE.cast_signed())), first, last),
    };
    // The distance from the first byte of the range, less 128. So the signed order of these numbers is that of the distances.
    let distance = _mm256_sub_epi8(bytes, _mm256_set1_epi8((first ^ 0x80).cast_signed()));
    let is_outside = _mm256_cmpgt_epi8(distance, _mm256_set1_epi8(((last - first) ^ 0x80).cast_signed()));
    _mm256_and_si256(is_outside, others)
}

/// 0xFF for each byte for which the comparison holds, and 0 for the others.
#[inline]
#[target_feature(enable = "avx2")]
fn holds(comparison: Comparison, bytes: __m256i) -> __m256i {
    match comparison {
        Comparison::Is(byte) => _mm256_cmpeq_epi8(bytes, _mm256_set1_epi8(byte.cast_signed())),
        Comparison::From(first) => _mm256_cmpeq_epi8(_mm256_max_epu8(bytes, _mm256_set1_epi8(first.cast_signed())), bytes),
        Comparison::UpTo(last) => _mm256_cmpeq_epi8(_mm256_min_epu8(bytes, _mm256_set1_epi8(last.cast_signed())), bytes),
        Comparison::Between(first, last) => {
            let distance = _mm256_sub_epi8(bytes, _mm256_set1_epi8(first.cast_signed()));
            _mm256_cmpeq_epi8(_mm256_min_epu8(distance, _mm256_set1_epi8((last - first).cast_signed())), distance)
        }
        Comparison::InEitherCase(first, last) => holds(Comparison::Between(first, last), _mm256_or_si256(bytes, _mm256_set1_epi8(CASE.cast_signed()))),
    }
}
