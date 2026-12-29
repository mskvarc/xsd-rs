//! The conversion of a legacy extended IRI to an IRI (LEIRI, W3C Note of 3 November 2008, section 4).

use crate::{
    kernel::{byte_class::ByteClass, class_run::class_run},
    uri::percent_encoding::percent_encoded,
};
use alloc::{borrow::Cow, string::String};

/// Where an IRI may hold a character that a legacy extended IRI may hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// Wherever the grammar has such a character.
    Anywhere,
    /// In the query alone.
    Query,
    /// Nowhere.
    Nowhere,
}

/// The place of a character, by the groups of LEIRI section 5.
const fn place_of(character: char) -> Place {
    match character {
        // Private use code points, which are the `iprivate` of RFC 3987 section 2.2.
        '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{ffffd}' | '\u{100000}'..='\u{10fffd}' => Place::Query,
        // The space, the delimiters and the unwise characters.
        ' ' | '<' | '>' | '"' | '\\' | '^' | '`' | '{' | '|' | '}'
        // The controls.
        | '\0'..='\u{1f}' | '\u{7f}'..='\u{9f}'
        // The bidirectional formatting characters, and the specials.
        | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{fff0}'..='\u{fffd}'
        // The tags.
        | '\u{e0000}'..='\u{e0fff}'
        // The code points that are no characters.
        | '\u{fdd0}'..='\u{fdef}' => Place::Nowhere,
        other if other as u32 & 0xFFFE == 0xFFFE => Place::Nowhere,
        _ => Place::Anywhere,
    }
}

/// The first bytes of characters that an IRI may hold everywhere, and the bytes behind a first one.
///
/// Beyond ASCII, U+0080 to U+00BF, U+2000 to U+2FFF and everything from U+E000 on need a look at the character.
struct UsualInIri;

impl ByteClass for UsualInIri {
    const RANGES: &'static [(u8, u8)] = &[
        (b'!', b'!'),
        (b'#', b';'),
        (b'=', b'='),
        (b'?', b'['),
        (b']', b']'),
        (b'_', b'_'),
        (b'a', b'z'),
        (b'~', b'~'),
        (0x80, 0xC1),
        (0xC3, 0xE1),
        (0xE3, 0xED),
    ];
}

/// The place of the next character from `position` on that an IRI may not hold everywhere or that needs a look, or the length
/// of the text.
#[inline]
fn next_suspect(text: &str, position: usize) -> usize {
    position + class_run::<UsualInIri>(text.as_bytes().split_at(position).1)
}

/// The text with the octets of each character that an IRI may not hold at its place written as `%HH`. It is borrowed when
/// there is none.
pub(super) fn escaped(text: &str) -> Cow<'_, str> {
    let mut position = next_suspect(text, 0);
    if position == text.len() {
        return Cow::Borrowed(text);
    }
    // A query goes from the first question mark to the first number sign.
    let query_end = text.find('#').unwrap_or(text.len());
    let query_start = text.split_at(query_end).0.find('?').unwrap_or(query_end);
    let mut escaped = String::new();
    let mut copied = 0;
    while let Some(suspect) = text.split_at(position).1.chars().next() {
        let next = position + suspect.len_utf8();
        let is_allowed = match place_of(suspect) {
            Place::Anywhere => true,
            Place::Query => (query_start..query_end).contains(&position),
            Place::Nowhere => false,
        };
        if !is_allowed {
            escaped.push_str(text.split_at(position).0.split_at(copied).1);
            escaped.extend(percent_encoded(suspect));
            copied = next;
        }
        position = next_suspect(text, next);
    }
    if copied == 0 {
        return Cow::Borrowed(text);
    }
    escaped.push_str(text.split_at(copied).1);
    Cow::Owned(escaped)
}

#[cfg(test)]
mod tests;
