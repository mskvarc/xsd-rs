//! Sets of bytes that a kernel looks for.

/// A set of bytes, and the neighbours that do not stand together in it.
///
/// No class has the zero byte, which stands behind the end of a short text in a block.
pub(crate) trait ByteClass {
    /// Its bytes as ranges in ascending order, each with its first and its last one. Two ranges never touch.
    const RANGES: &'static [(u8, u8)];

    /// Neighbours that do not belong together, although each of the two bytes is in the class. An entry has the first byte, and
    /// the first and the last one of a range that the second byte lies in.
    const PAIRS: &'static [(u8, (u8, u8))] = &[];
}

/// Whether the class `C` has the byte, for constants. It goes through the ranges one by one, so [`is_member`] is the one to ask
/// about a byte of a text.
pub(crate) const fn has<C: ByteClass>(byte: u8) -> bool {
    let mut ranges = C::RANGES;
    while let [(first, last), others @ ..] = ranges {
        if *first <= byte && byte <= *last {
            return true;
        }
        ranges = others;
    }
    false
}

/// Whether each byte belongs to the class `C`.
const fn members<C: ByteClass>() -> [bool; 256] {
    assert!(!has::<C>(0), "a class has no zero byte");
    let mut members = [false; 256];
    let mut byte = 0_u8;
    let mut rest = members.as_mut_slice();
    while let [first, others @ ..] = rest {
        *first = has::<C>(byte);
        byte = byte.wrapping_add(1);
        rest = others;
    }
    members
}

/// Whether the class `C` has the byte of a text.
///
/// The answer comes out of a table. A search through the ranges ends at a place that depends on the byte, and a CPU guesses such
/// a branch wrong for every second text.
#[inline]
pub(crate) fn is_member<C: ByteClass>(byte: u8) -> bool {
    let members = const { &members::<C>() };
    members.get(usize::from(byte)).is_some_and(|is_member| *is_member)
}

/// Whether the class `C` has these two bytes as a pair.
#[inline]
pub(crate) fn is_pair<C: ByteClass>(before: u8, byte: u8) -> bool {
    C::PAIRS.iter().any(|(first, (from, to))| *first == before && (*from..=*to).contains(&byte))
}
