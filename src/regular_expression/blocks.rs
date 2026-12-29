//! The Unicode blocks that `\p{Is...}` names (XSD 1.1 Part 2 section G.4.2.3).

use core::slice;
use table::BLOCKS;

mod table;

/// The names of the blocks of surrogates. They are known names of blocks without a character, because no text of Rust or XML
/// holds a surrogate.
const SURROGATES: [&str; 3] = ["HighPrivateUseSurrogates", "HighSurrogates", "LowSurrogates"];

/// The names of blocks in Unicode 3.1 that later versions have replaced, with the characters that XSD 1.1 Part 2 section
/// G.4.2.3 lists for them.
static SUPERSEDED: [(&str, &[(char, char)]); 3] = [
    ("CombiningMarksforSymbols", &[('\u{20d0}', '\u{20ff}')]),
    ("Greek", &[('\u{370}', '\u{3ff}')]),
    (
        "PrivateUse",
        &[('\u{e000}', '\u{f8ff}'), ('\u{f0000}', '\u{ffffd}'), ('\u{100000}', '\u{10fffd}')],
    ),
];

/// The characters of the block with this normalized name, as ranges of a first and a last character. `None` when no block has
/// the name.
pub(super) fn block(name: &str) -> Option<&'static [(char, char)]> {
    if let Some((_, characters)) = SUPERSEDED.iter().find(|(superseded, _)| *superseded == name) {
        return Some(characters);
    }
    if SURROGATES.contains(&name) {
        return Some(&[]);
    }
    let index = BLOCKS.binary_search_by(|(block, _)| (*block).cmp(name)).ok()?;
    BLOCKS.get(index).map(|(_, characters)| slice::from_ref(characters))
}
