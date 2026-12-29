//! The texts and the names.

use crate::cost::{assert_check, assert_linear};
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher, Hash};
use xsd_rs::{
    Datatype,
    XsdType,
    error::Rejected,
    literal::Lexical,
    name::{Entity, Id, IdRef, Name, NcName, NmToken},
    text::{Language, NormalizedString, Token, XmlString},
};

/// A literal of `xs:string` of about this length.
fn string(length: usize) -> String {
    "\u{ff21}\t".repeat(length / 4)
}

/// A literal of `xs:normalizedString` of about this length.
fn normalized_string(length: usize) -> String {
    "\u{ff21} ".repeat(length / 4)
}

/// A literal of `xs:token` of about this length.
fn token(length: usize) -> String {
    format!("a{}", " \u{ff21}".repeat(length / 4))
}

/// A literal of `xs:language` of about this length.
fn language(length: usize) -> String {
    format!("a{}", "-b".repeat(length / 2))
}

/// A name without a colon of about this length.
fn name(length: usize) -> String {
    "a\u{e9}".repeat(length / 3)
}

#[test]
fn checking_a_text_is_linear() {
    assert_check::<XmlString>(string);
    assert_check::<NormalizedString>(normalized_string);
    assert_check::<Token>(token);
    assert_check::<Language>(language);
}

#[test]
fn checking_a_name_is_linear() {
    assert_check::<Name>(|length| ":a".repeat(length / 2));
    assert_check::<NcName>(name);
    assert_check::<Id>(name);
    assert_check::<IdRef>(name);
    assert_check::<Entity>(name);
    assert_check::<NmToken>(|length| "-1".repeat(length / 2));
}

/// Two values that differ in their last character alone, and the text of the first one.
struct Pair<T> {
    /// The text of the first value.
    text: String,
    /// The values.
    values: [T; 2],
}

/// The hash of a value under fixed keys.
pub(super) fn hash<T: Hash>(value: &T) -> u64 {
    BuildHasherDefault::<DefaultHasher>::default().hash_one(value)
}

/// Asserts the cost of a refusal, of every way from a text to a value of `T`, and of the operations on values.
pub(super) fn assert_operations<T>(text: fn(usize) -> String)
where
    T: XsdType + Eq + Hash + TryFrom<String, Error = Rejected> + for<'a> TryFrom<&'a str>,
{
    let assert = |operation: &str, body: fn(&Pair<T>)| {
        let pair = |length| {
            let texts = ["-a", "-b"].map(|end| format!("{}{end}", text(length)));
            let values = [&texts[0], &texts[1]].map(|text| T::try_from(text.clone()).unwrap());
            let [text, _] = texts;
            Pair { text, values }
        };
        assert_linear(&format!("{operation} for {}", T::DATATYPE), body, pair);
    };
    assert("reading", |pair| assert!(xsd_rs::parse::<T>(&pair.text).is_ok()));
    assert("a conversion from a string", |pair| assert!(T::try_from(pair.text.clone()).is_ok()));
    assert("a conversion from a borrowed text", |pair| assert!(T::try_from(pair.text.as_str()).is_ok()));
    assert("equality", |pair| assert_ne!(pair.values[0], pair.values[1]));
    assert("identity", |pair| assert!(!pair.values[0].identical(&pair.values[1])));
    assert("a hash", |pair| assert_ne!(hash(&pair.values[0]), hash(&pair.values[1])));
    assert("printing", |pair| assert_eq!(pair.values[0].to_string().len(), pair.text.len()));
    let refused = |length| format!("{}\u{ffff}", text(length));
    assert_linear(
        &format!("a refusal for {}", T::DATATYPE),
        |text: &String| assert!(Lexical::<T>::new(text).is_err()),
        refused,
    );
}

#[test]
fn every_operation_on_a_text_is_linear() {
    assert_operations::<XmlString>(string);
    assert_operations::<NormalizedString>(normalized_string);
    assert_operations::<Token>(token);
    assert_operations::<Language>(language);
}

#[test]
fn every_operation_on_a_name_is_linear() {
    assert_operations::<NmToken>(name);
    assert_operations::<Name>(name);
    assert_operations::<NcName>(name);
    assert_operations::<Id>(name);
    assert_operations::<IdRef>(name);
}

#[test]
fn normalizing_whitespace_is_linear() {
    let collapse = |text: &String| assert!(Lexical::<Token>::new(&Datatype::Token.normalize_white_space(text)).is_ok());
    let text = |length: usize| " \ta".repeat(length / 3);
    assert_linear("collapsing whitespace", collapse, text);
    let replace = |text: &String| {
        let replaced = Datatype::NormalizedString.normalize_white_space(text);
        assert!(Lexical::<NormalizedString>::new(&replaced).is_ok());
    };
    assert_linear("replacing whitespace", replace, text);
}

#[test]
fn refusing_a_boolean_is_linear() {
    assert_linear(
        "refusing a boolean",
        |text: &String| assert!(xsd_rs::parse::<bool>(text).is_err()),
        |length| "true".repeat(length / 4),
    );
}
