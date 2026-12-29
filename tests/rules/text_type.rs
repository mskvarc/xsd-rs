//! What is asked of every type that holds a text.

use std::{
    borrow::{Borrow, Cow},
    collections::HashMap,
    hash::Hash,
};
use xsd_rs::{
    Context,
    Datatype,
    XsdType,
    error::{ErrorKind, Rejected},
    name::{Entity, Id, IdRef, Name, NcName, NmToken},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// The value of a literal. Where it names an entity, that is declared.
fn read<T: XsdType>(literal: &str) -> T {
    xsd_rs::parse_in(literal, &Context::partial().unparsed_entity(literal)).unwrap()
}

/// Asserts that the text of a value of `T` is its literal, and that a value is equal and identical to itself alone.
pub(crate) fn assert_identity<T: XsdType>(literals: &[&str]) {
    for literal in literals {
        let value = read::<T>(literal);
        assert_eq!(value.to_string(), *literal, "{}", T::DATATYPE);
        for other_literal in literals {
            let other = read::<T>(other_literal);
            let is_same = literal == other_literal;
            assert_eq!((value == other, value.identical(&other)), (is_same, is_same), "{value:?} and {other:?}");
        }
    }
}

/// Asserts that a formatter and a map take a value for its text.
fn assert_reads_as_text<T: XsdType + Borrow<str> + AsRef<str> + Eq + Hash>(literals: &[&str]) {
    let map = literals.iter().map(|literal| (read::<T>(literal), *literal)).collect::<HashMap<_, _>>();
    for literal in literals {
        let value = read::<T>(literal);
        let datatype = T::DATATYPE;
        assert_eq!(
            format!("{value:>12}|{value:-<12}|{value:?}"),
            format!("{literal:>12}|{literal:-<12}|{literal:?}"),
            "{datatype}"
        );
        assert_eq!(format!("{value:.1}"), format!("{literal:.1}"), "{datatype}");
        assert_eq!(map.get(*literal), Some(literal), "{literal:?} as {datatype}");
        assert_eq!(value.as_ref(), *literal);
    }
    assert_eq!(map.get("another text"), None);
}

#[test]
fn a_formatter_and_a_map_take_a_value_for_its_text() {
    let strings = ["", "New York", " a", "a ", " ", "\"\\\"", "\u{e9}\u{301}"];
    assert_reads_as_text::<XmlString>(&[&strings[..], &["\ta\n"]].concat());
    assert_reads_as_text::<NormalizedString>(&strings);
    assert_reads_as_text::<AnyUri>(&strings);
    assert_reads_as_text::<Token>(&["", "New York", "\"\\\"", "\u{e9}\u{301}"]);
    assert_reads_as_text::<Language>(&["en", "EN", "zh-Hant-TW"]);
    assert_reads_as_text::<NmToken>(&["-1", "a:b", "a", "A", "\u{e9}"]);
    assert_reads_as_text::<Name>(&["a:b", "a", "A", "\u{e9}"]);
    let names = ["a", "A", "a-1", "\u{e9}"];
    assert_reads_as_text::<NcName>(&names);
    assert_reads_as_text::<Id>(&names);
    assert_reads_as_text::<IdRef>(&names);
    assert_reads_as_text::<Entity>(&names);
}

/// Asserts that normalized whitespace makes a value of `T`, and that a refused text comes back.
fn assert_from_normalized<T: XsdType + AsRef<str> + for<'a> TryFrom<Cow<'a, str>, Error = Rejected>>(text: &str, expected: &str) {
    let normalized = T::DATATYPE.normalize_white_space(text);
    assert_eq!(T::try_from(normalized).unwrap().as_ref(), expected, "{}", T::DATATYPE);
    for refused in [Cow::Borrowed("\u{0}"), Cow::Owned("\u{0}".to_owned())] {
        let rejected = T::try_from(refused).unwrap_err();
        assert_eq!((rejected.error().kind(), rejected.input()), (ErrorKind::ValueSpace, "\u{0}"));
    }
}

#[test]
fn a_text_with_normalized_whitespace_becomes_a_value() {
    assert_from_normalized::<XmlString>(" a\tb ", " a\tb ");
    assert_from_normalized::<NormalizedString>(" a\tb ", " a b ");
    assert_from_normalized::<Token>(" a\t b ", "a b");
    assert_from_normalized::<AnyUri>(" a\t b ", "a b");
    assert_from_normalized::<Language>("\nen ", "en");
    assert_from_normalized::<NmToken>("\n1 ", "1");
    assert_from_normalized::<Name>("\na:b ", "a:b");
    assert_from_normalized::<NcName>("\na ", "a");
    assert_from_normalized::<Id>("\na ", "a");
    assert_from_normalized::<IdRef>("\na ", "a");
    // A text that needs no change is taken as it is, and one with whitespace that nobody removed is refused.
    assert_eq!(Token::try_from(Datatype::Token.normalize_white_space("a b")).unwrap(), "a b");
    assert_eq!(Token::try_from(Cow::Borrowed(" a")).unwrap_err().error().position(), Some(0));
}
