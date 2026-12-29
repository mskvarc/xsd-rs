//! The names of XML 1.0 (Fifth Edition) and of Namespaces in XML 1.0 (Third Edition).

use crate::{
    kernel::{
        byte_class::{ByteClass, has, is_member},
        class_marks::class_marks,
        class_run::{class_run, is_run},
    },
    scan::fault::{Expected, Fault},
    xml_chars::{is_name_char, is_name_start_char, open_characters, run_of_characters},
};

/// A kind of name, by the characters that a kernel finds in it.
trait NameKind {
    /// Its characters of ASCII.
    type Ascii: ByteClass;
    /// Those and the ones beyond ASCII whose first byte only starts characters of a name. The bytes behind the first one are
    /// in the class, and three pairs of bytes stand for exceptions, which are U+00D7, U+00F7 and U+3000 to U+303F.
    type Usual: ByteClass;
}

/// A `Name` or an `Nmtoken`.
struct WithColon;

impl NameKind for WithColon {
    type Ascii = AsciiWithColon;
    type Usual = UsualWithColon;
}

/// An `NCName`.
struct WithoutColon;

impl NameKind for WithoutColon {
    type Ascii = AsciiWithoutColon;
    type Usual = UsualWithoutColon;
}

/// [`NameKind::Ascii`] of a name that may have a colon.
struct AsciiWithColon;

impl ByteClass for AsciiWithColon {
    const RANGES: &'static [(u8, u8)] = USUAL_WITH_COLON.split_at(5).0;
}

/// [`NameKind::Usual`] of a name that may have a colon.
struct UsualWithColon;

impl ByteClass for UsualWithColon {
    const RANGES: &'static [(u8, u8)] = USUAL_WITH_COLON;
    const PAIRS: &'static [(u8, (u8, u8))] = EXCEPTIONS;
}

/// [`NameKind::Ascii`] of a name without a colon.
struct AsciiWithoutColon;

impl ByteClass for AsciiWithoutColon {
    const RANGES: &'static [(u8, u8)] = USUAL_WITHOUT_COLON.split_at(5).0;
}

/// [`NameKind::Usual`] of a name without a colon.
struct UsualWithoutColon;

impl ByteClass for UsualWithoutColon {
    const RANGES: &'static [(u8, u8)] = USUAL_WITHOUT_COLON;
    const PAIRS: &'static [(u8, (u8, u8))] = EXCEPTIONS;
}

/// The ranges of [`UsualWithColon`], those of ASCII first.
const USUAL_WITH_COLON: &[(u8, u8)] = &[
    (b'-', b'.'),
    (b'0', b':'),
    (b'A', b'Z'),
    (b'_', b'_'),
    (b'a', b'z'),
    (0x80, 0xC1),
    (0xC3, 0xCC),
    (0xCE, 0xE1),
    (0xE3, 0xED),
    (0xF0, 0xF2),
];

/// The ranges of [`UsualWithoutColon`], those of ASCII first.
const USUAL_WITHOUT_COLON: &[(u8, u8)] = &[
    (b'-', b'.'),
    (b'0', b'9'),
    (b'A', b'Z'),
    (b'_', b'_'),
    (b'a', b'z'),
    (0x80, 0xC1),
    (0xC3, 0xCC),
    (0xCE, 0xE1),
    (0xE3, 0xED),
    (0xF0, 0xF2),
];

/// The first two bytes of characters that no name has or that need a look, although their first byte is in the class.
const EXCEPTIONS: &[(u8, (u8, u8))] = &[(0xC3, (0x97, 0x97)), (0xC3, (0xB7, 0xB7)), (0xE3, (0x80, 0x80))];

/// Checks a `Name` (XML 1.0 section 2.3, production 5).
pub(crate) fn name(literal: &str) -> Result<(), Fault> {
    let end = leading_name::<WithColon>(literal);
    end.and_then(|end| ends_at(literal, end)).map_err(|fault| fault.within(literal))
}

/// Checks an `NCName`, a `Name` without a colon (Namespaces in XML 1.0 section 3, production 4).
pub(crate) fn nc_name(literal: &str) -> Result<(), Fault> {
    name_without_colon(literal).map_err(|fault| fault.within(literal))
}

/// Checks a text that is an `NCName` or the local part of a longer literal.
fn name_without_colon(text: &str) -> Result<(), Fault> {
    let end = leading_name::<WithoutColon>(text)?;
    ends_at(text, end)
}

/// Checks an `Nmtoken`, one character of a name or more (XML 1.0 section 2.3, production 7).
pub(crate) fn nm_token(literal: &str) -> Result<(), Fault> {
    match name_chars::<WithColon>(literal) {
        0 => Err(refused_at(literal, 0)),
        end => ends_at(literal, end),
    }
    .map_err(|fault| fault.within(literal))
}

/// Name tokens of ASCII with a space between each two.
struct UsualNmTokens;

impl ByteClass for UsualNmTokens {
    const RANGES: &'static [(u8, u8)] = &[(b' ', b' '), (b'-', b'.'), (b'0', b':'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z')];
    const PAIRS: &'static [(u8, (u8, u8))] = &[(b' ', (b' ', b' '))];
}

/// Names of ASCII without a colon and with a space between each two. No name starts with a character up to the digits.
struct UsualNcNames;

impl ByteClass for UsualNcNames {
    const RANGES: &'static [(u8, u8)] = &[(b' ', b' '), (b'-', b'.'), (b'0', b'9'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z')];
    const PAIRS: &'static [(u8, (u8, u8))] = &[(b' ', (b' ', b'9'))];
}

/// Whether the text is a list of name tokens of ASCII. `false` says nothing about another text.
#[inline]
pub(crate) fn are_usual_nm_tokens(literal: &str) -> bool {
    let is_edge = |byte: Option<&u8>| byte.is_none_or(|byte| *byte == b' ');
    let bytes = literal.as_bytes();
    !is_edge(bytes.first()) && !is_edge(bytes.last()) && is_run::<UsualNmTokens>(bytes)
}

/// Whether the text is a list of names of ASCII without a colon. `false` says nothing about another text.
#[inline]
pub(crate) fn are_usual_nc_names(literal: &str) -> bool {
    let bytes = literal.as_bytes();
    starts_with_letter(literal) && bytes.last() != Some(&b' ') && is_run::<UsualNcNames>(bytes)
}

/// Whether the first byte is a letter of ASCII or `_`, one of which nearly every name starts with.
#[inline]
fn starts_with_letter(text: &str) -> bool {
    matches!(text.as_bytes().first(), Some(b'A'..=b'Z' | b'_' | b'a'..=b'z'))
}

/// Splits a `QName` into its prefix and its local part (Namespaces in XML 1.0 section 4, production 7).
#[inline]
pub(crate) fn q_name(literal: &str) -> Result<(Option<&str>, &str), Fault> {
    match parts_of_usual_name(literal) {
        Some(parts) => Ok(parts),
        None => parts_of_name(literal).map_err(|fault| fault.within(literal)),
    }
}

/// The parts of a `QName` of at most 32 characters of ASCII whose parts start with a letter or `_`. `None` for every other
/// text.
#[inline]
fn parts_of_usual_name(literal: &str) -> Option<(Option<&str>, &str)> {
    let outside = class_marks::<AsciiWithoutColon>(literal.as_bytes())?;
    let first = outside.trailing_zeros() as usize;
    if first == literal.len() {
        return starts_with_letter(literal).then_some((None, literal));
    }
    let (prefix, rest) = literal.split_at_checked(first)?;
    let local_part = rest.strip_prefix(':')?;
    // The next mark behind the one of the colon is the end of the text.
    let second = (outside & outside.wrapping_sub(1)).trailing_zeros() as usize;
    (second == literal.len() && starts_with_letter(prefix) && starts_with_letter(local_part)).then_some((Some(prefix), local_part))
}

/// The prefix and the local part of a `QName`. A fault is about the place alone.
#[inline(never)]
fn parts_of_name(literal: &str) -> Result<(Option<&str>, &str), Fault> {
    let (first, rest) = literal.split_at(leading_name::<WithoutColon>(literal)?);
    let Some(local_part) = rest.strip_prefix(':') else {
        ends_at(literal, first.len())?;
        return Ok((None, first));
    };
    name_without_colon(local_part).map_err(|fault| Fault {
        position: fault.position + first.len() + 1,
        ..fault
    })?;
    Ok((Some(first), local_part))
}

/// The length of the longest name at the start of the text.
#[inline]
fn leading_name<N: NameKind>(text: &str) -> Result<usize, Fault> {
    // The first byte decides about nearly every name, and to look into all ranges takes longer.
    match text.as_bytes().first() {
        Some(b'A'..=b'Z' | b'_' | b'a'..=b'z') => Ok(name_chars::<N>(text)),
        // All characters that start with one of these bytes can start a name.
        Some(0xC4..=0xCB | 0xCE..=0xE1 | 0xE4..=0xED | 0xF0..=0xF2) => Ok(name_chars_from::<N>(text, 0)),
        Some(_) | None => match text.chars().next() {
            Some(first) if is_name_start_char(first) && (first != ':' || const { has::<N::Ascii>(b':') }) => Ok(name_chars_from::<N>(text, 0)),
            Some(_) | None => Err(Fault {
                position: 0,
                reason: Expected::NameStart,
            }),
        },
    }
}

/// The number of bytes at the start of the text that hold only characters of a name.
#[inline]
fn name_chars<N: NameKind>(text: &str) -> usize {
    let ascii = class_run::<N::Ascii>(text.as_bytes());
    if ascii == text.len() || text.as_bytes().get(ascii).is_some_and(u8::is_ascii) {
        ascii
    } else {
        name_chars_from::<N>(text, ascii)
    }
}

/// The same for a text whose first `start` bytes hold characters of a name, and whose next one is beyond ASCII.
#[inline(never)]
fn name_chars_from<N: NameKind>(text: &str, start: usize) -> usize {
    let start = start + run_of_characters::<N::Usual>(text.split_at(start).1);
    if start == text.len() {
        return start;
    }
    let belongs = |character: char| match u8::try_from(character) {
        Ok(byte) if byte.is_ascii() => is_member::<N::Ascii>(byte),
        Ok(_) | Err(_) => is_name_char(character),
    };
    let check = |place, character| if belongs(character) { Ok(()) } else { Err(place) };
    // The first character that does not belong to the name is the end of it.
    open_characters::<N::Usual, usize>(text, start, check).map_or_else(|end| end, |()| text.len())
}

/// Checks that a literal ends where the name in it does.
fn ends_at(literal: &str, end: usize) -> Result<(), Fault> {
    if end == literal.len() { Ok(()) } else { Err(refused_at(literal, end)) }
}

/// The fault of the character at `position`, which is none of the name.
#[cold]
fn refused_at(literal: &str, position: usize) -> Fault {
    let reason = if literal.as_bytes().get(position) == Some(&b':') {
        Expected::Colon
    } else {
        Expected::NameCharacter
    };
    Fault { position, reason }
}

#[cfg(test)]
mod tests;
