//! What a test can use beside `$value` (XSD 1.1 Part 1 sections 3.13.4.2, 3.13.6.1 and 3.13.6.2).

use crate::{
    assertion::{XS, answer, asserted, test},
    definition::{list_of, union_of},
    facet::{built, datatypes},
};
use xsd_rs::{
    Context,
    Datatype,
    SimpleType,
    TypedValue,
    definition::{Assertion, DefinitionErrorKind},
    error::ErrorKind,
    facet::{FacetKind, Variety},
    temporal::TimezoneOffset,
};

/// The code of the static error of a test.
fn code(assertion: Assertion) -> Option<String> {
    let error = Datatype::Integer.restrict().assertion(assertion).build().err()?;
    assert_eq!(error.kind(), DefinitionErrorKind::Assertion);
    error.code().map(str::to_owned)
}

#[test]
fn ast_6_the_names_are_those_of_the_assertion_and_of_every_schema() {
    // The functions of XPath need no prefix, and a prefix for them needs a binding.
    let functions = "http://www.w3.org/2005/xpath-functions";
    assert_eq!(code(Assertion::new("count($value) = 1")), None);
    assert_eq!(code(Assertion::new("f:count($value) = 1").namespace("f", functions)), None);
    for (assertion, expected) in [
        (Assertion::new("fn:count($value) = 1"), "XPST0081"),
        (Assertion::new("xs:integer($value) = 1"), "XPST0081"),
        (test("$other = 1"), "XPST0008"),
        (test("$xs:value = 1"), "XPST0008"),
        (test("counts($value) = 1"), "XPST0017"),
        (test("count() = 1"), "XPST0017"),
        (test("xs:NOTATION('a')"), "XPST0017"),
        (test("$value instance of xs:NMTOKENS"), "XPST0051"),
        (test("xs:NMTOKENS('a b')"), "XPST0017"),
        (test("xs:IDREFS('a b')"), "XPST0017"),
        (test("xs:ENTITIES('a b')"), "XPST0017"),
        // The default namespace is that of types and not that of functions or variables.
        (Assertion::new("integer($value)").default_namespace(XS), "XPST0017"),
    ] {
        assert_eq!(code(assertion.clone()).as_deref(), Some(expected), "{assertion:?}");
    }
    // A datatype of the caller is no part of the schema that a test sees.
    let share = Datatype::Integer.restrict().build().unwrap().named("urn:x", "share").unwrap();
    let refused = share.restrict().assertion(Assertion::new("$value instance of x:share").namespace("x", "urn:x"));
    assert_eq!(refused.build().unwrap_err().code(), Some("XPST0051"));
}

#[test]
fn ast_6_a_binding_of_the_empty_prefix_is_not_the_default_namespace() {
    let test = || Assertion::new("$value instance of integer");
    assert_eq!(code(test().namespace("", XS)).as_deref(), Some("XPST0051"));
    assert_eq!(code(test().namespace("", "urn:x").default_namespace(XS)), None);
    assert_eq!(code(test().default_namespace(XS).namespace("", "urn:x")), None);
    assert_eq!(code(test().default_namespace("urn:x").namespace("", XS)).as_deref(), Some("XPST0051"));
}

#[test]
fn ast_6_the_namespaces_of_the_context_of_a_restriction_do_not_reach_a_test() {
    let context = Context::new().namespace("xs", XS);
    let step = || Datatype::Integer.restrict_in(&context);
    let error = step().assertion("$value instance of xs:integer").build().unwrap_err();
    assert_eq!(error.code(), Some("XPST0081"));
    assert_eq!(
        error.to_string(),
        "not a valid XPath expression at byte 19, because the prefix is not among the namespaces of the assertion"
    );
    assert!(step().assertion(test("$value instance of xs:integer")).build().is_ok());
}

#[test]
fn ast_6_every_atomic_datatype_but_notation_has_a_constructor_function() {
    for datatype in datatypes().filter(|datatype| datatype.variety() == Some(Variety::Atomic)) {
        let expected = (datatype == Datatype::Notation).then_some("XPST0017");
        assert_eq!(code(test(&format!("{datatype}($value)"))).as_deref(), expected, "{datatype}");
    }
}

#[test]
fn ast_6_the_surroundings_of_a_test_are_fixed() {
    for (expression, holds) in [
        ("default-collation() = 'http://www.w3.org/2005/xpath-functions/collation/codepoint'", true),
        ("compare('a', 'B') = 1", true),
        ("empty(static-base-uri())", true),
        ("empty(collection())", true),
        ("doc-available('http://example.org/a.xml')", false),
        ("doc('http://example.org/a.xml')", false),
        // Without the compatibility with XPath 1.0 a text is no number, and only the first of two items never counts alone.
        ("$value = '7'", false),
        ("string((1, 2)) = '1'", false),
        ("implicit-timezone() = xs:dayTimeDuration('PT0S')", true),
    ] {
        assert_eq!(answer(&asserted(Datatype::Integer, expression), "7"), Ok(holds), "{expression}");
    }
    let based = test("string(static-base-uri()) = 'http://example.org/a'").base_uri("http://example.org/a");
    assert_eq!(answer(&built(Datatype::Integer.restrict().assertion(based)), "7"), Ok(true));
}

#[test]
fn ast_6_a_date_without_an_offset_has_the_implicit_time_zone_in_a_test_alone() {
    // Midnight of the date without an offset is 00:00Z by the test. For the facet it can be 14 hours before or after that.
    let step = Datatype::Date.restrict();
    let by_facet = built(step.clone().min_inclusive("2002-10-10Z"));
    let by_test = built(step.assertion(test("$value ge xs:date('2002-10-10Z')")));
    assert_eq!(by_facet.validate("2002-10-10").unwrap_err().facet(), Some(FacetKind::MinInclusive));
    assert_eq!(answer(&by_test, "2002-10-10"), Ok(true));
    let both = built(by_facet.restrict().assertion(test("$value ge xs:date('2002-10-10Z')")));
    assert_eq!(both.validate("2002-10-10").unwrap_err().facet(), Some(FacetKind::MinInclusive));
    let ahead = Context::partial().implicit_timezone(TimezoneOffset::from_minutes(60).unwrap());
    assert_eq!(by_test.validate_in("2002-10-10", &ahead).unwrap_err().facet(), Some(FacetKind::Assertions));
}

#[test]
fn ctx_6_the_context_says_what_time_it_is() {
    let past = asserted(Datatype::Date, "$value lt current-date()");
    let at = |now: &str| Context::partial().current_date_time(xsd_rs::parse(now).unwrap());
    let is_past = |literal: &str, now: &str| {
        let (context, value) = (at(now), Datatype::Date.parse(literal).unwrap());
        let is_valid = past.validate_in(literal, &context).is_ok();
        assert_eq!(past.parse_in(literal, &context).is_ok(), is_valid);
        assert_eq!(past.contains_in(&value, &context), Ok(is_valid));
        assert_eq!(TypedValue::new_in(&past, value, &context).is_ok(), is_valid);
        assert_eq!(past.canonicalize_in(literal, &context).is_ok(), is_valid);
        assert_eq!(past.is_canonical_in(literal, &context).ok(), is_valid.then_some(true));
        is_valid
    };
    assert!(is_past("2002-10-09Z", "2002-10-10T00:00:00Z"));
    assert!(!is_past("2002-10-10Z", "2002-10-10T23:59:59Z"));
    assert!(is_past("2002-10-10Z", "2002-10-11T00:00:00Z"));
    // Without it the system clock does, where there is one.
    let answers = ["1970-01-01Z", "9999-01-01Z"].map(|literal| past.validate(literal).map_err(|error| error.kind()));
    if cfg!(feature = "std") {
        assert_eq!(answers, [Ok(()), Err(ErrorKind::Facet)]);
    } else {
        assert_eq!(answers, [Err(ErrorKind::NeedsContext); 2]);
        assert_eq!(
            past.validate("1970-01-01Z").unwrap_err().to_string(),
            "undecided for a restriction of xs:date, because an assertion asks for the current time, which neither the context nor a clock tells"
        );
    }
}

#[test]
fn ctx_6_one_call_reads_the_clock_once() {
    if cfg!(not(feature = "std")) {
        return;
    }
    // Which member type an item has depends on the microsecond. With a time for each item both of them would appear.
    let is_even = "floor(seconds-from-dateTime(current-dateTime()) * 1000000) mod 2 = 0";
    let even = asserted(Datatype::NcName, is_even);
    let item_type = union_of([&even, &SimpleType::from(Datatype::NcName)]);
    let list = list_of(&item_type);
    let literal = vec!["a"; 500].join(" ");
    let mut seen = [false; 2];
    for _ in 0..200 {
        let assessment = list.assess(&literal).unwrap();
        let is_even = |index| assessment.item_type(index) == Some(&even);
        assert!((0..500).all(|index| is_even(index) == is_even(0)));
        seen[usize::from(is_even(0))] = true;
    }
    assert_eq!(seen, [true; 2]);
    // The assertion of the list sees the time of the items, for a literal as well as for a value.
    let items = format!("if ({is_even}) then $value = 'a' else $value = 'b'");
    let odd = asserted(Datatype::NcName, &format!("$value = 'b' and not({is_even})"));
    let either = union_of([built(even.restrict().pattern("a")), odd]);
    let around = asserted(list_of(&either), &items);
    let value = |text: &str| Datatype::NmTokens.parse(text).unwrap();
    for _ in 0..200 {
        for text in ["a a a", "b b b"] {
            let refusal = around.validate(text).err().and_then(|error| error.facet());
            assert_ne!(refusal, Some(FacetKind::Assertions), "{text}");
            let refusal = TypedValue::new(&around, value(text)).err().filter(|error| *error.simple_type() == around);
            assert_eq!(refusal, None, "{text}");
        }
    }
}
