//! The names of XML, `xs:QName` and the lists of names (XSD 1.1 Part 2 sections 3.3.18 and 3.4.4 to 3.4.12).

use crate::{automaton::Automaton, generator::sequences, lexical_spaces::assert_lexical_space};
use xsd_rs::{
    Datatype,
    XsdType,
    error::ErrorKind,
    literal::Lexical,
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, QName},
};

/// `NameStartChar` of XML 1.0 (Fifth Edition) without the colon.
pub(super) const START: &str = r"A-Za-z_\x{C0}-\x{D6}\x{D8}-\x{F6}\x{F8}-\x{2FF}\x{370}-\x{37D}\x{37F}-\x{1FFF}\x{200C}-\x{200D}\x{2070}-\x{218F}\x{2C00}-\x{2FEF}\x{3001}-\x{D7FF}\x{F900}-\x{FDCF}\x{FDF0}-\x{FFFD}\x{10000}-\x{EFFFF}";
/// What `NameChar` adds to `NameStartChar`.
pub(super) const MORE: &str = r"\-.0-9\x{B7}\x{300}-\x{36F}\x{203F}-\x{2040}";

/// Texts with one character at each place of a name and of a qualified name, for each code point up to U+3100 and one of
/// 61 above it, and texts of several names.
fn texts() -> Vec<String> {
    let characters = ('\0'..='\u{3100}').chain(('\u{3100}'..=char::MAX).step_by(61)).chain([
        '\u{d7ff}',
        '\u{e000}',
        '\u{f8ff}',
        '\u{f900}',
        '\u{fffd}',
        '\u{fffe}',
        '\u{effff}',
        '\u{f0000}',
    ]);
    let mut texts = sequences(&["a", "b1", ":", "-", ".", "1", "_", "é", " "], 4, 5_000, 9);
    for character in characters {
        texts.extend([
            format!("{character}"),
            format!("a{character}"),
            format!("p:{character}"),
            format!("{character}:a"),
        ]);
    }
    texts
}

/// The expression of an `NCName`.
fn nc_name() -> String {
    format!("[{START}][{START}{MORE}]*")
}

#[test]
fn name() {
    assert_lexical_space::<Name>(&format!("[:{START}][:{START}{MORE}]*"), &texts());
}

#[test]
fn nc_name_and_the_datatypes_derived_from_it() {
    let texts = texts();
    assert_lexical_space::<NcName>(&nc_name(), &texts);
    assert_lexical_space::<Id>(&nc_name(), &texts);
    assert_lexical_space::<IdRef>(&nc_name(), &texts);
    assert_lexical_space::<Entity>(&nc_name(), &texts);
}

#[test]
fn nm_token() {
    assert_lexical_space::<NmToken>(&format!("[:{START}{MORE}]+"), &texts());
}

#[test]
fn q_name() {
    assert_lexical_space::<QName>(&format!("({nc_name}:)?{nc_name}", nc_name = nc_name()), &texts());
}

/// Asserts that a list refuses a text for its first item that `expression` does not match, at the byte of the fault, and that
/// the error names the datatype and the place of the item. It names the list where there is no item, and where a tab stands
/// in one.
fn assert_list<T: XsdType>(item: Datatype, expression: &str) {
    let automaton = Automaton::new(expression);
    let mut accepted = 0;
    for text in sequences(&["a", "1", ":", " ", "é", "\t"], 6, 5_000, 12) {
        let mut position = 0;
        let mut expected = Ok(());
        for word in text.split(' ') {
            if let Some(offset) = word.find('\t') {
                expected = Err((ErrorKind::Lexical, Some(position + offset), None, T::DATATYPE.into()));
                break;
            }
            if let Some(offset) = automaton.fault(word) {
                let (range, datatype) = if word.is_empty() {
                    (None, T::DATATYPE)
                } else {
                    (Some(position..position + word.len()), item)
                };
                expected = Err((ErrorKind::Lexical, Some(position + offset), range, datatype.into()));
                break;
            }
            position += word.len() + 1;
        }
        accepted += usize::from(expected.is_ok());
        let found = Lexical::<T>::new(&text).map(|_| ());
        let found = found.map_err(|error| (error.kind(), error.position(), error.item_range(), error.simple_type().clone()));
        assert_eq!(found, expected, "{text:?} as a literal of {}", T::DATATYPE);
    }
    assert!(accepted > 0, "no text is a literal of {}", T::DATATYPE);
}

#[test]
fn lists_of_names() {
    assert_list::<NmTokens>(Datatype::NmToken, &format!("[:{START}{MORE}]+"));
    assert_list::<IdRefs>(Datatype::IdRef, &nc_name());
    assert_list::<Entities>(Datatype::Entity, &nc_name());
}
