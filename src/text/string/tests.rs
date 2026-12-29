use crate::{
    scan::fault::{Expected, Fault},
    text::string::{normalized_string, token},
    xml_chars::{is_char, string},
};
use alloc::{format, string::String};

/// The first fault of a text that XML and the datatype allow character by character.
///
/// `is_token` adds the rule about spaces, which is that a word starts at the start and behind each space.
fn first_fault(text: &str, allows_line_breaks: bool, is_token: bool) -> Result<(), Fault> {
    let mut is_behind_space = is_token;
    for (position, character) in text.char_indices() {
        let reason = match character {
            ' ' if is_behind_space => Expected::Word,
            '\t' | '\n' | '\r' if !allows_line_breaks => Expected::LineBreak,
            other if !is_char(other) => Expected::XmlCharacter,
            other => {
                is_behind_space = is_token && other == ' ';
                continue;
            }
        };
        return Err(Fault { position, reason });
    }
    if is_behind_space && !text.is_empty() {
        let (position, reason) = (text.len(), Expected::Word);
        return Err(Fault { position, reason });
    }
    Ok(())
}

/// Compares the three scanners with the rules read character by character.
fn compare(text: &str) {
    assert_eq!(string(text), first_fault(text, true, false), "{text:?}");
    assert_eq!(normalized_string(text), first_fault(text, false, false), "{text:?}");
    assert_eq!(token(text), first_fault(text, false, true), "{text:?}");
}

#[test]
fn every_text_of_a_few_characters_has_its_first_fault() {
    // The texts stand behind others of about one, two and five blocks, two of them with characters that start with 0xEF.
    let fronts = [
        "",
        "one two three f",
        "one two \u{ff21}\u{fffd} three four fi",
        "one\u{3042} two three four five six seven eight nine ten eleven twelve thirteen fourt",
    ];
    let pieces = [" ", "\t", "\n", "\u{1}", "a", "é", "\u{ff21}", "\u{fffd}", "\u{ffff}", "\u{10ffff}"];
    for length in 0..=5 {
        for number in 0..10_usize.pow(length) {
            let text = (0..length).map(|place| pieces[number / 10_usize.pow(place) % 10]).collect::<String>();
            for front in fronts {
                compare(&format!("{front}{text}"));
            }
        }
    }
}

#[test]
fn every_character_counts_the_same_at_each_place_of_a_long_text() {
    for (place, character) in ('\0'..=char::MAX).enumerate() {
        compare(&format!("one\u{ff21} two three {}{character} four five six seven", "x".repeat(place % 17)));
        compare(&format!("one two three {}{character}x four five six seven", "x".repeat(place % 17)));
    }
}

#[test]
fn a_normalized_string_is_refused_at_its_first_line_break() {
    assert_eq!(normalized_string(" a  b \u{85}\u{ff21}"), Ok(()));
    for (literal, position, reason) in [
        ("a\tb", 1, Expected::LineBreak),
        ("é\r", 2, Expected::LineBreak),
        ("a\0\n", 1, Expected::XmlCharacter),
    ] {
        assert_eq!(normalized_string(literal), Err(Fault { position, reason }), "{literal:?}");
    }
}

#[test]
fn a_token_is_refused_where_no_word_starts_after_a_space() {
    for literal in ["", "a", "a b c", "a\u{a0}\u{3000}"] {
        assert_eq!(token(literal), Ok(()), "{literal:?}");
    }
    let cases = [
        (" ", 0, Expected::Word),
        (" a", 0, Expected::Word),
        ("a ", 2, Expected::Word),
        ("a  b", 2, Expected::Word),
        ("a \tb", 2, Expected::LineBreak),
        ("a\nb", 1, Expected::LineBreak),
        ("a \u{ffff}", 2, Expected::XmlCharacter),
    ];
    for (literal, position, reason) in cases {
        assert_eq!(token(literal), Err(Fault { position, reason }), "{literal:?}");
    }
}

#[test]
fn two_spaces_are_found_at_every_distance_from_an_open_character() {
    // The characters behind one that needs a look are checked one by one for a while, and then by a kernel again.
    for distance in 0..200 {
        for spaces in [" ", "  "] {
            compare(&format!("\u{ffc6}{}{spaces}b", "a".repeat(distance)));
            compare(&format!("\u{ffc6}{}{spaces}b", "\u{ffc6}".repeat(distance)));
        }
    }
}
