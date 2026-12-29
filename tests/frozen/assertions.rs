//! What a test in XPath decides (XSD 1.1 Part 2 section 4.3.13.3, Part 1 sections 3.13.4.2 and 3.13.6.2).

use xsd_rs::{
    Datatype,
    Error,
    SimpleType,
    TypedValue,
    definition::{Assertion, DefinitionErrorKind, Limits},
    error::{ErrorKind, Limit},
    facet::FacetKind,
};

/// The namespace of the built-in datatypes.
const XS: &str = "http://www.w3.org/2001/XMLSchema";

/// The restriction of a datatype by one test, in which `xs` stands for the namespace of the built-in datatypes.
fn asserted(base: &SimpleType, test: &str) -> SimpleType {
    base.restrict().assertion(Assertion::new(test).namespace("xs", XS)).build().unwrap()
}

/// A datatype, a test, and literals with whether each passes.
type Row<'a> = (SimpleType, &'a str, &'a [(&'a str, bool)]);

/// Asserts the answers of each row, by the literal and by its value.
fn assert_answers(rows: &[Row<'_>]) {
    for (base, test, literals) in rows {
        let simple_type = asserted(base, test);
        for (literal, passes) in *literals {
            assert_eq!(simple_type.validate(literal).is_ok(), *passes, "{test} for {literal:?}");
            let value = base.parse(literal).unwrap();
            assert_eq!(simple_type.contains(&value), Ok(*passes), "{test} for the value of {literal:?}");
        }
    }
}

#[test]
fn a_value_passes_a_test_whose_result_is_true() {
    let integers = SimpleType::list_of(Datatype::Integer).unwrap();
    assert_answers(&[
        // The two examples of section 4.3.13.
        (Datatype::Integer.into(), "$value ne 0", &[("7", true), ("-0", false)]),
        (Datatype::Integer.into(), "$value mod 3 eq 0", &[("9", true), ("10", false)]),
        (integers.clone(), "count($value) mod 2 = 0", &[("1 2", true), ("1 2 3", false), ("", true)]),
        // A result that is no boolean is converted as by the function `boolean`.
        (Datatype::String.into(), "$value", &[("false", true), ("", false)]),
        (Datatype::Double.into(), "$value", &[("0.5", true), ("NaN", false), ("-0", false)]),
        (integers, "$value", &[("1", true), ("", false)]),
    ]);
}

#[test]
fn a_value_passes_every_assertion_of_its_datatype_and_of_the_base_types() {
    let even = asserted(&Datatype::Integer.into(), "$value mod 2 = 0");
    let sixth = asserted(&even, "$value mod 3 = 0");
    for (literal, passes) in [("6", true), ("+12", true), ("4", false), ("3", false)] {
        assert_eq!(sixth.validate(literal).is_ok(), passes, "{literal:?}");
        assert_eq!(sixth.contains(&Datatype::Integer.parse(literal).unwrap()), Ok(passes), "{literal:?}");
    }
    let tests = sixth.facets().assertions().iter().map(Assertion::test).collect::<Vec<_>>();
    assert_eq!(tests, ["$value mod 2 = 0", "$value mod 3 = 0"]);
}

#[test]
fn a_test_sees_the_value_under_its_nearest_built_in_datatype() {
    let small = Datatype::Short.restrict().max_inclusive(100).build().unwrap();
    let number_or_day = SimpleType::union_of([Datatype::Byte, Datatype::Date]).unwrap();
    assert_answers(&[
        (small.clone(), "$value instance of xs:short", &[("7", true)]),
        (small.clone(), "$value instance of xs:byte", &[("7", false)]),
        (SimpleType::list_of(small).unwrap(), "$value instance of xs:short*", &[("7 8", true)]),
        (number_or_day, "$value instance of xs:byte", &[("7", true), ("2002-10-10", false)]),
    ]);
}

#[test]
fn a_test_has_no_context_item_and_no_other_variable() {
    let seven: &[(&str, bool)] = &[("7", false)];
    assert_answers(&[
        (Datatype::Integer.into(), ". = 7", seven),
        (Datatype::Integer.into(), "position() = 1", seven),
        (Datatype::Integer.into(), "last() = 1", seven),
        // A predicate has all three.
        (Datatype::Integer.into(), "$value[. = 7 and position() = last()] = 7", &[("7", true)]),
    ]);
    let other = Datatype::Integer.restrict().assertion("$other = 7").build().unwrap_err();
    assert_eq!(other.code(), Some("XPST0008"));
}

#[test]
fn the_functions_of_xpath_have_no_prefix_and_every_prefix_needs_a_binding() {
    let code = |test: Assertion| {
        let refused = Datatype::Integer.restrict().assertion(test).build().err()?;
        refused.code().map(String::from)
    };
    let unbound = Some(String::from("XPST0081"));
    assert_eq!(code(Assertion::new("count($value) = 1")), None);
    assert_eq!(code(Assertion::new("fn:count($value) = 1")), unbound);
    let functions = "http://www.w3.org/2005/xpath-functions";
    assert_eq!(code(Assertion::new("fn:count($value) = 1").namespace("fn", functions)), None);
    assert_eq!(code(Assertion::new("$value instance of xs:integer")), unbound);
    assert_eq!(code(Assertion::new("$value instance of xs:integer").namespace("xs", XS)), None);
    assert_eq!(code(Assertion::new("$value instance of integer").default_namespace(XS)), None);
}

#[test]
fn a_test_that_ends_with_an_error_counts_as_false() {
    let seven: &[(&str, bool)] = &[("7", false)];
    assert_answers(&[
        (Datatype::Integer.into(), "$value idiv 0 = 0", seven),
        (Datatype::Integer.into(), "not($value idiv 0 = 0)", seven),
        (Datatype::Integer.into(), "error()", seven),
        // A type error is found when the test runs, and the definition is made.
        (Datatype::Integer.into(), "$value > 'a'", seven),
        (Datatype::Date.into(), "$value mod 2 = 0", &[("2002-10-10", false)]),
        // An operand that is not needed ends with nothing.
        (
            Datatype::Integer.into(),
            "if ($value = 7) then true() else error()",
            &[("7", true), ("8", false)],
        ),
    ]);
}

#[test]
fn a_false_test_refuses_a_literal_and_a_value_by_the_facet_assertions() {
    let odd = asserted(&Datatype::Integer.into(), "$value mod 2 = 1");
    let facts = |error: Error| {
        assert_eq!((error.simple_type(), error.position(), error.is_violation()), (&odd, None, true));
        (error.kind(), error.facet())
    };
    let assertions = Some(FacetKind::Assertions);
    assert_eq!(odd.validate("8").map_err(facts), Err((ErrorKind::Facet, assertions)));
    assert_eq!(odd.parse("8").map(|_| ()).map_err(facts), Err((ErrorKind::Facet, assertions)));
    let eight = Datatype::Integer.parse("8").unwrap();
    assert_eq!(odd.contains(&eight), Ok(false));
    assert_eq!(odd.canonical_text(&eight).map_err(facts), Err((ErrorKind::ValueSpace, assertions)));
    assert_eq!(
        TypedValue::new(&odd, eight).map(|_| ()).map_err(facts),
        Err((ErrorKind::ValueSpace, assertions))
    );
}

/// A test that is true for 7 and has no step to be evaluated with.
const COSTLY: &str = "$value > 0";

/// `xs:integer` restricted by one test after the other. A test that contains [`COSTLY`] may take no step at all.
fn limited(tests: &[&str]) -> SimpleType {
    tests.iter().fold(SimpleType::from(Datatype::Integer), |base, test| {
        let limits = if test.contains(COSTLY) {
            Limits::new().assertion_steps(0)
        } else {
            Limits::new()
        };
        base.restrict().limits(limits).assertion(*test).build().unwrap()
    })
}

/// The kind, the limit and the facet of an error that blames no literal.
fn undecided(error: &Error) -> (ErrorKind, Option<Limit>, Option<FacetKind>) {
    assert!(!error.is_violation());
    (error.kind(), error.limit(), error.facet())
}

#[test]
fn a_test_that_uses_up_its_budget_is_unsupported() {
    let expected = Err((ErrorKind::Unsupported, Some(Limit::AssertionBudget), None));
    let costly = limited(&[COSTLY]);
    assert_eq!(costly.validate("7").map_err(|error| undecided(&error)), expected);
    let seven = Datatype::Integer.parse("7").unwrap();
    assert_eq!(costly.contains(&seven).map(|_| ()).map_err(|error| undecided(&error)), expected);
    // The function `not` does not turn it into an answer.
    let hidden = limited(&["not($value > 0)"]);
    assert_eq!(hidden.validate("7").map_err(|error| undecided(&error)), expected);
}

#[test]
fn a_false_test_decides_beside_one_that_nobody_can_decide() {
    for tests in [[COSTLY, "$value = 7"], ["$value = 7", COSTLY]] {
        let datatype = limited(&tests);
        assert_eq!(datatype.validate("8").unwrap_err().facet(), Some(FacetKind::Assertions), "{tests:?}");
        assert_eq!(datatype.validate("7").unwrap_err().kind(), ErrorKind::Unsupported, "{tests:?}");
    }
}

/// Tests with a static error, its code and its place, which is the length of a test that ends too early.
const STATIC_ERRORS: &[(&str, &str, usize)] = &[
    ("$value >", "XPST0003", 8),
    ("count($value", "XPST0003", 12),
    ("$value = 'a", "XPST0003", 11),
    ("$other = 7", "XPST0008", 1),
    ("counts($value) = 1", "XPST0017", 0),
    ("count() = 1", "XPST0017", 0),
    ("$value instance of xs:whole", "XPST0051", 19),
    ("$value cast as xs:NOTATION", "XPST0080", 15),
    ("$value instance of x:whole", "XPST0081", 19),
];

#[test]
fn a_definition_reports_the_static_error_of_a_test_with_its_code_and_its_place() {
    for (test, code, position) in STATIC_ERRORS {
        let test = Assertion::new(*test).namespace("xs", XS);
        let error = Datatype::Integer.restrict().assertion("true()").assertion(test.clone()).build().unwrap_err();
        assert_eq!((error.kind(), error.facet()), (DefinitionErrorKind::Assertion, Some(FacetKind::Assertions)));
        assert_eq!(
            (error.code(), error.position(), error.index()),
            (Some(*code), Some(*position), Some(1)),
            "{test:?}"
        );
        assert!(error.is_violation(), "{test:?}");
    }
    let unbound = Assertion::new("xs:QName('p:a') = xs:QName('a')").namespace("xs", XS);
    let error = Datatype::Integer.restrict().assertion(unbound).build().unwrap_err();
    assert_eq!((error.kind(), error.code()), (DefinitionErrorKind::Assertion, Some("FONS0004")));
}
