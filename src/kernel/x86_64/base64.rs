//! Base64, 12 or 24 octets at a time. A CPU without SSSE3 runs the portable form.

mod avx2;
mod ssse3;

use crate::kernel::{
    base64::encode_groups,
    x86_64::level::{Level, level},
};
use core::mem::MaybeUninit;

/// Below so many octets the plain form is done before the CPU is asked for its level.
const LONG: usize = 12;

/// What the [portable form](crate::kernel::portable::base64::encode) promises.
#[expect(unsafe_code, reason = "a function for a level may run only where the CPU has it")]
#[inline]
pub(in crate::kernel) fn encode(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    if octets.len() < LONG {
        return encode_groups(octets, text);
    }
    match level() {
        // SAFETY: the level is the proof that the CPU has AVX2.
        Level::Avx2(_) => unsafe { avx2::encode(octets, text) },
        // SAFETY: the level is the proof that the CPU has SSSE3.
        Level::Ssse3(_) => unsafe { ssse3::encode(octets, text) },
        Level::Sse2 => encode_groups(octets, text),
    }
}
