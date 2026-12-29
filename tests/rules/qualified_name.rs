//! `xs:QName` and `xs:NOTATION`.

use crate::registry::assert_countless_without_order;
use std::collections::HashSet;
use xsd_rs::{
    Context,
    Datatype,
    Error,
    XsdType,
    error::ErrorKind,
    literal::Lexical,
    name::{NcName, Notation, QName},
};

/// The namespace that the prefixes `p` and `q` have in these tests.
const NAMESPACE: &str = "http://example.org/";

/// Texts that are no names, each with the place of the fault.
const NO_NAMES: [(&str, usize); 12] = [
    ("", 0),
    (":a", 0),
    ("a:", 2),
    ("a:b:c", 3),
    ("1a", 0),
    ("p:1a", 2),
    ("p a", 1),
    ("p: a", 2),
    (" a", 0),
    ("a ", 1),
    ("p::a", 2),
    ("\u{e9}:\u{d7}", 3),
];

/// The context with the prefixes `p` and `q` and without a default namespace.
fn bound() -> Context<'static> {
    Context::new().namespace("p", NAMESPACE).namespace("q", NAMESPACE)
}

/// The value of a literal.
fn read(literal: &str, context: &Context<'_>) -> QName {
    xsd_rs::parse_in(literal, context).unwrap()
}

/// The kind of the error of a literal.
fn kind(literal: &str, context: &Context<'_>) -> ErrorKind {
    xsd_rs::parse_in::<QName>(literal, context).unwrap_err().kind()
}

/// The namespace name and the local part.
fn parts(name: &QName) -> (Option<&str>, &str) {
    (name.namespace(), name.local_part())
}

#[test]
fn qn_1_a_value_is_a_namespace_name_and_a_local_part() {
    for (namespace, expected) in [(NAMESPACE, Some(NAMESPACE)), ("not an IRI", Some("not an IRI")), ("", None)] {
        let name = QName::new(namespace, "a").unwrap();
        assert_eq!(parts(&name), (expected, "a"));
    }
    let local_part = "a".parse::<NcName>().unwrap();
    assert_eq!(parts(&QName::without_namespace(local_part)), (None, "a"));
    for (namespace, local_part) in [("\u{0}", "a"), (NAMESPACE, ""), (NAMESPACE, "p:a"), (NAMESPACE, "1a"), ("", " a")] {
        let error = QName::new(namespace, local_part).unwrap_err();
        assert_eq!((error.kind(), error.position()), (ErrorKind::ValueSpace, None));
        assert_eq!(*error.simple_type(), Datatype::QName);
    }
}

#[test]
fn qn_2_a_literal_is_a_name_with_or_without_a_prefix() {
    for literal in ["a", "p:a", "_p:_a", "xml:lang", "\u{e9}:\u{e9}", "a-1.b:c", "xmlns:a"] {
        assert_eq!(Lexical::<QName>::new(literal).unwrap().as_str(), literal);
    }
    for (text, position) in NO_NAMES {
        let error = Lexical::<QName>::new(text).unwrap_err();
        assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(position)), "{text:?}");
        // The check of the literal comes before any question to the context.
        assert_eq!(xsd_rs::parse::<QName>(text), Err(error));
    }
}

#[test]
fn qn_3_a_literal_has_its_value_from_the_bindings_around_it() {
    let other = Context::new().namespace("p", "http://example.com/");
    assert_eq!(parts(&read("p:a", &bound())), (Some(NAMESPACE), "a"));
    assert_eq!(parts(&read("p:a", &other)), (Some("http://example.com/"), "a"));
}

#[test]
fn qn_4_a_prefix_stands_for_the_namespace_bound_to_it() {
    let context = bound().namespace("r", "http://example.com/r");
    for (literal, namespace) in [("p:a", NAMESPACE), ("q:a", NAMESPACE), ("r:a", "http://example.com/r")] {
        assert_eq!(parts(&read(literal, &context)), (Some(namespace), "a"));
    }
    // A prefix is compared with its case.
    assert_eq!(kind("P:a", &context), ErrorKind::Undeclared);
}

#[test]
fn qn_5_a_name_without_a_prefix_is_in_the_default_namespace() {
    let default = bound().default_namespace("http://example.com/");
    assert_eq!(parts(&read("a", &default)), (Some("http://example.com/"), "a"));
    assert_eq!(parts(&read("p:a", &default)), (Some(NAMESPACE), "a"));
    assert_eq!(parts(&read("a", &bound())), (None, "a"));
    assert_eq!(kind("a", &Context::partial().namespace("p", NAMESPACE)), ErrorKind::NeedsContext);
}

#[test]
fn qn_6_a_prefix_without_a_binding_has_no_value() {
    assert!(Lexical::<QName>::new("r:a").is_ok());
    let error = xsd_rs::parse_in::<QName>("r:a", &bound()).unwrap_err();
    assert_eq!((error.kind(), error.position(), error.is_violation()), (ErrorKind::Undeclared, None, true));
    let error = xsd_rs::parse_in::<QName>("r:a", &Context::partial().namespace("p", NAMESPACE)).unwrap_err();
    assert_eq!((error.kind(), error.position(), error.is_violation()), (ErrorKind::NeedsContext, None, false));
}

#[test]
fn qn_7_two_prefixes_are_those_of_xml() {
    let rebound = Context::new()
        .namespace("xml", NAMESPACE)
        .namespace("xmlns", NAMESPACE)
        .default_namespace(NAMESPACE);
    let removed = Context::new().namespace("xml", "").namespace("xmlns", "http://www.w3.org/2000/xmlns/");
    for context in [Context::partial(), Context::new(), rebound, removed] {
        assert_eq!(parts(&read("xml:lang", &context)), (Some("http://www.w3.org/XML/1998/namespace"), "lang"));
        assert_eq!(kind("xmlns:a", &context), ErrorKind::Undeclared);
    }
    assert_eq!(parts(&read("xmlns", &bound())), (None, "xmlns"));
}

#[test]
fn qn_8_a_name_is_read_without_a_context_only_with_the_prefix_xml() {
    for literal in ["a", "p:a", "xm:a", "XML:lang"] {
        assert_eq!(xsd_rs::parse::<QName>(literal).unwrap_err().kind(), ErrorKind::NeedsContext, "{literal}");
        assert_eq!(Datatype::QName.parse(literal).unwrap_err().kind(), ErrorKind::NeedsContext, "{literal}");
        assert!(Lexical::<QName>::new(literal).is_ok(), "{literal}");
        assert_eq!(Datatype::QName.validate(literal), Ok(()), "{literal}");
        let refusal = Datatype::QName.validate_in(literal, &Context::new()).err().map(|error| error.kind());
        assert_eq!(refusal, literal.contains(':').then_some(ErrorKind::Undeclared), "{literal}");
    }
    assert!(Datatype::QName.parse("xml:lang").is_ok());
    for (text, position) in NO_NAMES {
        assert_eq!(Datatype::QName.validate(text).unwrap_err().position(), Some(position), "{text:?}");
    }
    assert_eq!(
        xsd_rs::parse::<QName>("xml:lang").map(|name| name.local_part().to_owned()),
        Ok("lang".to_owned())
    );
    assert_eq!(parts(&read("a", &Context::new())), (None, "a"));
}

#[test]
fn qn_9_a_name_has_no_canonical_representation() {
    for literal in ["a", "p:a", "xml:lang"] {
        let error = Datatype::QName.canonicalize(literal).unwrap_err();
        assert_eq!((error.kind(), error.is_violation()), (ErrorKind::NoCanonicalForm, false), "{literal}");
    }
}

#[test]
fn qn_10_two_names_are_equal_when_both_parts_have_the_same_characters() {
    let names = [
        QName::new(NAMESPACE, "a"),
        QName::new(NAMESPACE, "A"),
        QName::new(NAMESPACE, "b"),
        QName::new("HTTP://example.org/", "a"),
        QName::new("http://example.org/%7E", "a"),
        QName::new("http://example.org/~", "a"),
        QName::new("", "a"),
        QName::new("", "b"),
    ]
    .map(Result::unwrap);
    for (index, name) in names.iter().enumerate() {
        for (other_index, other) in names.iter().enumerate() {
            let is_same = index == other_index;
            assert_eq!((name == other, name.identical(other)), (is_same, is_same), "{name} and {other}");
        }
    }
    let default = Context::new().default_namespace(NAMESPACE);
    let same = [read("p:a", &bound()), read("q:a", &bound()), read("a", &default), names[0].clone()];
    assert_eq!(same.iter().collect::<HashSet<_>>().len(), 1);
    assert_ne!(read("a", &bound()), same[0]);
}

#[test]
fn qn_14_the_names_are_countless_and_without_an_order() {
    assert_countless_without_order(Datatype::QName);
}

#[test]
fn qn_15_the_characters_are_those_of_the_third_edition() {
    // Namespaces in XML 1.0 (Second Edition) took its characters from appendix B of XML 1.0, which has none of these.
    for character in ['\u{132}', '\u{220}', '\u{1200}', '\u{2c00}', '\u{10000}', '\u{effff}'] {
        for text in [format!("{character}:a"), format!("a:{character}"), character.to_string()] {
            assert!(Lexical::<QName>::new(&text).is_ok(), "{text:?}");
        }
    }
    // A name of Namespaces in XML 1.1 may not hold it either.
    assert_eq!(Lexical::<QName>::new("a:\u{f0000}").unwrap_err().position(), Some(2));
}

#[test]
fn qn_16_the_empty_text_is_no_namespace_name() {
    let nothing = bound().default_namespace("");
    assert_eq!(parts(&read("a", &nothing)), (None, "a"));
    assert_eq!(parts(&read("a", &Context::partial().default_namespace(""))), (None, "a"));
    assert_eq!(kind("p:a", &bound().namespace("p", "")), ErrorKind::Undeclared);
    let name = QName::new("", "a").unwrap();
    assert_eq!(name, QName::without_namespace("a".parse().unwrap()));
    assert_eq!((name.namespace(), name.to_string()), (None, "a".to_owned()));
}

/// The context of [`bound`] with the notations `{http://example.org/}gif` and `plain`.
fn declared() -> Context<'static> {
    let names = [QName::new(NAMESPACE, "gif"), QName::new("", "plain")].map(Result::unwrap);
    names.into_iter().fold(bound(), Context::notation)
}

/// The kind and the place of the error for the name of a notation.
fn refusal(literal: &str, context: &Context<'_>) -> (ErrorKind, Option<usize>) {
    let error = Notation::resolve(literal, context).unwrap_err();
    assert_eq!(*error.simple_type(), Datatype::Notation);
    (error.kind(), error.position())
}

#[test]
fn not_1_a_value_is_the_name_of_a_declared_notation() {
    for (literal, namespace, local_part) in [("p:gif", NAMESPACE, "gif"), ("q:gif", NAMESPACE, "gif"), ("plain", "", "plain")] {
        let notation = Notation::resolve(literal, &declared()).unwrap();
        assert_eq!(*notation.name(), QName::new(namespace, local_part).unwrap());
        assert_eq!(QName::from(notation.clone()), *notation.name());
        assert_eq!(notation, Notation::assume_declared(QName::new(namespace, local_part).unwrap()));
    }
    for (text, position) in NO_NAMES {
        assert_eq!(refusal(text, &declared()), (ErrorKind::Lexical, Some(position)), "{text:?}");
    }
    // The prefix is resolved as that of a name.
    assert_eq!(refusal("r:gif", &declared()), (ErrorKind::Undeclared, None));
    assert_eq!(refusal("r:gif", &Context::partial()), (ErrorKind::NeedsContext, None));
}

#[test]
fn not_2_the_context_says_which_notations_are_declared() {
    for literal in ["p:png", "p:GIF", "gif", "p:plain"] {
        assert_eq!(refusal(literal, &declared()), (ErrorKind::Undeclared, None), "{literal}");
    }
    let unknown = Context::partial().namespace("p", NAMESPACE);
    assert_eq!(refusal("p:gif", &unknown), (ErrorKind::NeedsContext, None));
    let known = unknown.notation(QName::new(NAMESPACE, "gif").unwrap());
    assert!(Notation::resolve("p:gif", &known).is_ok());
    // A local part that the context knows says nothing about the same one in another namespace.
    let both = known
        .namespace("r", "http://example.com/r")
        .namespace("s", "http://example.com/s")
        .notation(QName::new("http://example.com/r", "gif").unwrap());
    assert!(["p:gif", "r:gif"].iter().all(|literal| Notation::resolve(literal, &both).is_ok()));
    assert_eq!(refusal("s:gif", &both), (ErrorKind::NeedsContext, None));
}

#[test]
fn not_3_no_literal_is_read_as_a_notation_directly() {
    let expected = Err(ErrorKind::NotationNotEnumerated);
    let kind = |error: Error| error.kind();
    for literal in ["p:gif", "plain", "", "1a"] {
        assert_eq!(xsd_rs::parse::<Notation>(literal).map_err(kind), expected, "{literal:?}");
        assert_eq!(xsd_rs::parse_in::<Notation>(literal, &declared()).map_err(kind), expected, "{literal:?}");
        assert_eq!(
            Lexical::<Notation>::new(literal).map_err(kind).map(|_| ()),
            Err(ErrorKind::NotationNotEnumerated)
        );
        assert_eq!(
            Datatype::Notation.validate(literal).map_err(kind),
            Err(ErrorKind::NotationNotEnumerated),
            "{literal:?}"
        );
        assert_eq!(
            Datatype::Notation.parse(literal).err().map(kind),
            Some(ErrorKind::NotationNotEnumerated),
            "{literal:?}"
        );
        assert_eq!(
            Datatype::Notation.parse_in(literal, &declared()).err().map(kind),
            Some(ErrorKind::NotationNotEnumerated),
            "{literal:?}"
        );
    }
}

#[test]
fn not_6_the_datatype_of_notations_has_the_fundamental_facets_of_names() {
    assert_countless_without_order(Datatype::Notation);
}

#[test]
fn not_8_a_notation_may_be_in_a_namespace_and_stand_anywhere() {
    // The compatibility advice is for schemas without a target namespace, and `p:gif` belongs to one that has it.
    let notation = Notation::resolve("p:gif", &declared()).unwrap();
    assert_eq!(notation.name().namespace(), Some(NAMESPACE));
}
