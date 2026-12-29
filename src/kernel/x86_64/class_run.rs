//! How far a class of bytes goes, 16 or 32 bytes at a time.

mod avx2;
mod sse2;
mod ssse3;

pub(super) use crate::kernel::x86_64::class_run::sse2::compared;
use crate::kernel::{
    byte_class::ByteClass,
    comparisons::Comparisons,
    x86_64::level::{Level, level},
};

/// As many instructions for the comparisons of a class take no longer than two lookups.
const FEW: usize = 8;

/// From this length on a higher level is worth the question which one the CPU has.
///
/// A class of many comparisons is tested by them with SSE2 alone, so for such a one the question pays at once.
const fn long<C: ByteClass>() -> usize {
    if Comparisons::of::<C>().cost() > 24 { 4 } else { 32 }
}

/// What [`class_run`](crate::kernel::class_run::class_run) promises.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn class_run<C: ByteClass>(text: &[u8]) -> usize {
    if text.len() >= const { long::<C>() } {
        return at_best_level::<C>(text);
    }
    // SAFETY: `kernel` declares this module only for targets that have SSE2.
    unsafe { sse2::class_run::<C>(text) }
}

/// The same at the level of the CPU.
#[expect(unsafe_code, reason = "a function for a level may run only where the CPU has it")]
#[inline(never)]
fn at_best_level<C: ByteClass>(text: &[u8]) -> usize {
    match level() {
        // SAFETY: the level is the proof that the CPU has AVX2.
        Level::Avx2(_) => unsafe { avx2::class_run::<C>(text) },
        // SAFETY: the level is the proof that the CPU has SSSE3.
        Level::Ssse3(_) => unsafe { ssse3::class_run::<C>(text) },
        // SAFETY: `kernel` declares this module only for targets that have SSE2.
        Level::Sse2 => unsafe { sse2::class_run::<C>(text) },
    }
}

/// What [`is_run`](crate::kernel::class_run::is_run) promises for a text of 4 to 16 bytes.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn is_short_run<C: ByteClass>(text: &[u8]) -> bool {
    if const { long::<C>() <= 16 } {
        return class_run::<C>(text) == text.len();
    }
    // SAFETY: `kernel` declares this module only for targets that have SSE2.
    unsafe { sse2::is_short_run::<C>(text) }
}

/// What [`is_run`](crate::kernel::class_run::is_run) promises for a text of more than 16 bytes.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn is_long_run<C: ByteClass>(text: &[u8]) -> bool {
    if text.len() >= const { long::<C>() } {
        return is_long_run_at_best_level::<C>(text);
    }
    // SAFETY: `kernel` declares this module only for targets that have SSE2.
    unsafe { sse2::is_long_run::<C>(text) }
}

/// The same at the level of the CPU.
#[expect(unsafe_code, reason = "a function for a level may run only where the CPU has it")]
#[inline(never)]
fn is_long_run_at_best_level<C: ByteClass>(text: &[u8]) -> bool {
    match level() {
        // SAFETY: the level is the proof that the CPU has AVX2.
        Level::Avx2(_) => unsafe { avx2::is_long_run::<C>(text) },
        // SAFETY: the level is the proof that the CPU has SSSE3.
        Level::Ssse3(_) => unsafe { ssse3::is_long_run::<C>(text) },
        // SAFETY: `kernel` declares this module only for targets that have SSE2.
        Level::Sse2 => unsafe { sse2::is_long_run::<C>(text) },
    }
}
