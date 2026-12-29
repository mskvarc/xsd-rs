//! The functions on URIs (XQuery 1.0 and XPath 2.0 Functions and Operators sections 7.4.10 to 7.4.12, 8 and 16.8).

use crate::{
    Context,
    definition::Limits,
    xpath::{
        Expression,
        clock::Clock,
        dynamic_context::DynamicContext,
        failure::Failure,
        static_context::StaticContext,
        tests::{assert_results, shown},
    },
};
use std::string::{String, ToString};

#[test]
fn three_functions_percent_encode_a_text() {
    assert_results(&[
        (
            "encode-for-uri('http://www.example.com/00/Weather/CA/Los%20Angeles#ocean')",
            "(\"http%3A%2F%2Fwww.example.com%2F00%2FWeather%2FCA%2FLos%2520Angeles%23ocean\")",
        ),
        ("encode-for-uri('~b\u{e9}b\u{e9}')", "(\"~b%C3%A9b%C3%A9\")"),
        ("encode-for-uri('100% organic')", "(\"100%25%20organic\")"),
        ("encode-for-uri('aZ09-_.~')", "(\"aZ09-_.~\")"),
        ("encode-for-uri('*\u{10000}\u{20ac}')", "(\"%2A%F0%90%80%80%E2%82%AC\")"),
        ("encode-for-uri(()), iri-to-uri(()), escape-html-uri(())", "(\"\", \"\", \"\")"),
        (
            "iri-to-uri('http://www.example.com/00/Weather/CA/Los%20Angeles#ocean')",
            "(\"http://www.example.com/00/Weather/CA/Los%20Angeles#ocean\")",
        ),
        (
            "iri-to-uri('http://www.example.com/~b\u{e9}b\u{e9}')",
            "(\"http://www.example.com/~b%C3%A9b%C3%A9\")",
        ),
        ("iri-to-uri('<> {}|\\^`%')", "(\"%3C%3E%20%7B%7D%7C%5C%5E%60%\")"),
        ("iri-to-uri('\"\u{7f}\t')", "(\"%22%7F%09\")"),
        (
            "escape-html-uri('http://www.example.com/00/Weather/CA/Los Angeles#ocean')",
            "(\"http://www.example.com/00/Weather/CA/Los Angeles#ocean\")",
        ),
        ("escape-html-uri('<~b\u{e9}b\u{e9}> \u{7f}\t')", "(\"<~b%C3%A9b%C3%A9> %7F%09\")"),
    ]);
}

#[test]
fn xp_36_a_reference_is_resolved_against_the_base_uri() {
    assert_results(&[
        // The base URI of the static context is `http://www.example.org/base/`.
        ("resolve-uri('a')", "(xs:anyURI(http://www.example.org/base/a))"),
        ("resolve-uri('../a?b#c')", "(xs:anyURI(http://www.example.org/a?b#c))"),
        ("resolve-uri('')", "(xs:anyURI(http://www.example.org/base/))"),
        ("resolve-uri(())", "()"),
        ("resolve-uri((), 'not a base')", "()"),
        ("resolve-uri('a', 'http://www.example.com/b/c')", "(xs:anyURI(http://www.example.com/b/a))"),
        ("resolve-uri('//h/p', 'http://www.example.com/')", "(xs:anyURI(http://h/p))"),
        // A base needs an authority or an absolute path (RFC 3986 section 5.2.3).
        ("resolve-uri('a', 'http://www.example.com')", "(xs:anyURI(http://www.example.com/a))"),
        ("resolve-uri('a', 'file:/b/c')", "(xs:anyURI(file:/b/a))"),
        ("resolve-uri('\u{e9}', 'http://www.example.com/')", "(xs:anyURI(http://www.example.com/\u{e9}))"),
        // An absolute reference stays as it is and needs no base.
        ("resolve-uri('http://a/b/../c', 'no base')", "(xs:anyURI(http://a/b/../c))"),
        ("resolve-uri('urn:isbn:0', 'http://www.example.com/')", "(xs:anyURI(urn:isbn:0))"),
        ("resolve-uri(':', 'http://www.example.com/')", "FORG0002"),
        ("resolve-uri('a b', 'http://www.example.com/')", "FORG0002"),
        ("resolve-uri('a', 'b')", "FORG0002"),
        ("resolve-uri('a', '')", "FORG0002"),
        ("resolve-uri('a', 'http://www.example.com/#b')", "FORG0002"),
        ("resolve-uri('a', 'urn:isbn:0')", "FORG0002"),
        ("resolve-uri('a', ())", "XPTY0004"),
    ]);
}

#[test]
fn xp_42_the_static_base_uri_is_that_of_the_assertion() {
    assert_results(&[("static-base-uri()", "(xs:anyURI(http://www.example.org/base/))")]);
}

#[test]
fn xp_36_without_a_base_uri_no_relative_reference_is_resolved() {
    let with_base = |expression: &str, base_uri: Option<&str>| {
        let (namespaces, limits) = (Context::new(), Limits::new());
        let context = StaticContext {
            namespaces: &namespaces,
            variables: &[],
            base_uri,
            limits: &limits,
        };
        let expression = Expression::new(expression, context).unwrap();
        let context = DynamicContext {
            variables: &[],
            limits: &limits,
            clock: &Clock::new(&namespaces),
        };
        match expression.evaluate(context) {
            Ok(value) => value.iter().map(|item| shown(&item)).collect::<String>(),
            Err(Failure::Error(code)) => code.to_string(),
            Err(other) => panic!("{other:?}"),
        }
    };
    assert_eq!(with_base("resolve-uri('a')", None), "FONS0005");
    assert_eq!(with_base("resolve-uri('http://a/')", None), "xs:anyURI(http://a/)");
    assert_eq!(with_base("resolve-uri(())", None), "");
    assert_eq!(with_base("static-base-uri()", None), "");
    // An invalid base URI is an error of the function that needs it. So is one with a character that XML does not allow.
    assert_eq!(with_base("resolve-uri('a')", Some("b")), "FORG0002");
    assert_eq!(with_base("static-base-uri()", Some("b")), "xs:anyURI(b)");
    assert_eq!(with_base("static-base-uri()", Some("\u{1}")), "FORG0002");
}
