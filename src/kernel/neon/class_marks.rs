//! Which bytes of a short text do not belong to a class, 16 bytes at a time.

use crate::kernel::{
    byte_class::ByteClass,
    neon::{
        class_run::others,
        load::{load, load_padded},
    },
};
use core::arch::aarch64::{vaddvq_u16, vandq_u8, vextq_u8, vgetq_lane_u32, vpaddq_u8, vreinterpretq_u16_u8, vreinterpretq_u32_u8, vzip1q_u8};

/// What [`class_marks`](crate::kernel::class_marks::class_marks) promises for a text of at most 32 bytes.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn class_marks<C: ByteClass>(text: &[u8]) -> u32 {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    unsafe { marks::<C>(text) }
}

/// The same with the feature that it needs.
#[inline]
#[target_feature(enable = "neon")]
fn marks<C: ByteClass>(text: &[u8]) -> u32 {
    // The bit of each byte in its group of eight.
    let bits = load(&[1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128]);
    let (Some(first), Some(last)) = (text.first_chunk::<16>(), text.last_chunk::<16>()) else {
        let marks = vandq_u8(others::<C>(load_padded(text)), bits);
        // The sum of each group of eight bytes is a byte of the number.
        let groups = vreinterpretq_u16_u8(vzip1q_u8(marks, vextq_u8::<8>(marks, marks)));
        return 0xFFFF_0000 | u32::from(vaddvq_u16(groups));
    };
    let (first, last) = (vandq_u8(others::<C>(load(first)), bits), vandq_u8(others::<C>(load(last)), bits));
    let pairs = vpaddq_u8(first, last);
    let fours = vpaddq_u8(pairs, pairs);
    let both = vgetq_lane_u32::<0>(vreinterpretq_u32_u8(vpaddq_u8(fours, fours)));
    let shift = text.len() - 16;
    // The two blocks have the same marks where they overlap, and the bits behind the text come from outside the number.
    both & 0xFFFF | (both >> 16 | 0xFFFF_0000) << shift
}
