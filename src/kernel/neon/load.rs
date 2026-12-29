//! Bytes in vectors, and vectors in numbers.

use crate::kernel::padding::padded;
use core::{
    arch::aarch64::{
        uint8x16_t,
        uint8x16x3_t,
        uint8x16x4_t,
        vcombine_u64,
        vcreate_u64,
        vget_lane_u64,
        vld1q_u8,
        vld1q_u8_x4,
        vld3q_u8,
        vreinterpret_u64_u8,
        vreinterpretq_u8_u64,
        vreinterpretq_u16_u8,
        vshrn_n_u16,
        vst1q_u8,
        vst4q_u8,
    },
    mem::MaybeUninit,
};

/// The bytes of a block as a vector.
#[inline]
#[target_feature(enable = "neon")]
#[expect(unsafe_code, reason = "a load takes a pointer")]
pub(super) fn load(block: &[u8; 16]) -> uint8x16_t {
    // SAFETY: the reference is to 16 bytes that can be read, and the load asks for no alignment.
    unsafe { vld1q_u8(block.as_ptr()) }
}

/// The 64 bytes of a table.
///
/// It is one load, because the compiler would fetch four constants each with an address of its own.
#[inline]
#[target_feature(enable = "neon")]
#[expect(unsafe_code, reason = "a load takes a pointer")]
pub(super) fn load_table(table: &'static [u8; 64]) -> uint8x16x4_t {
    // SAFETY: the reference is to 64 bytes that can be read, and the load asks for no alignment.
    unsafe { vld1q_u8_x4(table.as_ptr()) }
}

/// Eight bytes with zeros behind them.
#[inline]
#[target_feature(enable = "neon")]
pub(super) fn load_eight(bytes: [u8; 8]) -> uint8x16_t {
    load_halves(bytes, [0; 8])
}

/// The bytes of two halves as one vector.
#[inline]
#[target_feature(enable = "neon")]
pub(super) fn load_halves(first: [u8; 8], second: [u8; 8]) -> uint8x16_t {
    let (first, second) = (u64::from_le_bytes(first), u64::from_le_bytes(second));
    vreinterpretq_u8_u64(vcombine_u64(vcreate_u64(first), vcreate_u64(second)))
}

/// Writes a vector to a block.
#[inline]
#[target_feature(enable = "neon")]
#[expect(unsafe_code, reason = "a store takes a pointer")]
pub(super) fn store(block: &mut [MaybeUninit<u8>; 16], bytes: uint8x16_t) {
    // SAFETY: the reference is to 16 bytes that can be written, and the store asks for no alignment.
    unsafe { vst1q_u8(block.as_mut_ptr().cast(), bytes) }
}

/// The bytes of a vector.
#[inline]
#[target_feature(enable = "neon")]
#[expect(unsafe_code, reason = "the block is not set to zero before the store")]
pub(super) fn bytes_of(vector: uint8x16_t) -> [u8; 16] {
    let mut block = [MaybeUninit::uninit(); 16];
    store(&mut block, vector);
    // SAFETY: the store has written each of the 16 bytes.
    block.map(|byte| unsafe { byte.assume_init() })
}

/// The bytes of a text of up to 16 bytes with zeros behind them.
#[inline]
#[target_feature(enable = "neon")]
pub(super) fn load_padded(text: &[u8]) -> uint8x16_t {
    let (first, second) = padded(text);
    vreinterpretq_u8_u64(vcombine_u64(vcreate_u64(first), vcreate_u64(second)))
}

/// The bytes of a vector as a number with four bits for each, the first one lowest. Each byte is 0 or 0xFF.
#[inline]
#[target_feature(enable = "neon")]
pub(super) fn marks(bytes: uint8x16_t) -> u64 {
    vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(bytes))))
}

/// The bytes at the places 0, 3, 6 and so on, those behind them, and those behind these.
#[inline]
#[target_feature(enable = "neon")]
#[expect(unsafe_code, reason = "a load takes a pointer")]
pub(super) fn load_3(block: &[u8; 48]) -> uint8x16x3_t {
    // SAFETY: the reference is to 48 bytes that can be read, and the load asks for no alignment.
    unsafe { vld3q_u8(block.as_ptr()) }
}

/// Writes the bytes at the places 0, 4, 8 and so on, and those one, two and three places behind them.
#[inline]
#[target_feature(enable = "neon")]
#[expect(unsafe_code, reason = "a store takes a pointer")]
pub(super) fn store_4(block: &mut [MaybeUninit<u8>; 64], bytes: uint8x16x4_t) {
    // SAFETY: the reference is to 64 bytes that can be written, and the store asks for no alignment.
    unsafe { vst4q_u8(block.as_mut_ptr().cast(), bytes) }
}
