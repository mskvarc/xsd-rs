//! Hexadecimal digits, 16 or 32 octets at a time.

mod avx2;
mod sse2;

use crate::kernel::x86_64::level::{Level, level};
use core::mem::MaybeUninit;

/// From so many octets on, vectors of 32 bytes are worth the question whether the CPU has them.
const LONG: usize = 32;

/// What the [portable form](crate::kernel::portable::hex::decode) promises.
#[expect(unsafe_code, reason = "a function for a level may run only where the CPU has it")]
#[inline]
pub(in crate::kernel) fn decode(text: &[u8], octets: &mut [MaybeUninit<u8>]) -> bool {
    if text.len() != 2 * octets.len() {
        return false;
    }
    if octets.len() >= LONG
        && let Level::Avx2(_) = level()
    {
        // SAFETY: the level is the proof that the CPU has AVX2.
        return unsafe { avx2::decode(text, octets) };
    }
    // SAFETY: `kernel` declares this module only for targets that have SSE2.
    unsafe { sse2::decode(text, octets) }
}

/// What the [portable form](crate::kernel::portable::hex::decode_two_pairs) promises.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn decode_two_pairs(first: &[u8; 32], second: &[u8; 32]) -> Option<[[u8; 16]; 2]> {
    // SAFETY: `kernel` declares this module only for targets that have SSE2.
    unsafe { sse2::two_pairs(first, second) }
}

/// What the [portable form](crate::kernel::portable::hex::decode_two) promises.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn decode_two(first: &[u8; 16], second: &[u8; 16]) -> Option<[[u8; 8]; 2]> {
    // SAFETY: `kernel` declares this module only for targets that have SSE2.
    unsafe { sse2::two_blocks(first, second) }
}

/// What the [portable form](crate::kernel::portable::hex::decode_two_halves) promises.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn decode_two_halves(first: [u8; 8], second: [u8; 8]) -> Option<[[u8; 4]; 2]> {
    // SAFETY: `kernel` declares this module only for targets that have SSE2.
    unsafe { sse2::two_halves(first, second) }
}

/// What the [portable form](crate::kernel::portable::hex::encode) promises.
#[expect(unsafe_code, reason = "a function for a level may run only where the CPU has it")]
#[inline]
pub(in crate::kernel) fn encode(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    if octets.len() >= LONG
        && let Level::Avx2(_) = level()
    {
        // SAFETY: the level is the proof that the CPU has AVX2.
        return unsafe { avx2::encode(octets, text) };
    }
    // SAFETY: `kernel` declares this module only for targets that have SSE2.
    unsafe { sse2::encode(octets, text) }
}
