//! The sequences of octets, `xs:anyURI`, `xs:QName` and the lists.

use crate::cost::{
    assert_check,
    assert_linear,
    text::{assert_operations, hash},
};
use std::hash::Hash;
use xsd_rs::{
    Context,
    XsdType,
    binary::{Base64Binary, HexBinary},
    literal::Lexical,
    name::{Entities, IdRefs, NmTokens, Notation, QName},
    uri::AnyUri,
};

/// A literal of `xs:hexBinary` of about this length.
fn hex(length: usize) -> String {
    "aF".repeat(length / 2)
}

/// A literal of `xs:base64Binary` of about this length without spaces.
fn base64(length: usize) -> String {
    "AQID".repeat(length / 4)
}

/// A literal of `xs:base64Binary` of about this length with a space behind each character.
fn spaced_base64(length: usize) -> String {
    format!("{}AQ= =", "A Q I D ".repeat(length / 8))
}

/// A literal of `xs:base64Binary` of about this length in lines.
fn base64_in_lines(length: usize) -> String {
    format!("{}AQ==", format!("{} ", "AQID".repeat(19)).repeat(length / 77))
}

/// A literal of `xs:anyURI` of about this length.
fn reference(length: usize) -> String {
    "/\u{e9}".repeat(length / 3)
}

/// A name of about this length with a prefix.
fn qualified_name(length: usize) -> String {
    format!("{0}:{0}", "ab".repeat(length / 4))
}

/// The items of a list of about this length.
fn list(length: usize) -> String {
    format!("a{}", " bc".repeat(length / 3))
}

#[test]
fn checking_a_sequence_of_octets_is_linear() {
    assert_check::<HexBinary>(hex);
    assert_check::<Base64Binary>(base64);
    assert_check::<Base64Binary>(spaced_base64);
    assert_check::<Base64Binary>(base64_in_lines);
}

#[test]
fn checking_an_any_uri_or_a_qualified_name_is_linear() {
    assert_check::<AnyUri>(reference);
    assert_check::<QName>(qualified_name);
}

#[test]
fn checking_a_list_is_linear() {
    assert_check::<NmTokens>(list);
    assert_check::<IdRefs>(list);
    assert_check::<Entities>(list);
}

/// Asserts the cost of reading a literal that `text` makes, and of refusing it with `end` behind it.
fn assert_reading<T: XsdType>(text: fn(usize) -> String, end: &str) {
    let datatype = T::DATATYPE;
    assert_linear(&format!("reading {datatype}"), |text: &String| assert!(xsd_rs::parse::<T>(text).is_ok()), text);
    let refuse = |text: &String| assert!(Lexical::<T>::new(text).is_err() && xsd_rs::parse::<T>(text).is_err());
    assert_linear(&format!("refusing {datatype}"), refuse, |length| format!("{}{end}", text(length)));
}

/// Asserts the cost of the operations on two values of the same length.
fn assert_octets<T: XsdType + From<Vec<u8>> + Eq + Hash + AsRef<[u8]>>() {
    let datatype = T::DATATYPE;
    let pair = |length: usize| [1, 2].map(|last| T::from([vec![0; length], vec![last]].concat()));
    assert_linear(&format!("equality of {datatype}"), |[first, second]: &[T; 2]| assert_ne!(first, second), pair);
    let compare = |[first, second]: &[T; 2]| assert_ne!(hash(first), hash(second));
    assert_linear(&format!("a hash of {datatype}"), compare, pair);
    let print = |[value, _]: &[T; 2]| assert!(value.to_string().len() > value.as_ref().len());
    assert_linear(&format!("printing {datatype}"), print, pair);
    let pad = |[value, _]: &[T; 2]| assert!(format!("{value:>3}").len() > value.as_ref().len());
    assert_linear(&format!("printing {datatype} with a width"), pad, pair);
}

#[test]
fn every_operation_on_octets_is_linear() {
    assert_reading::<HexBinary>(hex, "g");
    assert_reading::<Base64Binary>(base64, "A");
    assert_reading::<Base64Binary>(spaced_base64, " ");
    assert_reading::<Base64Binary>(base64_in_lines, " AQ");
    assert_octets::<HexBinary>();
    assert_octets::<Base64Binary>();
}

#[test]
fn every_operation_on_a_reference_is_linear() {
    assert_operations::<AnyUri>(reference);
    let value = |text: String| AnyUri::try_from(text).unwrap();
    let escape = |value: &AnyUri| assert!(value.to_escaped().len() >= value.len());
    for text in ["/\u{e9}", " ", "\u{e000}", "?\u{e000}#", "a \u{2030}"] {
        assert_linear(&format!("escaping {text:?}"), escape, |length| value(text.repeat(length / text.len())));
    }
    let refer = |value: &AnyUri| assert!(value.to_iri_ref().is_ok());
    assert_linear("reading an IRI reference", refer, |length| value(reference(length)));
}

#[test]
fn every_operation_on_a_qualified_name_is_linear() {
    let read = |text: &String| {
        let prefix = text.split(':').next().unwrap_or_default();
        let name = xsd_rs::parse_in::<QName>(text, &Context::new().namespace(prefix, text)).unwrap();
        let context = Context::new().namespace(prefix, text).notation(name.clone());
        assert_eq!(*Notation::resolve(text, &context).unwrap().name(), name);
        assert!(name.to_string().len() > text.len());
    };
    assert_linear("reading and printing a qualified name", read, qualified_name);
}

/// The declaration of each of many notations and its resolution, as an enumeration of `xs:NOTATION` needs them.
#[test]
fn many_notations_are_declared_and_resolved_in_linear_time() {
    let resolve = |names: &Vec<[String; 3]>| {
        let context = names.iter().fold(Context::new(), |context, [prefix, namespace, local_part]| {
            let name = QName::new(namespace, local_part).unwrap();
            context.namespace(prefix, namespace).notation(name)
        });
        for [prefix, _, local_part] in names {
            assert!(Notation::resolve(&format!("{prefix}:{local_part}"), &context).is_ok());
        }
    };
    let names = |name: fn(usize) -> [String; 3]| move |length: usize| (0..length / 32).map(name).collect::<Vec<_>>();
    let of_one_namespace = names(|index| ["p".to_owned(), "n".to_owned(), format!("a{index}")]);
    assert_linear("resolving the notations of one namespace", resolve, of_one_namespace);
    let of_one_local_part = names(|index| [format!("p{index}"), format!("n{index}"), "a".to_owned()]);
    assert_linear("resolving notations with one local part", resolve, of_one_local_part);
}

#[test]
fn every_operation_on_a_list_is_linear() {
    let read = |text: &String| {
        let lists = [text, text].map(|text| xsd_rs::parse::<NmTokens>(text).unwrap());
        assert_eq!(lists[0], lists[1]);
        let entities = xsd_rs::parse_in::<Entities>(text, &Context::new().unparsed_entity("a").unparsed_entity("bc"));
        assert_eq!(entities.unwrap().len(), lists[0].len());
        assert!(xsd_rs::parse::<IdRefs>(&format!("{text} ")).is_err());
    };
    assert_linear("reading and comparing a list", read, list);
    let value = |length| xsd_rs::parse::<NmTokens>(&list(length)).unwrap();
    assert_linear("printing a list", |value: &NmTokens| assert!(value.to_string().len() > value.len()), value);
    assert_linear(
        "printing a list with a width",
        |value: &NmTokens| assert!(format!("{value:>3}").len() > value.len()),
        value,
    );
}
