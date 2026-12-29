use crate::uri::legacy_extended::escaped;
use alloc::{borrow::Cow, format, string::String};
use core::fmt::Write;
use iri_rs::IriRef;

/// The octets of a character, each as LEIRI section 4 writes it.
fn octets(character: char) -> String {
    let mut text = String::new();
    for octet in character.encode_utf8(&mut [0; 4]).bytes() {
        write!(text, "%{octet:02X}").unwrap();
    }
    text
}

/// Whether the character is a delimiter of the grammar, which is kept wherever it stands, or the start of an escape.
fn is_delimiter(character: char) -> bool {
    matches!(character, '%' | '[' | ']' | '#' | '?')
}

/// The bidirectional formatting characters, which RFC 3987 forbids in section 4.1 and not in its grammar.
fn is_directional(character: char) -> bool {
    matches!(character, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}')
}

#[test]
fn every_code_point_that_the_grammar_of_an_iri_refuses_is_escaped() {
    for (start, end) in [("a", "b"), ("?a", "b")] {
        for character in ('\0'..=char::MAX).filter(|character| !is_delimiter(*character)) {
            let text = format!("{start}{character}{end}");
            let is_kept = IriRef::parse(text.as_str()).is_ok() && !is_directional(character);
            let expected = if is_kept {
                text.clone()
            } else {
                format!("{start}{}{end}", octets(character))
            };
            let found = escaped(&text);
            assert_eq!(found, expected, "U+{:04X} behind {start:?}", u32::from(character));
            assert_eq!(matches!(found, Cow::Borrowed(_)), is_kept);
            assert!(IriRef::parse(&*found).is_ok(), "{found:?}");
        }
    }
}

#[test]
fn a_private_character_stays_in_the_query_alone() {
    for (text, expected) in [
        (
            "\u{e000}?\u{e000}?\u{e000}#\u{e000}?\u{e000}",
            "%EE%80%80?\u{e000}?\u{e000}#%EE%80%80?%EE%80%80",
        ),
        ("a#?\u{f8ff}", "a#?%EF%A3%BF"),
        ("?\u{10fffd} ", "?\u{10fffd}%20"),
    ] {
        assert_eq!(escaped(text), expected, "{text:?}");
    }
}

#[test]
fn the_text_between_two_escapes_is_kept() {
    for (text, expected) in [
        ("", ""),
        (" ", "%20"),
        ("  a  ", "%20%20a%20%20"),
        ("a b\u{e9}\u{2030}<c>", "a%20b\u{e9}\u{2030}%3Cc%3E"),
        ("%zz %20", "%zz%20%20"),
    ] {
        assert_eq!(escaped(text), expected, "{text:?}");
    }
}
