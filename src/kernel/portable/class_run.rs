//! How far a class of bytes goes, one byte at a time.

use crate::kernel::{byte_class::ByteClass, class_run::byte_by_byte};

/// What [`class_run`](crate::kernel::class_run::class_run) promises.
#[inline]
pub(in crate::kernel) fn class_run<C: ByteClass>(text: &[u8]) -> usize {
    byte_by_byte::<C>(text)
}

/// What [`is_run`](crate::kernel::class_run::is_run) promises for a text of 4 to 16 bytes.
#[inline]
pub(in crate::kernel) fn is_short_run<C: ByteClass>(text: &[u8]) -> bool {
    byte_by_byte::<C>(text) == text.len()
}

/// What [`is_run`](crate::kernel::class_run::is_run) promises for a text of more than 16 bytes.
#[inline]
pub(in crate::kernel) fn is_long_run<C: ByteClass>(text: &[u8]) -> bool {
    byte_by_byte::<C>(text) == text.len()
}
