//! `xs:boolean`, the texts and the names.

use crate::{
    generator::literals,
    round_trips::{read_as_checked, round_trip},
};
use xsd_rs::{
    Context,
    Datatype,
    XsdType,
    error::{ErrorKind, Rejected},
    literal::Lexical,
    name::{Entity, Id, IdRef, Name, NcName, NmToken},
    text::{Language, NormalizedString, Token, XmlString},
};

const STARTS: &[&str] = &["", "a", "é", ":", "-", " ", "\t"];
const ENDS: &[&str] = &["", "b1", ".\u{b7}", "-GB", ":c", " d", "\n", "\u{10000}"];
const ALPHABET: &str = "aZ09é:-._ \t\n\u{0}\u{fffe}";

/// The round trip of each datatype.
pub(super) fn round_trips() -> Vec<(Datatype, usize)> {
    let texts = &[STARTS, ENDS, ENDS][..];
    vec![
        round_trip::<bool>(&[&["true", "false", "1", "0"]], "truefals10 "),
        round_trip::<XmlString>(texts, ALPHABET),
        round_trip::<NormalizedString>(texts, ALPHABET),
        round_trip::<Token>(texts, ALPHABET),
        round_trip::<Language>(texts, ALPHABET),
        round_trip::<NmToken>(texts, ALPHABET),
        round_trip::<Name>(texts, ALPHABET),
        round_trip::<NcName>(texts, ALPHABET),
        round_trip::<Id>(texts, ALPHABET),
        round_trip::<IdRef>(texts, ALPHABET),
    ]
}

/// Asserts that a text becomes a value of `T` exactly when it is a literal, and that the value keeps the text on the way
/// into `B`, the type of the base type, and back.
fn assert_text_is_kept<T, B>(back: fn(B) -> Result<T, Rejected>)
where
    T: XsdType + AsRef<str> + TryFrom<String, Error = Rejected> + Into<B>,
    B: XsdType + AsRef<str> + TryFrom<String, Error = Rejected>,
{
    let is_literal = |text: &str| Lexical::<T>::new(text).is_ok();
    for text in literals(&[STARTS, ENDS, ENDS], ALPHABET, is_literal) {
        match T::try_from(text.clone()) {
            Ok(value) => {
                assert!(is_literal(&text), "{text:?} is a value and no literal of {}", T::DATATYPE);
                assert_eq!((value.as_ref(), value.to_string()), (text.as_str(), text.clone()));
                let wide: B = value.clone().into();
                assert_eq!(wide.as_ref(), text);
                assert_eq!(back(wide), Ok(value));
            }
            Err(rejected) => {
                let literal = Lexical::<T>::new(&text).unwrap_err();
                let error = rejected.error();
                assert_eq!((error.kind(), error.position()), (ErrorKind::ValueSpace, literal.position()), "{text:?}");
                // A value of the base type alone is refused in the same way.
                if let Ok(wide) = B::try_from(text) {
                    assert_eq!(back(wide), Err(rejected));
                }
            }
        }
    }
}

#[test]
fn a_text_stays_the_same_in_every_datatype() {
    assert_text_is_kept::<NormalizedString, XmlString>(NormalizedString::try_from);
    assert_text_is_kept::<Token, NormalizedString>(Token::try_from);
    assert_text_is_kept::<Language, Token>(Language::try_from);
    assert_text_is_kept::<NmToken, Token>(NmToken::try_from);
    assert_text_is_kept::<Name, Token>(Name::try_from);
    assert_text_is_kept::<NcName, Name>(NcName::try_from);
    assert_text_is_kept::<Id, NcName>(|name| Ok(Id::from(name)));
    assert_text_is_kept::<IdRef, NcName>(|name| Ok(IdRef::from(name)));
}

/// An entity is read with its declaration, so [`round_trip`] cannot make one.
#[test]
fn the_text_of_an_entity_is_its_name() {
    let mut names = 0;
    for text in literals(&[STARTS, ENDS, ENDS], ALPHABET, |text| Lexical::<Entity>::new(text).is_ok()) {
        let context = Context::new().unparsed_entity(&text);
        if let Some(entity) = read_as_checked::<Entity>(&text, &context) {
            assert_eq!(entity.to_string(), text);
            assert_eq!(NcName::from(entity.clone()), text);
            assert_eq!(Entity::assume_declared(text.parse().unwrap()), entity);
            names += 1;
        }
    }
    assert!(names > 10_000, "only {names} names");
}
