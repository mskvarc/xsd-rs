//! Which bytes of a short text do not belong to a class, 16 bytes at a time with SSE2.

use crate::kernel::{
    byte_class::ByteClass,
    comparisons::Comparisons,
    x86_64::{
        class_run::compared,
        load::{load, load_padded, marks},
    },
};

/// What [`class_marks`](crate::kernel::class_marks::class_marks) promises for a text of at most 32 bytes.
#[expect(unsafe_code, reason = "the compiler asks for it at every call of a function with a target feature")]
#[inline]
pub(in crate::kernel) fn class_marks<C: ByteClass>(text: &[u8]) -> u32 {
    // SAFETY: `kernel` declares this module only for targets that have SSE2.
    unsafe { with_sse2::<C>(text) }
}

/// The same with the feature that it needs.
#[inline]
#[target_feature(enable = "sse2")]
fn with_sse2<C: ByteClass>(text: &[u8]) -> u32 {
    let comparisons = const { &Comparisons::of::<C>() };
    let (Some(first), Some(last)) = (text.first_chunk::<16>(), text.last_chunk::<16>()) else {
        return 0xFFFF_0000 | marks(compared(comparisons, load_padded(text)));
    };
    let (first, last) = (marks(compared(comparisons, load(first))), marks(compared(comparisons, load(last))));
    // The two blocks have the same marks where they overlap, and the bits behind the text come from outside the number.
    first | (last | 0xFFFF_0000) << (text.len() - 16)
}
