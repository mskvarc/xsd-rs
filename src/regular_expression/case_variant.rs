//! The case-variants of characters, which the flag `i` of XPath treats as the same (XQuery 1.0 and XPath 2.0 Functions and
//! Operators section 7.6.1.1).
//!
//! Two characters are case-variants of each other when `fn:lower-case` or `fn:upper-case` returns the same text for both.
//! This crate takes both functions from the standard library of Rust, so the Unicode version of that library decides. The
//! tables here only say where to search for variants. They cover the letters of Unicode up to version 18.0.0.

use alloc::vec::Vec;

/// The ranges of Unicode that contain every character with a case-variant. No character outside them has to be looked at.
static CASED: [(char, char); 10] = [
    ('A', '\u{58f}'),
    ('\u{10a0}', '\u{13ff}'),
    ('\u{1c80}', '\u{1fff}'),
    ('\u{2126}', '\u{2d2f}'),
    ('\u{a640}', '\u{abbf}'),
    ('\u{fb00}', '\u{ff5a}'),
    ('\u{10400}', '\u{118ff}'),
    ('\u{16e40}', '\u{16eff}'),
    ('\u{1df00}', '\u{1dfff}'),
    ('\u{1e900}', '\u{1e95f}'),
];

/// The variants that cannot be found from their partner, as ranges. No change of the case of `s` or `S` gives U+017F, for
/// example. In the other direction it works, because the upper case of U+017F is `S`.
static ONE_WAY: [(char, char); 26] = [
    ('\u{b5}', '\u{b5}'),
    ('\u{131}', '\u{131}'),
    ('\u{17f}', '\u{17f}'),
    ('\u{1c5}', '\u{1c5}'),
    ('\u{1c8}', '\u{1c8}'),
    ('\u{1cb}', '\u{1cb}'),
    ('\u{1f2}', '\u{1f2}'),
    ('\u{345}', '\u{345}'),
    ('\u{3c2}', '\u{3c2}'),
    ('\u{3d0}', '\u{3d1}'),
    ('\u{3d5}', '\u{3d6}'),
    ('\u{3f0}', '\u{3f1}'),
    ('\u{3f4}', '\u{3f5}'),
    ('\u{1c80}', '\u{1c88}'),
    ('\u{1e9b}', '\u{1e9b}'),
    ('\u{1e9e}', '\u{1e9e}'),
    ('\u{1f88}', '\u{1f8f}'),
    ('\u{1f98}', '\u{1f9f}'),
    ('\u{1fa8}', '\u{1faf}'),
    ('\u{1fbc}', '\u{1fbc}'),
    ('\u{1fbe}', '\u{1fbe}'),
    ('\u{1fcc}', '\u{1fcc}'),
    ('\u{1ffc}', '\u{1ffc}'),
    ('\u{2126}', '\u{2126}'),
    ('\u{212a}', '\u{212b}'),
    ('\u{1df95}', '\u{1df95}'),
];

/// The pairs of variants that cannot be found from either side. The other case of both is either a text of several
/// characters or a third character.
static PAIRS: [(char, char); 6] = [
    ('\u{df}', '\u{1df95}'),
    ('\u{345}', '\u{1fbe}'),
    ('\u{390}', '\u{1fd3}'),
    ('\u{3b0}', '\u{1fe3}'),
    ('\u{1c84}', '\u{1c85}'),
    ('\u{fb05}', '\u{fb06}'),
];

/// The bytes of memory that [`variants`] takes for each character that it looks at.
const BYTES_PER_CHARACTER: u32 = 16;

/// An upper bound for the memory that [`variants`] takes for this range before it merges its result, in bytes.
pub(super) fn bytes_needed(first: char, last: char) -> u64 {
    let cased = CASED.iter().map(|(start, end)| {
        let (start, end) = (u32::from(*start.max(&first)), u32::from(*end.min(&last)));
        (end + 1).saturating_sub(start)
    });
    u64::from(cased.sum::<u32>() * BYTES_PER_CHARACTER)
}

/// The case-variants of the characters from `first` to `last` that lie outside this range, as sorted ranges.
pub(super) fn variants(first: char, last: char) -> Vec<(char, char)> {
    let is_inside = |character: char| (first..=last).contains(&character);
    let cased = CASED.iter().flat_map(|(start, end)| *start.max(&first)..=*end.min(&last));
    let one_way = ONE_WAY.iter().flat_map(|(start, end)| *start..=*end);
    let one_way = one_way.filter(|character| case_changes(*character).into_iter().any(is_inside));
    let pairs = PAIRS.iter().filter(|(left, right)| are_variants(*left, *right));
    let pairs = pairs.flat_map(|(left, right)| [(left, right), (right, left)]);
    let pairs = pairs.filter(|(character, _)| is_inside(**character)).map(|(_, variant)| *variant);
    let found = cased.flat_map(case_changes).chain(one_way).chain(pairs);
    let mut found = found
        .filter(|character| !is_inside(*character))
        .map(|character| (character, character))
        .collect::<Vec<_>>();
    found.sort_unstable();
    found.dedup_by(|(next, _), (_, last)| {
        let is_joined = u32::from(*next) <= u32::from(*last) + 1;
        if is_joined {
            *last = *next;
        }
        is_joined
    });
    found
}

/// The characters that one or two changes of the case lead to. The second change finds more, such as the variants that share
/// an upper case with the character.
fn case_changes(character: char) -> [char; 4] {
    let (lower_case, upper_case) = (lower(character), upper(character));
    [lower_case, upper_case, lower(upper_case), upper(lower_case)]
}

/// The only character of a text, or `None` when the text is empty or has several characters.
fn single_character(mut characters: impl Iterator<Item = char>) -> Option<char> {
    let first = characters.next();
    first.filter(|_| characters.next().is_none())
}

/// The lower-case form of a character, or the character itself when the form has several characters.
fn lower(character: char) -> char {
    single_character(character.to_lowercase()).unwrap_or(character)
}

/// The upper-case form of a character, or the character itself when the form has several characters.
fn upper(character: char) -> char {
    single_character(character.to_uppercase()).unwrap_or(character)
}

/// Whether two characters are case-variants of each other, by the definition itself and without the tables.
pub(super) fn are_variants(left: char, right: char) -> bool {
    left.to_lowercase().eq(right.to_lowercase()) || left.to_uppercase().eq(right.to_uppercase())
}

#[cfg(test)]
mod tests;
