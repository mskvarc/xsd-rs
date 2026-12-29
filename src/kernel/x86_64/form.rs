//! Texts of a fixed form in one vector, for every CPU.

use crate::kernel::{
    form::{Form, Numbers},
    x86_64::load::{load, load_eight, load_halves, marks},
};
use core::arch::x86_64::{
    __m128i,
    _mm_add_epi8,
    _mm_cmpeq_epi8,
    _mm_cvtsi128_si64,
    _mm_or_si128,
    _mm_setzero_si128,
    _mm_slli_epi16,
    _mm_srli_si128,
    _mm_sub_epi8,
    _mm_subs_epu8,
    _mm_unpackhi_epi64,
    _mm_xor_si128,
};

/// What [`numbers`](crate::kernel::form::numbers) promises.
#[inline]
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
pub(in crate::kernel) fn numbers(text: &[u8; 16], form: &Form) -> Option<Numbers> {
    // SAFETY: `kernel` declares this module only for targets that have SSE2.
    unsafe { in_one_piece(text, form) }
}

/// What [`numbers_of_halves`](crate::kernel::form::numbers_of_halves) promises.
#[inline]
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
pub(in crate::kernel) fn numbers_of_halves(first: [u8; 8], second: [u8; 8], form: &Form) -> Option<Numbers> {
    // SAFETY: `kernel` declares this module only for targets that have SSE2.
    unsafe { in_halves(first, second, form) }
}

/// What [`numbers_of_eight`](crate::kernel::form::numbers_of_eight) promises.
#[inline]
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
pub(in crate::kernel) fn numbers_of_eight(text: [u8; 8], form: &Form) -> Option<[u8; 8]> {
    // SAFETY: `kernel` declares this module only for targets that have SSE2.
    unsafe { in_one_half(text, form) }
}

/// The numbers of a block in memory.
#[inline]
#[target_feature(enable = "sse2")]
fn in_one_piece(text: &[u8; 16], form: &Form) -> Option<Numbers> {
    of_vector(load(text), form)
}

/// The numbers of a block in two halves.
#[inline]
#[target_feature(enable = "sse2")]
fn in_halves(first: [u8; 8], second: [u8; 8], form: &Form) -> Option<Numbers> {
    of_vector(load_halves(first, second), form)
}

/// The numbers of a block whose second half is empty.
#[inline]
#[target_feature(enable = "sse2")]
fn in_one_half(text: [u8; 8], form: &Form) -> Option<[u8; 8]> {
    let [numbers, _] = of_vector(load_eight(text), form)?;
    Some(numbers)
}

/// The numbers of one vector.
#[inline]
#[target_feature(enable = "sse2")]
fn of_vector(text: __m128i, form: &Form) -> Option<Numbers> {
    // A digit becomes its value, and every other character of the form becomes 0.
    let digits = _mm_xor_si128(text, load(&form.characters));
    // Each element is ten times the digit and the digit behind it. There is no product of bytes. The shift moves bits to the next
    // byte only from a value above 31, which the form refuses.
    let twice = _mm_add_epi8(digits, digits);
    let tens = _mm_add_epi8(twice, _mm_slli_epi16::<2>(twice));
    let numbers = _mm_add_epi8(tens, _mm_srli_si128::<1>(digits));
    // A number below the least one wraps around to a large one.
    let above_least = _mm_sub_epi8(numbers, load(&form.least));
    // The difference stops at 0, so what is left is above the largest value.
    let excess = _mm_or_si128(_mm_subs_epu8(digits, load(&form.most)), _mm_subs_epu8(above_least, load(&form.range)));
    if marks(_mm_cmpeq_epi8(excess, _mm_setzero_si128())) != 0xFFFF {
        return None;
    }
    let second = _mm_unpackhi_epi64(above_least, above_least);
    Some([_mm_cvtsi128_si64(above_least).to_le_bytes(), _mm_cvtsi128_si64(second).to_le_bytes()])
}
