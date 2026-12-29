//! Base64, 48 octets or 64 characters at a time.

use crate::kernel::{
    base64::{ALPHABET, encode_groups},
    neon::load::{load, load_3, load_padded, load_table, store, store_4},
    parts::copy_start,
};
use core::{
    arch::aarch64::{
        int16x8_t,
        uint8x16_t,
        uint8x16x3_t,
        uint8x16x4_t,
        vandq_u8,
        vbslq_u8,
        vdupq_n_s16,
        vdupq_n_u8,
        vdupq_n_u16,
        vqtbl1q_u8,
        vqtbl4q_u8,
        vreinterpretq_u8_u16,
        vreinterpretq_u16_u8,
        vshlq_u16,
        vshrq_n_u8,
        vsliq_n_u8,
        vzip1q_s16,
    },
    mem::MaybeUninit,
};

/// What the [portable form](crate::kernel::portable::base64::encode) promises.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn encode(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    // SAFETY: `kernel` declares this module only for targets that have NEON.
    unsafe { encode_with_neon(octets, text) }
}

/// Writes the characters with the feature that it needs.
#[inline]
#[target_feature(enable = "neon")]
fn encode_with_neon(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    let alphabet = load_table(ALPHABET);
    let (body, tail) = octets.split_at(octets.len() / 3 * 3);
    let Some((body_text, tail_text)) = text.split_at_mut_checked(body.len() / 3 * 4) else {
        return;
    };
    if let (Some(last), Some(last_text)) = (body.last_chunk::<12>(), body_text.last_chunk_mut::<16>()) {
        // The last 12 octets overlap the ones before.
        store(last_text, characters_of_12(alphabet, load_padded(last)));
        let ((blocks, rest), (places, places_of_rest)) = (body.as_chunks::<48>(), body_text.as_chunks_mut::<64>());
        for (block, place) in blocks.iter().zip(places) {
            encode_block(alphabet, block, place);
        }
        for (group, place) in rest.as_chunks::<12>().0.iter().zip(places_of_rest.as_chunks_mut::<16>().0) {
            store(place, characters_of_12(alphabet, load_padded(group)));
        }
    } else if !body.is_empty() {
        let mut block = [MaybeUninit::uninit(); 16];
        store(&mut block, characters_of_12(alphabet, load_padded(body)));
        copy_start(&block, body_text);
    }
    encode_groups(tail, tail_text);
}

/// Writes the 64 characters of 48 octets.
#[inline]
#[target_feature(enable = "neon")]
fn encode_block(alphabet: uint8x16x4_t, octets: &[u8; 48], text: &mut [MaybeUninit<u8>; 64]) {
    // Each vector has one octet of every group.
    let uint8x16x3_t(a, b, c) = load_3(octets);
    let six_bits = vdupq_n_u8(0x3F);
    let numbers = (
        vshrq_n_u8::<2>(a),
        vandq_u8(vsliq_n_u8::<4>(vshrq_n_u8::<4>(b), a), six_bits),
        vandq_u8(vsliq_n_u8::<2>(vshrq_n_u8::<6>(c), b), six_bits),
        vandq_u8(c, six_bits),
    );
    let characters = uint8x16x4_t(
        vqtbl4q_u8(alphabet, numbers.0),
        vqtbl4q_u8(alphabet, numbers.1),
        vqtbl4q_u8(alphabet, numbers.2),
        vqtbl4q_u8(alphabet, numbers.3),
    );
    store_4(text, characters);
}

/// The 16 characters of the first 12 octets of a vector.
#[inline]
#[target_feature(enable = "neon")]
fn characters_of_12(alphabet: uint8x16x4_t, octets: uint8x16_t) -> uint8x16_t {
    // A group becomes two numbers of 16 bits, with the first and the second octet and with the second and the third one.
    let pairs = vreinterpretq_u16_u8(vqtbl1q_u8(octets, load(&[1, 0, 2, 1, 4, 3, 5, 4, 7, 6, 8, 7, 10, 9, 11, 10])));
    // The bits 10 to 15 and 6 to 11 go to the low byte, and the bits 4 to 9 and 0 to 5 to the high one.
    let (low, high): (int16x8_t, int16x8_t) = (load_shifts([-10, -6]), load_shifts([4, 8]));
    let (low, high) = (vreinterpretq_u8_u16(vshlq_u16(pairs, low)), vreinterpretq_u8_u16(vshlq_u16(pairs, high)));
    let numbers = vbslq_u8(vreinterpretq_u8_u16(vdupq_n_u16(0xFF00)), high, low);
    vqtbl4q_u8(alphabet, vandq_u8(numbers, vdupq_n_u8(0x3F)))
}

/// These two distances, one after the other, for each two numbers of 16 bits.
#[inline]
#[target_feature(enable = "neon")]
fn load_shifts([first, second]: [i16; 2]) -> int16x8_t {
    vzip1q_s16(vdupq_n_s16(first), vdupq_n_s16(second))
}
