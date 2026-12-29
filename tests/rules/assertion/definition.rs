//! What a definition keeps of its assertions, and the static errors of a test (XSD 1.1 Part 1 section 3.13.6.2).

use crate::{
    assertion::{XS, answer, asserted, test},
    definition::union_of,
    facet::built,
};
use xsd_rs::{
    Datatype,
    definition::{Assertion, DefinitionError, DefinitionErrorKind, Limits},
    error::{ErrorKind, Limit},
    facet::{FacetKind, Facets},
};

/// The tests of a datatype, as they were written.
fn tests(facets: &Facets) -> Vec<&str> {
    facets.assertions().iter().map(Assertion::test).collect()
}

#[test]
fn ast_1_a_datatype_has_a_sequence_of_assertions() {
    assert!(Datatype::Integer.facets().assertions().is_empty());
    let step = Datatype::Integer.restrict().assertion("$value ge 0").assertion("$value le 100");
    let between = built(step.assertion("$value ge 0"));
    assert_eq!(tests(between.facets()), ["$value ge 0", "$value le 100", "$value ge 0"]);
    for (literal, holds) in [("-1", false), ("0", true), ("100", true), ("101", false)] {
        assert_eq!(answer(&between, literal), Ok(holds), "{literal}");
    }
    assert!(!between.facets().is_fixed(FacetKind::Assertions));
    assert!(format!("{:?}", between.facets()).contains("$value le 100"));
}

#[test]
fn ast_1_an_assertion_has_its_names_and_its_base_uri_for_itself() {
    let step = Datatype::Integer
        .restrict()
        .assertion(Assertion::new("$value instance of a:integer").namespace("a", XS))
        .assertion(Assertion::new("$value instance of integer").default_namespace(XS));
    assert_eq!(answer(&built(step), "7"), Ok(true));
    let below = |base: &str| {
        let test = Assertion::new("string(resolve-uri(string($value))) = 'http://example.org/a/b'").base_uri(base);
        built(Datatype::AnyUri.restrict().assertion(test))
    };
    assert_eq!(answer(&below("http://example.org/a/"), "b"), Ok(true));
    assert_eq!(answer(&below("http://example.org/c/"), "b"), Ok(false));
    // Without a base URI a relative reference has nothing to be resolved against, which is an error.
    let without = asserted(Datatype::AnyUri, "resolve-uri(string($value)) instance of xs:anyURI");
    assert_eq!(answer(&without, "b"), Ok(false));
}

#[test]
fn ast_4_the_assertions_of_the_base_type_come_first_and_stay() {
    let even = built(Datatype::Integer.restrict().assertion("$value mod 2 = 0"));
    let sixth = built(even.restrict().assertion("$value mod 3 = 0"));
    let small = built(sixth.restrict().max_inclusive(18));
    assert_eq!(tests(small.facets()), ["$value mod 2 = 0", "$value mod 3 = 0"]);
    assert_eq!(tests(even.facets()), ["$value mod 2 = 0"]);
    for (literal, holds) in [("6", true), ("4", false), ("3", false), ("12", true)] {
        assert_eq!(answer(&small, literal), Ok(holds), "{literal}");
    }
    assert_eq!(small.validate("24").unwrap_err().facet(), Some(FacetKind::MaxInclusive));
    // Those of a member type are no assertions of the union.
    let union = union_of([small, Datatype::Token.into()]);
    assert!(union.facets().assertions().is_empty());
}

#[test]
fn a_datatype_shares_the_texts_of_the_assertions_of_its_base_type() {
    let base = built(Datatype::Integer.restrict().assertion("$value mod 2 = 0"));
    let derived = built(base.restrict().assertion("$value mod 3 = 0"));
    let place = |facets: &Facets| facets.assertions().first().map(|assertion| assertion.test().as_ptr());
    assert!(place(base.facets()).is_some());
    assert_eq!(place(base.facets()), place(derived.facets()));
    // A copy that is changed leaves the first one as it was.
    let first = Assertion::new("$value instance of xs:integer").namespace("xs", XS);
    let _changed = first.clone().namespace("xs", "urn:x");
    assert!(Datatype::Integer.restrict().assertion(first).build().is_ok());
}

#[test]
fn ast_4_an_assertion_keeps_the_limits_of_the_step_that_gave_it() {
    let strict = Limits::new().assertion_steps(100);
    let long = || Datatype::Integer.restrict().assertion("every $i in 1 to 1000 satisfies $i > 0");
    let derived = built(built(long().limits(strict.clone())).restrict().assertion("$value > 0"));
    let error = derived.validate("1").unwrap_err();
    assert_eq!((error.kind(), error.limit()), (ErrorKind::Unsupported, Some(Limit::AssertionBudget)));
    let derived = built(long()).restrict().assertion("$value > 0").limits(strict);
    assert_eq!(answer(&built(derived), "1"), Ok(true));
}

#[test]
fn ast_5_a_test_without_a_static_error_makes_a_definition() {
    for expression in [
        "$value",
        "()",
        "1 div 0",
        ". = 1",
        "/a/b[c]",
        "$value + 'a'",
        "every $value in 1 to 2 satisfies $value > 0 (: hides the other one :)",
        "$value treat as element(*)",
    ] {
        assert!(Datatype::Integer.restrict().assertion(test(expression)).build().is_ok(), "{expression}");
    }
}

/// The error for a restriction by one assertion.
fn refusal(assertion: impl Into<Assertion>) -> DefinitionError {
    Datatype::Integer.restrict().assertion(assertion).build().unwrap_err()
}

#[test]
fn ast_5_a_test_with_a_static_error_is_refused_with_its_code_and_its_place() {
    for (test, code, position) in [
        ("$value >", "XPST0003", 8),
        ("", "XPST0003", 0),
        ("$other > 1", "XPST0008", 1),
        ("f($value)", "XPST0017", 0),
        ("$value instance of integer", "XPST0051", 19),
        ("$value cast as xs:integer", "XPST0081", 15),
        ("schema-element(a)", "XPST0008", 15),
    ] {
        let error = refusal(test);
        assert_eq!(
            (error.kind(), error.facet()),
            (DefinitionErrorKind::Assertion, Some(FacetKind::Assertions)),
            "{test}"
        );
        assert_eq!((error.code(), error.position()), (Some(code), Some(position)), "{test}");
        assert!(error.is_violation(), "{test}");
    }
    let of_type = Assertion::new("$value cast as xs:NOTATION").namespace("xs", XS);
    assert_eq!(refusal(of_type).code(), Some("XPST0080"));
    let message = refusal("$value > 'a").to_string();
    assert_eq!(message, "not a valid XPath expression at byte 11, because the string literal is not closed");
}

#[test]
fn an_error_says_which_of_several_assertions_has_the_fault() {
    let restriction = Datatype::Integer.restrict().assertion("$value > 1").assertion("$value +");
    let error = restriction.build().unwrap_err();
    assert_eq!((error.code(), error.position(), error.index()), (Some("XPST0003"), Some(8), Some(1)));
    let message = error.to_string();
    assert!(
        message.starts_with("assertion 2 is not a valid XPath expression at byte 8, because "),
        "{message}"
    );
}

#[test]
fn a_name_of_a_type_is_found_through_the_namespaces_of_the_assertion() {
    let test = "$value instance of xs:integer and $value instance of integer";
    let code = |assertion: Assertion| {
        let built = Datatype::Integer.restrict().assertion(assertion).build();
        built.err().and_then(|error| error.code().map(str::to_owned))
    };
    assert_eq!(code(Assertion::new(test)).as_deref(), Some("XPST0081"));
    assert_eq!(code(Assertion::new(test).namespace("xs", XS)).as_deref(), Some("XPST0051"));
    assert_eq!(code(Assertion::new(test).default_namespace(XS)).as_deref(), Some("XPST0081"));
    assert_eq!(code(Assertion::new(test).namespace("xs", XS).default_namespace(XS)), None);
    // The last binding of a prefix counts.
    assert_eq!(
        code(Assertion::new(test).namespace("xs", XS).namespace("xs", "urn:x").default_namespace(XS)).as_deref(),
        Some("XPST0051")
    );
}

#[test]
fn a_test_that_nests_too_deeply_is_unsupported() {
    let deep = format!("{}1{}", "not(".repeat(300), ")".repeat(300));
    let error = Datatype::Integer.restrict().assertion("$value > 1").assertion(deep).build().unwrap_err();
    assert_eq!(error.index(), Some(1));
    assert_eq!((error.kind(), error.limit()), (DefinitionErrorKind::Unsupported, Some(Limit::Nesting)));
    assert_eq!((error.facet(), error.code()), (Some(FacetKind::Assertions), None));
    assert!(!error.is_violation());
}
