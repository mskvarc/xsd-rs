//! Bytes in vectors, and vectors in numbers.

use crate::kernel::padding::padded;
use core::{
    arch::x86_64::{
        __m128i,
        __m256i,
        _mm_cvtsi64_si128,
        _mm_loadu_si128,
        _mm_movemask_epi8,
        _mm_storeu_si128,
        _mm_unpacklo_epi64,
        _mm256_loadu_si256,
        _mm256_movemask_epi8,
        _mm256_storeu_si256,
    },
    mem::MaybeUninit,
};

/// The bytes of a block as a vector.
#[inline]
#[target_feature(enable = "sse2")]
#[expect(unsafe_code, reason = "a load takes a pointer")]
pub(super) fn load(block: &[u8; 16]) -> __m128i {
    // SAFETY: the reference is to 16 bytes that can be read, and the load asks for no alignment.
    unsafe { _mm_loadu_si128(block.as_ptr().cast()) }
}

/// The bytes of a block of 32 as a vector.
#[inline]
#[target_feature(enable = "avx2")]
#[expect(unsafe_code, reason = "a load takes a pointer")]
pub(super) fn load_32(block: &[u8; 32]) -> __m256i {
    // SAFETY: the reference is to 32 bytes that can be read, and the load asks for no alignment.
    unsafe { _mm256_loadu_si256(block.as_ptr().cast()) }
}

/// Eight bytes with zeros behind them.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn load_eight(bytes: [u8; 8]) -> __m128i {
    _mm_cvtsi64_si128(i64::from_le_bytes(bytes))
}

/// The bytes of two halves as one vector.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn load_halves(first: [u8; 8], second: [u8; 8]) -> __m128i {
    _mm_unpacklo_epi64(load_eight(first), load_eight(second))
}

/// Writes a vector to a block.
#[inline]
#[target_feature(enable = "sse2")]
#[expect(unsafe_code, reason = "a store takes a pointer")]
pub(super) fn store(block: &mut [MaybeUninit<u8>; 16], bytes: __m128i) {
    // SAFETY: the reference is to 16 bytes that can be written, and the store asks for no alignment.
    unsafe { _mm_storeu_si128(block.as_mut_ptr().cast(), bytes) }
}

/// The bytes of a vector.
#[inline]
#[target_feature(enable = "sse2")]
#[expect(unsafe_code, reason = "the block is not set to zero before the store")]
pub(super) fn bytes_of(vector: __m128i) -> [u8; 16] {
    let mut block = [MaybeUninit::uninit(); 16];
    store(&mut block, vector);
    // SAFETY: the store has written each of the 16 bytes.
    block.map(|byte| unsafe { byte.assume_init() })
}

/// Writes a vector to a block of 32 bytes.
#[inline]
#[target_feature(enable = "avx2")]
#[expect(unsafe_code, reason = "a store takes a pointer")]
pub(super) fn store_32(block: &mut [MaybeUninit<u8>; 32], bytes: __m256i) {
    // SAFETY: the reference is to 32 bytes that can be written, and the store asks for no alignment.
    unsafe { _mm256_storeu_si256(block.as_mut_ptr().cast(), bytes) }
}

/// The bytes of a text of up to 16 bytes with zeros behind them.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn load_padded(text: &[u8]) -> __m128i {
    let (first, second) = padded(text);
    _mm_unpacklo_epi64(_mm_cvtsi64_si128(first.cast_signed()), _mm_cvtsi64_si128(second.cast_signed()))
}

/// The highest bit of each byte as a number, that of the first byte lowest.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn marks(bytes: __m128i) -> u32 {
    _mm_movemask_epi8(bytes).cast_unsigned()
}

/// The same for 32 bytes.
#[inline]
#[target_feature(enable = "avx2")]
pub(super) fn marks_32(bytes: __m256i) -> u32 {
    _mm256_movemask_epi8(bytes).cast_unsigned()
}
