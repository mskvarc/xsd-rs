//! Which bytes of a short text do not belong to a class.

use crate::kernel::{byte_class::ByteClass, target};

/// The most bytes of a text that has marks.
pub(crate) const MOST: usize = 32;

/// A bit for each byte of the text that is outside the class `C`, the first byte lowest. The bits behind the text are set too.
///
/// The pairs of the class do not count. `None` for a text of more than [`MOST`] bytes.
#[inline]
pub(crate) fn class_marks<C: ByteClass>(text: &[u8]) -> Option<u32> {
    (text.len() <= MOST).then(|| target::class_marks::class_marks::<C>(text))
}
