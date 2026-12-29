//! The characters of XML 1.0 (Fifth Edition) and the names made of them, with those of Namespaces in XML 1.0 (Third
//! Edition).

use crate::{
    kernel::{
        byte_class::{ByteClass, is_member, is_pair},
        class_run::{class_run, is_run},
    },
    scan::fault::{Expected, Fault},
};

pub(crate) mod names;

/// Whether XML 1.0 allows the character, `Char` (XML 1.0 section 2.2, production 2).
pub(crate) const fn is_char(character: char) -> bool {
    matches!(character, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
}

/// The four characters of whitespace (XML 1.0 section 2.3, production 3).
pub(crate) const WHITE_SPACE: [char; 4] = ['\t', '\n', '\r', ' '];

/// Whether the byte is a tab, a line feed or a carriage return, the whitespace that is no space.
pub(crate) const fn is_line_break(byte: u8) -> bool {
    matches!(byte, b'\t' | b'\n' | b'\r')
}

/// Whether the byte is one of [`WHITE_SPACE`].
pub(crate) const fn is_white_space(byte: u8) -> bool {
    byte == b' ' || is_line_break(byte)
}

/// Everything but the control characters up to the carriage return, the last one of whitespace among them.
pub(crate) struct NoLineBreaks;

impl ByteClass for NoLineBreaks {
    const RANGES: &'static [(u8, u8)] = &[(b'\r' + 1, 0xFF)];
}

/// The same without two spaces in a row.
pub(crate) struct SingleSpaces;

impl ByteClass for SingleSpaces {
    const RANGES: &'static [(u8, u8)] = NoLineBreaks::RANGES;
    const PAIRS: &'static [(u8, (u8, u8))] = &[(b' ', (b' ', b' '))];
}

/// The number of bytes at the start of the text up to the first whitespace that ends a run of the class `C`.
#[inline]
pub(crate) fn length_before_white_space<C: ByteClass>(text: &str) -> usize {
    let run = class_run::<C>(text.as_bytes());
    match text.as_bytes().get(run) {
        Some(byte) if !is_white_space(*byte) => length_behind_control_character::<C>(text, run),
        Some(_) | None => run,
    }
}

/// The same from the byte offset `start` on, where a control character stands that the class leaves out and that is no
/// whitespace.
///
/// XML allows none of these, so such a text is read byte by byte up to the whitespace.
#[cold]
#[inline(never)]
fn length_behind_control_character<C: ByteClass>(text: &str, start: usize) -> usize {
    let mut before = 0;
    let ends_run = |byte: &u8| {
        let is_end = is_white_space(*byte) && (!is_member::<C>(*byte) || is_pair::<C>(before, *byte));
        before = *byte;
        is_end
    };
    text.as_bytes()
        .split_at(start)
        .1
        .iter()
        .position(ends_run)
        .map_or(text.len(), |length| start + length)
}

/// The characters of `NameChar` as ranges, each with its first and its last character (XML 1.0 section 2.3, production 4a).
///
/// Those of `NameStartChar` stand before those that `NameChar` adds. The two largest ranges are the first ones, because a
/// character is looked up in this order.
pub(crate) static NAME_CHARS: [(char, char); 22] = [
    ('\u{3001}', '\u{d7ff}'),
    ('\u{10000}', '\u{effff}'),
    (':', ':'),
    ('A', 'Z'),
    ('_', '_'),
    ('a', 'z'),
    ('\u{c0}', '\u{d6}'),
    ('\u{d8}', '\u{f6}'),
    ('\u{f8}', '\u{2ff}'),
    ('\u{370}', '\u{37d}'),
    ('\u{37f}', '\u{1fff}'),
    ('\u{200c}', '\u{200d}'),
    ('\u{2070}', '\u{218f}'),
    ('\u{2c00}', '\u{2fef}'),
    ('\u{f900}', '\u{fdcf}'),
    ('\u{fdf0}', '\u{fffd}'),
    ('-', '-'),
    ('.', '.'),
    ('0', '9'),
    ('\u{b7}', '\u{b7}'),
    ('\u{300}', '\u{36f}'),
    ('\u{203f}', '\u{2040}'),
];

/// The characters of `NameStartChar` as ranges (XML 1.0 section 2.3, production 4).
pub(crate) static NAME_START_CHARS: &[(char, char)] = NAME_CHARS.split_at(16).0;

/// Whether one of the ranges has the character.
const fn is_in(mut ranges: &[(char, char)], character: char) -> bool {
    while let [(first, last), others @ ..] = ranges {
        if *first <= character && character <= *last {
            return true;
        }
        ranges = others;
    }
    false
}

/// Whether a name can start with the character, `NameStartChar`.
pub(crate) const fn is_name_start_char(character: char) -> bool {
    is_in(NAME_START_CHARS, character)
}

/// Whether a name can hold the character, `NameChar`.
pub(crate) const fn is_name_char(character: char) -> bool {
    is_in(&NAME_CHARS, character)
}

/// A kind of text, by the characters that a kernel goes over in it.
pub(crate) trait TextKind {
    /// Nearly all of its characters, by the first byte of each.
    type Usual: ByteClass;
    /// All of its characters but a few, which takes a kernel longer. The text behind the first character that is not a usual
    /// one is read with this class.
    type Most: ByteClass;

    /// Checks a character of the text at its byte offset, one that a class leaves open or one near it.
    fn check(text: &str, position: usize, character: char) -> Result<(), Fault>;
}

/// Everything but the control characters of ASCII and what starts with the byte 0xEF, which U+FFFE and U+FFFF do.
pub(crate) struct NoControls;

impl ByteClass for NoControls {
    const RANGES: &'static [(u8, u8)] = NO_CONTROLS;
}

/// The ranges of [`NoControls`].
pub(crate) const NO_CONTROLS: &[(u8, u8)] = &[(b' ', 0xEE), (0xF0, 0xFF)];

/// The first two bytes of the characters from U+FFC0 to U+FFFF, the last two of which XML refuses.
pub(crate) const LAST_OF_PLANE: (u8, (u8, u8)) = (0xEF, (0xBF, 0xBF));

/// Any text that XML allows.
struct AnyText;

impl TextKind for AnyText {
    type Usual = NoControls;
    type Most = AllowedControls;

    fn check(_: &str, position: usize, character: char) -> Result<(), Fault> {
        self::character(position, character)
    }
}

/// Everything but the control characters of ASCII that XML refuses, and with a look at the last characters of the plane.
struct AllowedControls;

impl ByteClass for AllowedControls {
    const RANGES: &'static [(u8, u8)] = &[(b'\t', b'\n'), (b'\r', b'\r'), (b' ', 0xFF)];
    const PAIRS: &'static [(u8, (u8, u8))] = &[LAST_OF_PLANE];
}

/// Checks a string of the characters that XML allows, `Char*`.
#[inline]
pub(crate) fn string(literal: &str) -> Result<(), Fault> {
    characters::<AnyText>(literal)
}

/// Checks the characters of a text. The fault is that of the first one that its kind refuses.
#[inline]
pub(crate) fn characters<T: TextKind>(text: &str) -> Result<(), Fault> {
    if is_run::<T::Usual>(text.as_bytes()) {
        Ok(())
    } else {
        unusual_characters::<T>(text)
    }
}

/// The same for a text with a character that the first class of its kind leaves open.
///
/// A control character at the start is refused without a search. The search is a function of its own, because it needs more
/// registers than this answer.
#[inline(never)]
fn unusual_characters<T: TextKind>(text: &str) -> Result<(), Fault> {
    if let Some(first @ ..b' ') = text.bytes().next() {
        T::check(text, 0, char::from(first))?;
    }
    characters_behind_the_first::<T>(text)
}

/// The same for a text that does not start with a control character that is refused.
#[inline(never)]
fn characters_behind_the_first<T: TextKind>(text: &str) -> Result<(), Fault> {
    let start = class_run::<T::Usual>(text.as_bytes());
    open_characters::<T::Most, Fault>(text, start, |position, character| T::check(text, position, character))
}

/// Goes over the characters of a text from the byte offset `next` on, where the class leaves one open.
///
/// `check` gets the byte offset of each character that the class leaves open and the character, and those of others near it. A
/// kernel takes about as long to start as a few characters take one by one. So behind a run that ended soon the next
/// characters go to `check` too, and no text starts a kernel for each of its characters.
pub(crate) fn open_characters<C: ByteClass, E>(text: &str, mut next: usize, check: impl Fn(usize, char) -> Result<(), E>) -> Result<(), E> {
    /// The least and the most characters that are checked one by one before a kernel is asked again.
    const LEAST: usize = 4;
    const MOST: usize = 64;
    let mut singly = LEAST;
    loop {
        let mut characters = text.split_at(next).1.chars();
        let (mut left, mut is_behind_space) = (singly, false);
        // A kernel does not see the space before its text, and two of them can be a pair.
        while left > 0 || is_behind_space {
            let Some(character) = characters.next() else {
                return Ok(());
            };
            check(next, character)?;
            next += character.len_utf8();
            is_behind_space = character == ' ';
            left = left.saturating_sub(1);
        }
        let rest = characters.as_str();
        let run = run_of_characters::<C>(rest);
        next += run;
        singly = if run < MOST { (4 * singly).min(MOST) } else { LEAST };
    }
}

/// The number of bytes at the start of the text up to the first character that the class leaves open.
#[inline]
fn run_of_characters<C: ByteClass>(text: &str) -> usize {
    let run = class_run::<C>(text.as_bytes());
    // A pair ends the run behind the first byte of its character.
    if text.is_char_boundary(run) { run } else { run - 1 }
}

/// Checks that XML allows the character at `position`.
pub(crate) fn character(position: usize, character: char) -> Result<(), Fault> {
    if is_char(character) {
        Ok(())
    } else {
        Err(Fault {
            position,
            reason: Expected::XmlCharacter,
        })
    }
}

#[cfg(test)]
mod tests;
