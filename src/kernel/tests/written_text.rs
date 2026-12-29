//! The text that a kernel writes into memory.

use alloc::{string::String, vec};
use core::mem::MaybeUninit;

/// What `write` leaves in `length` bytes that were zero.
#[expect(unsafe_code, reason = "the bytes were set to zero before")]
pub(super) fn written(length: usize, write: impl FnOnce(&mut [MaybeUninit<u8>])) -> String {
    let mut bytes = vec![MaybeUninit::new(0); length];
    write(&mut bytes);
    // SAFETY: each byte was zero, and a kernel writes nothing but bytes.
    let bytes = bytes.into_iter().map(|byte| unsafe { byte.assume_init() }).collect();
    String::from_utf8(bytes).unwrap()
}
