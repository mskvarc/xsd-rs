//! Which bytes of a short text do not belong to a class, one byte at a time.

use crate::kernel::byte_class::{ByteClass, is_member};

/// What [`class_marks`](crate::kernel::class_marks::class_marks) promises for a text of at most 32 bytes.
#[inline]
pub(in crate::kernel) fn class_marks<C: ByteClass>(text: &[u8]) -> u32 {
    let mut marks = u32::MAX;
    for (place, byte) in text.iter().enumerate() {
        if is_member::<C>(*byte) {
            marks &= !(1 << place);
        }
    }
    marks
}
