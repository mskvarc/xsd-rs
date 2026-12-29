//! Short texts as a block of 16 bytes.

use alloc::vec::Vec;

/// The bytes of a text of up to 16 bytes with zeros behind them, as two words whose lowest byte comes first.
///
/// The words stay in registers. A vector that is loaded right after two smaller stores to its place has to wait for them.
#[inline]
pub(crate) fn padded(text: &[u8]) -> (u64, u64) {
    debug_assert!(text.len() <= 16, "{} bytes do not fit a block", text.len());
    if text.len() > 8
        && let (Some(first), Some(last)) = (text.first_chunk::<8>(), text.last_chunk::<8>())
    {
        // The last eight bytes start with some that the first word has. They leave the second word at its low end.
        return (u64::from_le_bytes(*first), u64::from_le_bytes(*last) >> bits(16_usize.wrapping_sub(text.len())));
    }
    if let (Some(first), Some(last)) = (text.first_chunk::<4>(), text.last_chunk::<4>()) {
        // Both halves have the same bytes where they overlap.
        let (first, last) = (u32::from_le_bytes(*first), u32::from_le_bytes(*last));
        return (u64::from(first) | u64::from(last) << bits(text.len() - 4), 0);
    }
    // Of one to three bytes the first, the middle and the last one are all of them.
    let (middle, end) = (text.len() / 2, text.len().wrapping_sub(1));
    let at = |place: usize| text.get(place).map_or(0, |byte| u64::from(*byte) << bits(place));
    (at(0) | at(middle) | at(end), 0)
}

/// The number of bits of so many bytes, which are fewer than eight.
#[inline]
const fn bits(bytes: usize) -> usize {
    (8 * bytes) & 63
}

/// Bytes in memory of their own, from their first and their last ones. `None` when these are not all of them.
#[expect(unsafe_code, reason = "the memory of the vector is not set to zero before the bytes are written")]
#[inline]
pub(super) fn joined_ends<const PIECE: usize>(first: [u8; PIECE], last: [u8; PIECE], length: usize) -> Option<Vec<u8>> {
    if length < PIECE || length > 2 * PIECE {
        return None;
    }
    let mut bytes = Vec::with_capacity(length);
    let place = bytes.spare_capacity_mut().get_mut(..length)?;
    place.first_chunk_mut::<PIECE>()?.write_copy_of_slice(&first);
    // The pieces have the same bytes where they overlap.
    place.last_chunk_mut::<PIECE>()?.write_copy_of_slice(&last);
    // SAFETY: each of these bytes is in one of the pieces, and the vector has room for them.
    unsafe { bytes.set_len(length) };
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use crate::kernel::padding::{joined_ends, padded};
    use alloc::vec::Vec;

    #[test]
    fn a_short_text_has_zeros_behind_it() {
        for length in 0..=16_u8 {
            let text = (1..=length).collect::<Vec<_>>();
            let mut block = [0; 16];
            block[..text.len()].copy_from_slice(&text);
            let (first, second) = padded(&text);
            assert_eq!([first.to_le_bytes(), second.to_le_bytes()].concat(), block, "{length} bytes");
        }
    }

    #[test]
    fn two_ends_are_joined_only_where_they_are_all_of_the_bytes() {
        let bytes = *b"0123456789abcdefghij";
        for length in 0..=20 {
            let ends = bytes[..length].first_chunk::<8>().zip(bytes[..length].last_chunk::<8>());
            let (first, last) = ends.map_or(([0; 8], [0; 8]), |(first, last)| (*first, *last));
            let expected = (8..=16).contains(&length).then(|| bytes[..length].to_vec());
            assert_eq!(joined_ends(first, last, length), expected, "{length}");
        }
    }
}
