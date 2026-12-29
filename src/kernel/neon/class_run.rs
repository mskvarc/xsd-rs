//! How far a class of bytes goes, 16 bytes at a time.

use crate::kernel::{
    blocks::run_in_blocks,
    byte_class::ByteClass,
    comparisons::{CASE, Comparison, Comparisons, Finds},
    halves::Halves,
    neon::load::{load, load_padded, marks},
};
use core::arch::aarch64::{
    uint8x16_t,
    vandq_u8,
    vceqq_u8,
    vceqzq_u8,
    vcgeq_u8,
    vcleq_u8,
    vcltq_s8,
    vdupq_n_s8,
    vdupq_n_u8,
    vextq_u8,
    vminq_s8,
    vmvnq_u8,
    vorrq_u8,
    vqtbl1q_u8,
    vreinterpretq_s8_u8,
    vshrq_n_u8,
    vsubq_u8,
};

/// What [`class_run`](crate::kernel::class_run::class_run) promises.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn class_run<C: ByteClass>(text: &[u8]) -> usize {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    unsafe { any_length::<C>(text) }
}

/// What [`is_run`](crate::kernel::class_run::is_run) promises for a text of 4 to 16 bytes.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn is_short_run<C: ByteClass>(text: &[u8]) -> bool {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    unsafe { is_run_in_a_block::<C>(text) }
}

/// The same with the feature that it needs.
#[inline]
#[target_feature(enable = "neon")]
fn is_run_in_a_block<C: ByteClass>(text: &[u8]) -> bool {
    // The marks of the zeros behind the text leave the number at its upper end.
    let shift = (64_usize.wrapping_sub(4 * text.len())) & 63;
    marks(stops_at_start::<C>(load_padded(text))) << shift == 0
}

/// What [`is_run`](crate::kernel::class_run::is_run) promises for a text of more than 16 bytes.
///
/// It is a call of its own, because it needs registers that a caller with a short text would have to save.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline(never)]
pub(in crate::kernel) fn is_long_run<C: ByteClass>(text: &[u8]) -> bool {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    unsafe { is_run::<C>(text) }
}

/// The run of a class with the feature that it needs.
#[inline]
#[target_feature(enable = "neon")]
fn any_length<C: ByteClass>(text: &[u8]) -> usize {
    if text.len() <= 16 {
        // The zeros behind the text end a run too.
        let end = marks(stops_at_start::<C>(load_padded(text))).trailing_zeros() as usize / 4;
        end.min(text.len())
    } else {
        run::<C>(text)
    }
}

/// The bytes of a block.
type Vector = uint8x16_t;

run_in_blocks!("neon", 16, 4, load, stops, stops_at_start, vorrq_u8, marks, are_ascii_from);

/// Whether every byte is an ASCII character from `first` on. As signed numbers all other bytes are smaller.
#[inline]
#[target_feature(enable = "neon")]
fn are_ascii_from(first: u8, [a, b, c, d]: [uint8x16_t; 4]) -> bool {
    let (a, b) = (vreinterpretq_s8_u8(a), vreinterpretq_s8_u8(b));
    let (c, d) = (vreinterpretq_s8_u8(c), vreinterpretq_s8_u8(d));
    let least = vminq_s8(vminq_s8(a, b), vminq_s8(c, d));
    marks(vcltq_s8(least, vdupq_n_s8(first.cast_signed()))) == 0
}

/// The places where a run ends in the first block of a text.
#[inline]
#[target_feature(enable = "neon")]
fn stops_at_start<C: ByteClass>(bytes: uint8x16_t) -> uint8x16_t {
    stops::<C>(bytes, vextq_u8::<15>(vdupq_n_u8(0), bytes))
}

/// 0xFF for each byte where a run ends, and 0 for the others. `before` has the byte before each of them.
#[inline]
#[target_feature(enable = "neon")]
fn stops<C: ByteClass>(bytes: uint8x16_t, before: uint8x16_t) -> uint8x16_t {
    let mut stops = others::<C>(bytes);
    for (first, (from, to)) in C::PAIRS {
        let is_pair = vandq_u8(vceqq_u8(before, vdupq_n_u8(*first)), holds(Comparison::of(*from, *to), bytes));
        stops = vorrq_u8(stops, is_pair);
    }
    stops
}

/// 0xFF for each byte outside the class, and 0 for the others.
#[inline]
#[target_feature(enable = "neon")]
pub(super) fn others<C: ByteClass>(bytes: uint8x16_t) -> uint8x16_t {
    let comparisons = const { &Comparisons::of::<C>() };
    // Two lookups test a class of any shape. An index beyond the table gives 0.
    if const { instructions(&Comparisons::of::<C>()) > INSTRUCTIONS_OF_LOOKUPS } {
        let halves = const { &Halves::of::<C>() };
        let low = vqtbl1q_u8(load(&halves.low), vandq_u8(bytes, vdupq_n_u8(15)));
        let high = vqtbl1q_u8(load(&halves.high), vshrq_n_u8::<4>(bytes));
        return vceqzq_u8(vandq_u8(low, high));
    }
    let mut found = vdupq_n_u8(0);
    for comparison in comparisons.list() {
        found = vorrq_u8(found, holds(*comparison, bytes));
    }
    match comparisons.finds {
        Finds::Members => vmvnq_u8(found),
        Finds::Others => found,
    }
}

/// The instructions that find the bytes outside a class with two lookups.
const INSTRUCTIONS_OF_LOOKUPS: usize = 6;

/// The instructions that find the bytes outside a class with these comparisons.
const fn instructions(comparisons: &Comparisons) -> usize {
    let (mut rest, mut sum) = (comparisons.list(), 0);
    while let [first, others @ ..] = rest {
        // Each comparison but the last one is joined with the next, and the members of a class are turned into the others.
        sum += 1 + match first {
            Comparison::Is(_) | Comparison::From(_) | Comparison::UpTo(_) => 1,
            Comparison::Between(..) => 2,
            Comparison::InEitherCase(..) => 3,
        };
        rest = others;
    }
    match comparisons.finds {
        Finds::Members => sum,
        Finds::Others => sum - 1,
    }
}

/// 0xFF for each byte for which the comparison holds, and 0 for the others.
#[inline]
#[target_feature(enable = "neon")]
fn holds(comparison: Comparison, bytes: uint8x16_t) -> uint8x16_t {
    match comparison {
        Comparison::Is(byte) => vceqq_u8(bytes, vdupq_n_u8(byte)),
        Comparison::From(first) => vcgeq_u8(bytes, vdupq_n_u8(first)),
        Comparison::UpTo(last) => vcleq_u8(bytes, vdupq_n_u8(last)),
        Comparison::Between(first, last) => vcleq_u8(vsubq_u8(bytes, vdupq_n_u8(first)), vdupq_n_u8(last - first)),
        Comparison::InEitherCase(first, last) => holds(Comparison::Between(first, last), vorrq_u8(bytes, vdupq_n_u8(CASE))),
    }
}
