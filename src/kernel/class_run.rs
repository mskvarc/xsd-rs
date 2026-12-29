//! How far the bytes of a class go from the start of a text.

use crate::kernel::{
    byte_class::{ByteClass, is_member, is_pair},
    target,
};

/// The number of bytes at the start of the text that belong to the class `C`.
///
/// A run also ends at the second byte of one of the pairs of the class.
#[inline]
pub(crate) fn class_run<C: ByteClass>(text: &[u8]) -> usize {
    // One to three bytes are read sooner than a vector is filled with them.
    if text.len() < 4 {
        byte_by_byte::<C>(text)
    } else {
        target::class_run::class_run::<C>(text)
    }
}

/// Whether all bytes of the text belong to the class `C`, and none is the second one of its pairs.
///
/// This is [`class_run`] without the place of a stop, so a long text takes fewer tests.
#[inline]
pub(crate) fn is_run<C: ByteClass>(text: &[u8]) -> bool {
    match text.len() {
        0..4 => byte_by_byte::<C>(text) == text.len(),
        4..=16 => target::class_run::is_short_run::<C>(text),
        _ => target::class_run::is_long_run::<C>(text),
    }
}

/// What [`class_run`] gives, with a look at one byte after the other.
#[inline]
pub(super) fn byte_by_byte<C: ByteClass>(text: &[u8]) -> usize {
    let mut before = 0;
    text.iter()
        .position(|&byte| {
            let ends_here = !is_member::<C>(byte) || is_pair::<C>(before, byte);
            before = byte;
            ends_here
        })
        .unwrap_or(text.len())
}
