//! The whitespace of a literal.

use std::borrow::Cow;
use xsd_rs::{
    Datatype,
    XsdType,
    facet::WhiteSpace,
    literal::Lexical,
    numeric::Decimal,
    text::{NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// Whether a text is a literal of `T` as it is.
fn is_literal<T: XsdType>(text: &str) -> bool {
    Lexical::<T>::new(text).is_ok()
}

#[test]
fn ws_2_a_text_of_whitespace_collapses_to_nothing() {
    for datatype in Datatype::all() {
        let expected = match datatype.facets().white_space() {
            None | Some(WhiteSpace::Preserve) => " \t\r\n ",
            Some(WhiteSpace::Replace) => "     ",
            Some(WhiteSpace::Collapse) => "",
        };
        assert_eq!(datatype.normalize_white_space(" \t\r\n "), expected, "{datatype}");
    }
}

#[test]
fn ws_4_a_text_is_normalized_before_it_is_checked() {
    let text = "\n\t+12.50 ";
    assert!(!is_literal::<Decimal>(text));
    assert!(is_literal::<Decimal>(&Datatype::Decimal.normalize_white_space(text)));
}

#[test]
fn ws_5_no_other_operation_changes_a_text() {
    assert!(!is_literal::<bool>(" true"));
    assert!(xsd_rs::parse::<bool>("true\n").is_err());
    assert_eq!(xsd_rs::parse::<bool>("true"), Ok(true));
    assert_eq!(Lexical::<XmlString>::new(" a\n").map(|literal| literal.as_str()), Ok(" a\n"));
    let text = " a\t";
    assert!(matches!(Datatype::AnySimpleType.normalize_white_space(text), Cow::Borrowed(same) if same == text));
    assert!(matches!(Datatype::Date.normalize_white_space("2002-10-10"), Cow::Borrowed("2002-10-10")));
}

#[test]
fn ws_6_only_four_characters_are_whitespace() {
    for character in ('\0'..=char::MAX).filter(|character| !matches!(character, '\t' | '\n' | '\r' | ' ')) {
        let text = format!("{character}a{character}{character}");
        assert_eq!(Datatype::Token.normalize_white_space(&text), text, "U+{:04X}", u32::from(character));
    }
}

#[test]
fn ws_7_only_a_derivation_that_introduces_a_value_narrows_the_literals() {
    for (text, any_uri, string, normalized_string, token) in [
        ("a b", true, true, true, true),
        (" a", true, true, true, false),
        ("a  b", true, true, true, false),
        ("a\tb", true, true, false, false),
        ("a\n", true, true, false, false),
    ] {
        assert_eq!(is_literal::<AnyUri>(text), any_uri, "{text:?}");
        assert_eq!(is_literal::<XmlString>(text), string, "{text:?}");
        assert_eq!(is_literal::<NormalizedString>(text), normalized_string, "{text:?}");
        assert_eq!(is_literal::<Token>(text), token, "{text:?}");
    }
}
