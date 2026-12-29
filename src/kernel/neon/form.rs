//! Texts of a fixed form in one vector.

use crate::kernel::{
    form::{Form, Numbers},
    neon::load::{load, load_eight, load_halves},
};
use core::arch::aarch64::{
    uint8x16_t,
    vcgtq_u8,
    vdupq_n_u8,
    veorq_u8,
    vextq_u8,
    vgetq_lane_u64,
    vmaxvq_u8,
    vmlaq_u8,
    vorrq_u8,
    vreinterpretq_u64_u8,
    vsubq_u8,
};

/// What [`numbers`](crate::kernel::form::numbers) promises.
#[inline]
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
pub(in crate::kernel) fn numbers(text: &[u8; 16], form: &Form) -> Option<Numbers> {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    unsafe { in_one_piece(text, form) }
}

/// What [`numbers_of_halves`](crate::kernel::form::numbers_of_halves) promises.
#[inline]
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
pub(in crate::kernel) fn numbers_of_halves(first: [u8; 8], second: [u8; 8], form: &Form) -> Option<Numbers> {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    unsafe { in_halves(first, second, form) }
}

/// What [`numbers_of_eight`](crate::kernel::form::numbers_of_eight) promises.
#[inline]
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
pub(in crate::kernel) fn numbers_of_eight(text: [u8; 8], form: &Form) -> Option<[u8; 8]> {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    unsafe { in_one_half(text, form) }
}

/// The numbers of a block in memory.
#[inline]
#[target_feature(enable = "neon")]
fn in_one_piece(text: &[u8; 16], form: &Form) -> Option<Numbers> {
    of_vector(load(text), form)
}

/// The numbers of a block in two halves.
#[inline]
#[target_feature(enable = "neon")]
fn in_halves(first: [u8; 8], second: [u8; 8], form: &Form) -> Option<Numbers> {
    of_vector(load_halves(first, second), form)
}

/// The numbers of a block whose second half is empty.
#[inline]
#[target_feature(enable = "neon")]
fn in_one_half(text: [u8; 8], form: &Form) -> Option<[u8; 8]> {
    let [numbers, _] = of_vector(load_eight(text), form)?;
    Some(numbers)
}

/// The numbers of one vector.
#[inline]
#[target_feature(enable = "neon")]
fn of_vector(text: uint8x16_t, form: &Form) -> Option<Numbers> {
    // A digit becomes its value, and every other character of the form becomes 0.
    let digits = veorq_u8(text, load(&form.characters));
    // Each element is ten times the digit and the digit behind it.
    let numbers = vmlaq_u8(vextq_u8::<1>(digits, digits), digits, vdupq_n_u8(10));
    // A number below the least one wraps around to a large one.
    let above_least = vsubq_u8(numbers, load(&form.least));
    let is_other = vorrq_u8(vcgtq_u8(digits, load(&form.most)), vcgtq_u8(above_least, load(&form.range)));
    if vmaxvq_u8(is_other) != 0 {
        return None;
    }
    let halves = vreinterpretq_u64_u8(above_least);
    Some([vgetq_lane_u64::<0>(halves).to_le_bytes(), vgetq_lane_u64::<1>(halves).to_le_bytes()])
}
