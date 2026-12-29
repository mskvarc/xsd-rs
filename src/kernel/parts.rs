//! The parts of a block of bytes, for the targets that have vectors.

use core::mem::MaybeUninit;

/// Writes the first eight and the last eight bytes of a block to the two ends of a place, which are all of a place of 8 to 16
/// bytes.
#[inline]
pub(super) fn write_ends(block: [u8; 16], place: &mut [MaybeUninit<u8>]) {
    let [first, last] = block.as_chunks::<8>().0 else {
        return;
    };
    if let Some(start) = place.first_chunk_mut::<8>() {
        start.write_copy_of_slice(first);
    }
    if let Some(end) = place.last_chunk_mut::<8>() {
        end.write_copy_of_slice(last);
    }
}

/// Copies the start of a block to a place that is shorter.
#[inline]
pub(super) fn copy_start(block: &[MaybeUninit<u8>], place: &mut [MaybeUninit<u8>]) {
    if let Some(start) = block.get(..place.len()) {
        place.copy_from_slice(start);
    }
}

/// The two halves of a block.
#[inline]
pub(super) const fn halves_of<const WHOLE: usize, const HALF: usize>(block: &[u8; WHOLE]) -> (&[u8; HALF], &[u8; HALF]) {
    const { assert!(WHOLE == 2 * HALF) };
    match block.as_slice().as_chunks::<HALF>().0 {
        [first, second] => (first, second),
        _ => const { (&[0; HALF], &[0; HALF]) },
    }
}
