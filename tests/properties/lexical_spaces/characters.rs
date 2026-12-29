//! Every code point at the start of a text and behind a letter.

use crate::{
    automaton::Automaton,
    lexical_spaces::{
        name::{MORE, START},
        text::VISIBLE,
    },
};
use xsd_rs::{
    XsdType,
    error::ErrorKind,
    literal::Lexical,
    name::{Entity, Id, IdRef, Name, NcName, NmToken},
    text::{NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// Whether each code point is in a class of characters, in the order of the code points.
fn members(class: &str) -> Vec<bool> {
    let automaton = Automaton::new(class);
    ('\0'..=char::MAX)
        .map(|character| automaton.fault(character.encode_utf8(&mut [0; 4])).is_none())
        .collect()
}

/// Asserts for every code point that a literal of `T` can start with it when it is in `first`, and that it can stand behind
/// a letter when it is in `later`. A refusal names the place of the character.
fn assert_characters<T: XsdType>(first: &[bool], later: &[bool]) {
    let fault = |text: &str| Lexical::<T>::new(text).err().map(|error| (error.kind(), error.position()));
    let mut text = String::new();
    for ((character, is_first), is_later) in ('\0'..=char::MAX).zip(first).zip(later) {
        // Where a token has spaces depends on more than one character.
        if character == ' ' {
            continue;
        }
        for (start, is_allowed) in [("", is_first), ("a", is_later)] {
            text.clear();
            text.push_str(start);
            text.push(character);
            let expected = (!is_allowed).then_some((ErrorKind::Lexical, Some(start.len())));
            assert_eq!(fault(&text), expected, "{text:?} as {}", T::DATATYPE);
        }
    }
}

#[test]
fn every_code_point_in_a_string_and_in_a_reference() {
    let [any, no_break] = [format!(r"[\t\n\r\x20{VISIBLE}]"), format!(r"[\x20{VISIBLE}]")].map(|class| members(&class));
    assert_characters::<XmlString>(&any, &any);
    assert_characters::<AnyUri>(&any, &any);
    assert_characters::<NormalizedString>(&no_break, &no_break);
    assert_characters::<Token>(&no_break, &no_break);
}

#[test]
fn every_code_point_in_a_name_that_may_hold_colons() {
    let [first, later] = [format!("[:{START}]"), format!("[:{START}{MORE}]")].map(|class| members(&class));
    assert_characters::<Name>(&first, &later);
    assert_characters::<NmToken>(&later, &later);
}

#[test]
fn every_code_point_in_a_name_without_a_colon() {
    let [first, later] = [format!("[{START}]"), format!("[{START}{MORE}]")].map(|class| members(&class));
    assert_characters::<NcName>(&first, &later);
    assert_characters::<Id>(&first, &later);
    assert_characters::<IdRef>(&first, &later);
    assert_characters::<Entity>(&first, &later);
}
