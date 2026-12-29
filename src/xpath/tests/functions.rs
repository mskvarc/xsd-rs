//! The table of the functions, against the signatures of the standard.

mod budget;
mod matching;
mod nodes;
mod sequences;
mod strings;
mod uris;

use crate::{
    Datatype,
    xpath::{
        functions::{Body, TABLES, find},
        item::AtomicType,
        sequence_type::{ItemType, Occurrence, SequenceType},
    },
};
use std::{
    format,
    string::{String, ToString},
    vec::Vec,
};

/// Every signature in XQuery 1.0 and XPath 2.0 Functions and Operators (Second Edition) sections 2 to 16, as the standard
/// prints it, without the names of the parameters.
const SIGNATURES: &str = include_str!("signatures.txt");

/// The name and the parameter types of each signature in the standard.
fn signatures() -> impl Iterator<Item = (&'static str, Vec<&'static str>)> {
    SIGNATURES.lines().map(|line| {
        let (name, rest) = line.split_once('(').unwrap();
        let (parameters, _result) = rest.rsplit_once(") as ").unwrap();
        (name, parameters.split(", ").filter(|parameter| !parameter.is_empty()).collect())
    })
}

/// The type in the notation of the standard.
fn written(sequence_type: SequenceType) -> String {
    let SequenceType::Items(item_type, occurrence) = sequence_type else {
        return String::from("empty-sequence()");
    };
    let item_type = match item_type {
        ItemType::Any => String::from("item()"),
        ItemType::Node => String::from("node()"),
        ItemType::Atomic(AtomicType::BuiltIn(Datatype::AnyAtomicType)) => String::from("xs:anyAtomicType"),
        ItemType::Atomic(AtomicType::BuiltIn(datatype)) => datatype.to_string(),
        ItemType::Atomic(AtomicType::UntypedAtomic) => String::from("xs:untypedAtomic"),
        ItemType::Numeric => String::from("numeric"),
    };
    let occurrence = match occurrence {
        Occurrence::One => "",
        Occurrence::ZeroOrOne => "?",
        Occurrence::ZeroOrMore => "*",
        Occurrence::OneOrMore => "+",
    };
    format!("{item_type}{occurrence}")
}

#[test]
fn the_document_has_every_signature_of_the_table() {
    let of_document = signatures().collect::<Vec<_>>();
    assert_eq!(of_document.len(), 152);
    for function in TABLES.iter().copied().flatten() {
        let mut parameters = function.parameters().iter().map(|parameter| written(*parameter)).collect::<Vec<_>>();
        if let Body::Variadic(..) = function.body {
            parameters.push(String::from("..."));
        }
        // The table has `node()` for `element()`, because no function can tell the two apart when no node exists.
        let is_in_document = of_document
            .iter()
            .any(|(name, types)| *name == function.name && types.iter().map(|name| name.replace("element()", "node()")).eq(parameters.iter().cloned()));
        assert!(is_in_document, "{}({})", function.name, parameters.join(", "));
    }
}

#[test]
fn each_file_holds_its_functions_once() {
    let mut names = TABLES
        .iter()
        .copied()
        .flatten()
        .map(|function| (function.name, function.parameters().len()))
        .collect::<Vec<_>>();
    let count = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), count);
}

#[test]
fn xp_25_the_table_has_every_signature_of_the_document() {
    for (name, types) in signatures() {
        // A function of any number of arguments is found by the number of its mandatory ones.
        let arguments = types.iter().filter(|parameter| **parameter != "...").count();
        assert!(find(name, arguments).is_some(), "{name} with {arguments} arguments");
    }
    assert_eq!(TABLES.iter().copied().flatten().count(), 152);
}
