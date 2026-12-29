//! `xs:language`.

use crate::{
    kernel::{byte_class::ByteClass, class_marks::class_marks, padding::padded},
    scan::fault::{Expected, Fault},
    text::{NormalizedString, Token, XmlString},
    text_value::text_type,
    xsd_type::total_cmp,
};
use alloc::string::String;

/// A value of `xs:language`, a language tag such as `en-US` (XSD 1.1 Part 2 section 3.4.3).
///
/// Only the shape is checked. A tag is one to eight letters, followed by any number of groups of a hyphen and one to
/// eight letters or digits. The datatype doesn't say whether BCP 47 allows the tag or whether its parts are registered.
/// Values are case-sensitive, so `en` and `EN` differ.
///
/// ```
/// use xsd_rs::text::Language;
///
/// let language: Language = xsd_rs::parse("zh-Hant-TW")?;
/// assert_eq!(language, "zh-Hant-TW");
/// assert!(xsd_rs::parse::<Language>("en_US").is_err());
/// assert!(xsd_rs::parse::<Language>("1a-DE").is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Language(String);

/// The most characters of a part of a language tag.
const LONGEST: usize = 8;

/// Checks a literal, one to eight letters and then any number of parts of one to eight letters or digits, each after a
/// hyphen.
#[inline]
fn check(literal: &str) -> Result<(), Fault> {
    let is_usual = match literal.len() {
        // A tag of two or three letters is read before a word is filled with it.
        0..=3 => false,
        4..=8 => is_tag_in_a_word(literal),
        _ => is_short_tag(literal),
    };
    if is_usual { Ok(()) } else { scan(literal) }
}

/// Whether the text is a language tag of up to eight characters, no part of which can be too long.
#[inline]
fn is_tag_in_a_word(literal: &str) -> bool {
    /// The high bit of each byte.
    const HIGH: u64 = each(0x80);
    /// A word with this byte at each place.
    const fn each(byte: u8) -> u64 {
        u64::from_le_bytes([byte; 8])
    }
    /// The high bit of each byte that is in a range of ASCII characters, when all are below 0x80.
    ///
    /// A sum has that bit where the byte is at least as large as a character, and no sum carries.
    #[inline]
    fn in_range<const FIRST: u8, const LAST: u8>(bytes: u64) -> u64 {
        let is_from_first = bytes.wrapping_add(const { each(0x80 - FIRST) });
        let is_behind_last = bytes.wrapping_add(const { each(0x7F - LAST) });
        is_from_first & !is_behind_last & HIGH
    }
    let bytes = literal.as_bytes();
    let Some(last) = bytes.len().checked_sub(1) else {
        return false;
    };
    let text = padded(bytes).0;
    let small = text | const { each(0x20) };
    let letters = in_range::<b'a', b'z'>(small);
    let digits = in_range::<b'0', b'9'>(text);
    let hyphens = in_range::<b'-', b'-'>(text);
    let whole = HIGH >> (8 * (7 - last));
    let end = 0x80 << (8 * last);
    // A part is missing where a hyphen stands at the start, at the end, or behind another one.
    let has_empty_part = hyphens & (hyphens << 8 | 0x80 | end) != 0;
    // The first part ends below the lowest hyphen, and has no digit.
    let first_part = hyphens ^ hyphens.wrapping_sub(1);
    text & HIGH == 0 && letters | digits | hyphens == whole && !has_empty_part && digits & first_part == 0
}

/// The letters and digits of ASCII.
struct LettersAndDigits;

impl ByteClass for LettersAndDigits {
    const RANGES: &'static [(u8, u8)] = &[(b'0', b'9'), (b'A', b'Z'), (b'a', b'z')];
}

/// The digits of ASCII.
struct Digits;

impl ByteClass for Digits {
    const RANGES: &'static [(u8, u8)] = &[(b'0', b'9')];
}

/// The hyphen.
struct Hyphen;

impl ByteClass for Hyphen {
    const RANGES: &'static [(u8, u8)] = &[(b'-', b'-')];
}

/// Whether the text is a language tag of fewer than 32 characters. `false` says nothing about a longer one.
#[inline]
fn is_short_tag(literal: &str) -> bool {
    let bytes = literal.as_bytes();
    let Some(behind) = u32::try_from(bytes.len()).ok().and_then(|length| u32::MAX.checked_shl(length)) else {
        return false;
    };
    let (Some(others), Some(no_digits), Some(no_hyphens)) = (
        class_marks::<LettersAndDigits>(bytes),
        class_marks::<Digits>(bytes),
        class_marks::<Hyphen>(bytes),
    ) else {
        return false;
    };
    let (members, digits, hyphens) = (!others, !no_digits, !no_hyphens);
    // Each part ends at a hyphen or at the end of the text, and starts at the text or behind a hyphen.
    let ends = hyphens | behind & behind.wrapping_neg();
    let has_empty_part = ends & (ends << 1 | 1) != 0;
    // A bit stays for each place from which nine letters or digits go on.
    let two = members & members >> 1;
    let four = two & two >> 2;
    let nine = four & four >> 4 & members >> 8;
    // The bits up to the first end.
    let first_part = ends ^ ends.wrapping_sub(1);
    others == hyphens | behind && !has_empty_part && nine == 0 && digits & first_part == 0
}

/// Checks a literal, one to eight letters and then any number of parts of one to eight letters or digits, each after a
/// hyphen.
fn scan(literal: &str) -> Result<(), Fault> {
    // The number of characters of the part that is read, and whether it is the first one.
    let (mut length, mut is_first) = (0, true);
    for (position, &byte) in literal.as_bytes().iter().enumerate() {
        if byte == b'-' && length > 0 {
            (length, is_first) = (0, false);
        } else if length < LONGEST && (byte.is_ascii_alphabetic() || !is_first && byte.is_ascii_digit()) {
            length += 1;
        } else {
            let reason = reason(byte, length, is_first);
            return Err(Fault { position, reason }.within(literal));
        }
    }
    if length > 0 {
        Ok(())
    } else {
        Err(Fault {
            position: literal.len(),
            reason: start_of_part(is_first),
        })
    }
}

/// Why `byte` cannot follow so many characters of a part.
#[cold]
fn reason(byte: u8, length: usize, is_first: bool) -> Expected {
    if length == 0 {
        start_of_part(is_first)
    } else if !byte.is_ascii_alphanumeric() {
        Expected::Language
    } else if length == LONGEST {
        Expected::SubtagLength
    } else {
        // Only a digit is refused here, and only the first part has none.
        Expected::Letter
    }
}

/// What a part starts with.
fn start_of_part(is_first: bool) -> Expected {
    if is_first { Expected::Letter } else { Expected::LetterOrDigit }
}

text_type! {
    Language as Language, check, from [XmlString, NormalizedString, Token], into [Token, NormalizedString, XmlString];
}

total_cmp! {
    text::Language: "fr", "en";
}

#[cfg(test)]
mod tests {
    use crate::{
        scan::fault::{Expected, Fault},
        text::language::{check, scan},
    };
    use alloc::{format, string::String, vec};

    #[test]
    fn a_fault_is_where_no_tag_goes_on() {
        for literal in ["en", "zh-Hant-TW", "x-klingon", "abcdefgh-12345678"] {
            assert_eq!(check(literal), Ok(()), "{literal:?}");
        }
        let cases = [
            ("", 0, Expected::Letter),
            ("-en", 0, Expected::Letter),
            ("e1", 1, Expected::Letter),
            ("en_US", 2, Expected::Language),
            ("abcdefghi", 8, Expected::SubtagLength),
            ("abcdefgh1", 8, Expected::SubtagLength),
            ("abcdefg1", 7, Expected::Letter),
            ("en-", 3, Expected::LetterOrDigit),
            ("en--US", 3, Expected::LetterOrDigit),
            ("en-abcdefghi", 11, Expected::SubtagLength),
            ("en-U S", 4, Expected::Language),
        ];
        for (literal, position, reason) in cases {
            assert_eq!(check(literal), Err(Fault { position, reason }), "{literal:?}");
        }
    }

    #[test]
    fn a_short_tag_is_what_the_scanner_accepts() {
        // Parts of zero to nine characters, with a digit or another character at each place of them.
        let mut parts = vec![String::new()];
        for length in 1..=9 {
            parts.push("x".repeat(length));
            for other in ["7", "-", "_", " ", "@", "[", "\0", "é"] {
                parts.extend([0, length / 2, length - 1].map(|place| format!("{}{other}{}", "x".repeat(place), "x".repeat(length - 1 - place))));
            }
        }
        for first in &parts {
            assert_eq!(check(first), scan(first), "{first:?}");
            for second in &parts {
                for tag in [
                    format!("{first}-{second}"),
                    format!("{first}-abcdefgh-{second}"),
                    format!("ab-{first}-{second}-12345678"),
                ] {
                    assert_eq!(check(&tag), scan(&tag), "{tag:?}");
                }
            }
        }
    }
}
