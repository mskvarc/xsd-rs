//! `xs:anyURI`.

use crate::{literals::fault_of_text, registry::assert_countless_without_order, text_type::assert_identity};
use iri_rs::IriRef;
use std::{borrow::Cow, collections::HashSet};
use xsd_rs::{Datatype, uri::AnyUri};

/// Texts that are values, with whether each is an IRI reference by the grammar of RFC 3987.
const TEXTS: [(&str, bool); 15] = [
    ("", true),
    ("http://example.org/", true),
    ("#frag", true),
    ("urn:x", true),
    ("http://example.org/\u{e9}", true),
    ("http://example.org/?\u{e000}", true),
    // Section 4.1 forbids this character, and the grammar has it.
    ("http://example.org/\u{202e}x", true),
    ("../a b", false),
    (" leading space", false),
    ("%zz", false),
    ("%", false),
    ("http://example.org/\u{e000}", false),
    ("http://example.org:port/", false),
    ("http://[::1", false),
    ("a\tb\r\n<c>\u{fffd}", false),
];

/// The value of a literal.
fn read(literal: &str) -> AnyUri {
    xsd_rs::parse(literal).unwrap()
}

#[test]
fn uri_1_a_value_is_any_sequence_of_characters_of_xml() {
    for (text, _) in TEXTS {
        assert_eq!(AnyUri::try_from(text).unwrap(), text);
    }
    for (text, position) in [("\u{0}", 0), ("http://example.org/\u{ffff}", 19), ("\u{e9}\u{1f}", 2), ("\u{fffe}", 0)] {
        assert_eq!(fault_of_text::<AnyUri>(text), Some(position), "{text:?}");
    }
}

#[test]
fn uri_2_a_literal_is_its_own_value_and_canonical_representation() {
    for (text, _) in TEXTS {
        assert_eq!(fault_of_text::<AnyUri>(text), None);
        assert_eq!((read(text).as_str(), read(text).to_string()), (text, text.to_owned()));
    }
}

#[test]
fn uri_3_a_literal_need_be_no_iri_reference() {
    for (text, is_reference) in TEXTS {
        let value = read(text);
        assert_eq!(value.to_iri_ref().is_ok(), is_reference, "{text:?}");
        assert_eq!(
            value.to_iri_ref().ok().map(|reference| reference.to_string()),
            is_reference.then(|| text.to_owned())
        );
    }
}

#[test]
fn uri_4_a_literal_may_hold_spaces() {
    for text in [" ", "a b", " a  b ", "http://example.org/my file"] {
        assert_eq!((fault_of_text::<AnyUri>(text), read(text).as_str()), (None, text));
    }
}

#[test]
fn uri_5_two_values_are_equal_when_their_characters_are_the_same() {
    // Each pair but the last two is one resource by section 6.2 of RFC 3986 or by section 5.3 of RFC 3987.
    let texts = [
        "http://example.org",
        "HTTP://EXAMPLE.ORG",
        "http://example.org/",
        "http://example.org:80/",
        "http://example.org/a/../",
        "http://example.org/%7E",
        "http://example.org/~",
        "http://example.org/%7e",
        "http://example.org/%C3%A9",
        "http://example.org/\u{e9}",
        "http://example.org/e\u{301}",
        "a b",
        "a%20b",
        " a b",
    ];
    assert_identity::<AnyUri>(&texts);
    let values = texts.iter().chain(&texts).map(|text| read(text));
    assert_eq!(values.collect::<HashSet<_>>().len(), texts.len());
}

#[test]
fn uri_9_the_references_are_countless_and_without_an_order() {
    assert_countless_without_order(Datatype::AnyUri);
}

#[test]
fn uri_11_a_character_that_no_iri_holds_becomes_its_octets() {
    for (text, expected) in [
        ("../a b", "../a%20b"),
        ("<a>\"{b}|\\^`", "%3Ca%3E%22%7Bb%7D%7C%5C%5E%60"),
        ("a\tb\u{7f}\u{85}", "a%09b%7F%C2%85"),
        ("\u{202e}\u{fffd}\u{e0041}", "%E2%80%AE%EF%BF%BD%F3%A0%81%81"),
        ("\u{fdd0}\u{1fffe}", "%EF%B7%90%F0%9F%BF%BE"),
        ("a?\u{e000}#\u{e000}", "a?\u{e000}#%EE%80%80"),
    ] {
        let value = read(text);
        assert_eq!(value.to_escaped(), expected, "{text:?}");
        assert!(IriRef::parse(&*value.to_escaped()).is_ok(), "{text:?}");
        assert_eq!(value, text);
    }
}

#[test]
fn uri_11_a_text_without_such_a_character_is_borrowed() {
    // A malformed escape and a bracket out of place are no matter of single characters.
    for text in ["http://example.org/\u{e9}?q=%20#[", "%zz", "", "a?\u{e000}"] {
        assert!(matches!(read(text).to_escaped(), Cow::Borrowed(borrowed) if borrowed == text), "{text:?}");
    }
}

#[test]
fn uri_11_the_iri_becomes_a_uri_in_a_second_step() {
    let value = read("http://example.org/caf\u{e9} \u{65e5}");
    let escaped = value.to_escaped();
    let uri = IriRef::parse(&*escaped).unwrap().to_uri().to_string();
    assert_eq!(uri, "http://example.org/caf%C3%A9%20%E6%97%A5");
}

#[test]
fn an_identifier_is_a_value_with_its_text() {
    for (text, is_reference) in TEXTS {
        if is_reference {
            let reference = IriRef::parse(text).unwrap();
            assert_eq!([AnyUri::from(reference), AnyUri::from(reference.into_owned())], [read(text), read(text)]);
        }
    }
}
