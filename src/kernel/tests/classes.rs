//! Classes of bytes of every shape.

use crate::kernel::byte_class::ByteClass;

/// Writes a class for the tests.
macro_rules! class {
    ($(#[$doc:meta] $name:ident $ranges:expr, $pairs:expr;)*) => {
        $(
            #[$doc]
            pub(super) struct $name;

            impl ByteClass for $name {
                const RANGES: &'static [(u8, u8)] = &$ranges;
                const PAIRS: &'static [(u8, (u8, u8))] = &$pairs;
            }
        )*
    };
}

class! {
    /// Ranges next to those of the letters, single characters, and the last character of ASCII.
    Ascii [(b'-', b'.'), (b'0', b':'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z'), (0x7F, 0x7F)], [];
    /// The letters, which one comparison finds in either case.
    Letters [(b'A', b'Z'), (b'a', b'z')], [];
    /// A single byte.
    Single [(b' ', b' ')], [];
    /// Everything but the zero byte.
    Everything [(1, 0xFF)], [];
    /// Everything but two ranges, one of them a single byte.
    Most [(0x20, 0xEE), (0xF0, 0xFF)], [];
    /// The same without two spaces in a row, and with a pair of two different bytes.
    MostInPairs [(0x20, 0xEE), (0xF0, 0xFF)], [(b' ', (b' ', b' ')), (b'a', (b'b', b'b'))];
    /// Nine sets behind the high halves, one of which others add up to, with bytes beyond ASCII and pairs there.
    ManyHalves [(b'-', b'.'), (b'0', b':'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z'), (0x80, 0xC1), (0xC3, 0xCC), (0xCE, 0xE1), (0xE3, 0xED), (0xF0, 0xF2)], [(0xC3, (0x97, 0x97)), (0xE3, (0x80, 0x80))];
    /// A few letters and spaces, where only a letter stands behind a space.
    Items [(b' ', b' '), (b'-', b'.'), (b'0', b'9'), (b'a', b'z')], [(b' ', (b' ', b'9'))];
}
