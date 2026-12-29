//! `xs:string`, `xs:normalizedString` and `xs:token`.

use crate::{literals::fault_of_text, registry::assert_countless_without_order, text_type::assert_identity};
use std::collections::HashSet;
use xsd_rs::{
    Datatype,
    error::ErrorKind,
    literal::Lexical,
    text::{NormalizedString, Token, XmlString},
};

/// Texts that hold every kind of character that XML allows. None is composed as Unicode normalization form C asks.
const TEXTS: [&str; 7] = [
    "",
    "a b",
    "\ta\r\n b ",
    "\u{1d11e}",
    "e\u{301} \u{212b}",
    "\u{85}\u{2028}\u{feff}",
    "\u{fdd0}\u{fffd}\u{10ffff}",
];

/// Whether XML 1.0 has no such character (section 2.2, production 2).
fn is_forbidden(character: char) -> bool {
    matches!(character, '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}')
}

#[test]
fn str_1_a_value_is_any_sequence_of_characters_of_xml() {
    for text in TEXTS {
        assert_eq!(XmlString::try_from(text).unwrap(), text);
        assert_eq!(String::from(XmlString::try_from(text.repeat(100)).unwrap()), text.repeat(100));
    }
    let rejected = XmlString::try_from("\u{0}".to_owned()).unwrap_err();
    assert_eq!((rejected.error().kind(), rejected.error().position()), (ErrorKind::ValueSpace, Some(0)));
    assert_eq!(rejected.into_input(), "\u{0}");
}

#[test]
fn str_2_a_literal_is_any_sequence_of_characters_of_xml() {
    for text in TEXTS {
        assert_eq!(Lexical::<XmlString>::new(text).unwrap().as_str(), text);
    }
    for (text, position) in [
        ("\u{0}", 0),
        ("a\u{8}", 1),
        ("é\u{b}", 2),
        ("\t\u{1f}", 1),
        ("\u{fffd}\u{fffe}", 3),
        ("a b\u{ffff}", 3),
    ] {
        assert_eq!(fault_of_text::<XmlString>(text), Some(position), "{text:?}");
    }
}

#[test]
fn str_3_a_literal_is_its_own_value_and_canonical_representation() {
    assert_identity::<XmlString>(&TEXTS);
}

#[test]
fn str_4_two_strings_are_equal_when_they_have_the_same_characters() {
    let texts = [
        "\u{e9}", "e\u{301}", "\u{c9}", "A", "a", " a", "a ", "", " ", "\u{212b}", "\u{c5}", "a\r\n", "a\n",
    ];
    assert_identity::<XmlString>(&texts);
    let values = texts.iter().chain(&texts).map(|text| xsd_rs::parse::<XmlString>(text).unwrap());
    assert_eq!(values.collect::<HashSet<_>>().len(), texts.len());
}

#[test]
fn a_value_is_equal_to_its_own_text_alone() {
    let value = xsd_rs::parse::<XmlString>("e\u{301} A").unwrap();
    for (text, is_same) in [
        ("e\u{301} A", true),
        ("\u{e9} A", false),
        ("e\u{301} a", false),
        ("e\u{301} A ", false),
        ("", false),
    ] {
        let string = text.to_owned();
        assert_eq!([value == *text, value == text, value == string], [is_same; 3], "{text:?}");
        assert_eq!([*text == value, text == value, string == value], [is_same; 3], "{text:?}");
    }
}

#[test]
fn str_8_the_strings_are_countless_and_without_an_order() {
    assert_countless_without_order(Datatype::String);
}

#[test]
fn str_9_no_text_holds_a_character_that_xml_forbids() {
    for character in '\0'..=char::MAX {
        let expected = is_forbidden(character).then_some(3);
        assert_eq!(
            fault_of_text::<XmlString>(&format!("a\u{e9}{character}b")),
            expected,
            "U+{:04X}",
            u32::from(character)
        );
    }
}

#[test]
fn nstr_1_a_normalized_string_has_no_tab_and_no_line_break() {
    assert_eq!(Datatype::NormalizedString.base_type(), Some(Datatype::String));
    for text in ["", " ", " a  b ", "a\u{85}\u{2028}\u{a0}b"] {
        assert_eq!(fault_of_text::<NormalizedString>(text), None, "{text:?}");
    }
    for (text, position) in [("a\tb", 1), ("a\nb", 1), ("a\rb", 1), ("\u{e9}  \n", 4), ("a\u{0}\t", 1)] {
        assert_eq!(fault_of_text::<NormalizedString>(text), Some(position), "{text:?}");
    }
}

#[test]
fn nstr_3_a_string_is_a_normalized_string_after_replace_alone() {
    for character in ('\0'..=char::MAX).filter(|character| !is_forbidden(*character)) {
        let text = format!(" {character} a{character}{character}");
        let is_replaced = matches!(character, '\t' | '\n' | '\r');
        assert_eq!(fault_of_text::<NormalizedString>(&text), is_replaced.then_some(1), "{text:?}");
        let normalized = Datatype::NormalizedString.normalize_white_space(&text);
        assert_eq!(fault_of_text::<NormalizedString>(&normalized), None, "{text:?}");
        assert_eq!(normalized, if is_replaced { "   a  " } else { &text });
    }
}

#[test]
fn tok_1_a_token_is_words_with_one_space_between_them() {
    assert_eq!(Datatype::Token.base_type(), Some(Datatype::NormalizedString));
    for text in ["", "a", "a b c", "\u{a0}", "a\u{3000}\u{3000}b"] {
        assert_eq!(fault_of_text::<Token>(text), None, "{text:?}");
    }
    for (text, position) in [
        (" ", 0),
        (" a", 0),
        ("a ", 2),
        ("a  b", 2),
        ("a\tb", 1),
        ("a\n", 1),
        ("\ra", 0),
        ("\u{e9} \u{e9}  ", 6),
        ("a b\u{1f}", 3),
    ] {
        assert_eq!(fault_of_text::<Token>(text), Some(position), "{text:?}");
    }
}

#[test]
fn tok_3_the_derived_datatypes_have_the_mappings_and_relations_of_string() {
    let texts = ["", "a b", "A b", "\u{e9}", "e\u{301}", "\u{1d11e}"];
    assert_identity::<Token>(&texts);
    assert_identity::<NormalizedString>(&texts);
    assert_identity::<NormalizedString>(&["a", " a", "a ", "a  b", "a b"]);
    assert_countless_without_order(Datatype::NormalizedString);
    assert_countless_without_order(Datatype::Token);
}
