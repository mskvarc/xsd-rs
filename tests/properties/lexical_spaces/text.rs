//! The strings, `xs:language` and `xs:anyURI` (XSD 1.1 Part 2 sections 3.3.1, 3.3.17 and 3.4.1 to 3.4.3).

use crate::{generator::sequences, lexical_spaces::assert_lexical_space};
use xsd_rs::{
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// The characters that XML 1.0 allows, without the tab, the line feed, the carriage return and the space.
pub(super) const VISIBLE: &str = r"\x21-\x{D7FF}\x{E000}-\x{FFFD}\x{10000}-\x{10FFFF}";

/// Texts with whitespace, with characters that XML refuses, and with characters that look like either.
fn texts() -> Vec<String> {
    let fragments = [
        "a",
        "é",
        " ",
        "  ",
        "\t",
        "\n",
        "\r",
        "\0",
        "\u{1f}",
        "\u{85}",
        "\u{a0}",
        "\u{ff21}",
        "\u{fffd}",
        "\u{fffe}",
        "\u{ffff}",
        "\u{1ffff}",
        "word and word",
    ];
    sequences(&fragments, 4, 20_000, 12)
}

#[test]
fn string_and_any_uri() {
    let texts = texts();
    let expression = format!(r"[\t\n\r\x20{VISIBLE}]*");
    assert_lexical_space::<XmlString>(&expression, &texts);
    assert_lexical_space::<AnyUri>(&expression, &texts);
}

#[test]
fn normalized_string() {
    assert_lexical_space::<NormalizedString>(&format!(r"[\x20{VISIBLE}]*"), &texts());
}

#[test]
fn token() {
    assert_lexical_space::<Token>(&format!("([{VISIBLE}]+( [{VISIBLE}]+)*)?"), &texts());
}

#[test]
fn language() {
    let texts = sequences(&["a", "Z", "q", "0", "9", "-", "é", " ", "abcdefgh", "abcdefg"], 4, 50_000, 8);
    assert_lexical_space::<Language>("[a-zA-Z]{1,8}(-[a-zA-Z0-9]{1,8})*", &texts);
}
