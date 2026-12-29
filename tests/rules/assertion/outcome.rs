//! When a value passes a test (XSD 1.1 Part 2 section 4.3.13.3, Assertions Valid).

use crate::{
    assertion::{answer, asserted, test},
    definition::list_of,
};
use xsd_rs::{Datatype, SimpleType, definition::DefinitionErrorKind, error::ErrorKind, facet::FacetKind};

/// A base type, a test, and literals with whether the test holds for each.
type Row<'a> = (SimpleType, &'a str, &'a [(&'a str, bool)]);

/// Asserts the answers of each row, for the literal and for its value.
#[track_caller]
fn assert_answers(rows: &[Row<'_>]) {
    for (base, expression, literals) in rows {
        let simple_type = asserted(base, expression);
        for (literal, holds) in *literals {
            assert_eq!(answer(&simple_type, literal), Ok(*holds), "{expression} for {literal:?}");
            let value = base.parse(literal).unwrap();
            assert_eq!(simple_type.contains(&value), Ok(*holds), "{expression} for the value of {literal:?}");
        }
    }
}

#[test]
fn ast_2_a_value_passes_when_the_test_is_true() {
    let (integer, byte) = (SimpleType::from(Datatype::Integer), SimpleType::from(Datatype::UnsignedByte));
    assert_answers(&[
        // The two examples of section 4.3.13.
        (integer.clone(), "$value ne 0", &[("0", false), ("-0", false), ("7", true)]),
        (integer.clone(), "$value mod 3 eq 0", &[("9", true), ("-3", true), ("0", true), ("10", false)]),
        (byte.clone(), "$value mod 2 = 0", &[("4", true), ("3", false)]),
        (byte, "$value + 1 > $value", &[("255", true)]),
        (
            Datatype::Date.into(),
            "$value lt xs:date('2003-01-01')",
            &[("2002-10-10", true), ("2003-01-01", false)],
        ),
        (
            Datatype::HexBinary.into(),
            "string-length(string($value)) = 4",
            &[("0f0F", true), ("0F", false)],
        ),
        (
            list_of(Datatype::Integer),
            "count($value) = count(distinct-values($value))",
            &[("1 2 1", false), ("1 2 3", true), ("1 01", false), ("", true)],
        ),
        (integer, "every $i in 1 to 3, $j in $value satisfies $i ne $j", &[("2", false), ("4", true)]),
    ]);
}

#[test]
fn ast_2_the_test_has_no_context_item_and_no_position() {
    let byte = SimpleType::from(Datatype::UnsignedByte);
    let never: &[(&str, bool)] = &[("4", false), ("1", false)];
    assert_answers(&[
        (byte.clone(), ". mod 2 = 0", never),
        (byte.clone(), ". = $value", never),
        (byte.clone(), "position() = 1", never),
        (byte.clone(), "last() = 1", never),
        (byte.clone(), "a or true()", never),
        // A predicate has all three.
        (byte, "$value[. = 4 and position() = last()]", &[("4", true), ("1", false)]),
    ]);
}

#[test]
fn ast_2_the_result_is_converted_as_by_the_function_boolean() {
    assert_answers(&[
        (Datatype::Boolean.into(), "$value", &[("true", true), ("1", true), ("0", false)]),
        (Datatype::String.into(), "$value", &[("", false), ("false", true)]),
        (Datatype::AnyUri.into(), "$value", &[("", false), ("a", true)]),
        (Datatype::Decimal.into(), "$value", &[("0.0", false), ("0.1", true)]),
        (Datatype::Double.into(), "$value", &[("NaN", false), ("-0", false), ("INF", true)]),
        // A date has no effective boolean value, and neither have two numbers.
        (Datatype::Date.into(), "$value", &[("2002-10-10", false)]),
        (list_of(Datatype::Integer), "$value", &[("", false), ("0", false), ("1", true), ("1 1", false)]),
        (Datatype::Integer.into(), "()", &[("1", false)]),
    ]);
}

#[test]
fn ast_2_a_test_that_ends_with_an_error_is_false() {
    let integer = SimpleType::from(Datatype::Integer);
    assert_answers(&[
        (integer.clone(), "$value idiv 0 = 0", &[("4", false)]),
        (integer.clone(), "not($value idiv 0 = 0)", &[("4", false)]),
        (integer.clone(), "error()", &[("4", false)]),
        (integer.clone(), "xs:date(string($value)) > xs:date('2002-10-10')", &[("4", false)]),
        // An operand that is not needed raises nothing.
        (integer.clone(), "if ($value = 4) then true() else error()", &[("4", true), ("5", false)]),
        (integer, "$value = 4 or 1 idiv 0", &[("4", true), ("5", false)]),
    ]);
}

#[test]
fn err_10_the_refusal_by_an_assertion_has_the_code_of_the_error_that_the_test_raised() {
    for (expression, reason) in [
        ("$value ne 4", "the value does not pass the test `$value ne 4`"),
        (
            "$value lt '6'",
            "the test `$value lt '6'` ends with the error XPTY0004, because a value in the test has the wrong type",
        ),
        ("$value idiv 0 = 0", "the test `$value idiv 0 = 0` ends with the error FOAR0001"),
        (
            "matches(string($value), '(')",
            "the test `matches(string($value), '(')` ends with the error FORX0002",
        ),
        (
            ". = 4",
            "the test `. = 4` ends with the error XPDY0002, because the test asks for a context item, and the value is in `$value`",
        ),
        ("error()", "the test `error()` ends with the error FOER0000"),
        (
            "error(QName('urn:x', 'a'))",
            "the test `error(QName('urn:x', 'a'))` ends with an error of its own",
        ),
    ] {
        let error = asserted(Datatype::Integer, expression).validate("4").unwrap_err();
        assert_eq!((error.kind(), error.facet()), (ErrorKind::Facet, Some(FacetKind::Assertions)), "{expression}");
        assert_eq!(
            error.to_string(),
            format!("not allowed by a restriction of xs:integer, because {reason}"),
            "{expression}"
        );
    }
}

#[test]
fn ast_8_a_type_error_is_found_when_the_test_runs() {
    let integer = SimpleType::from(Datatype::Integer);
    assert_answers(&[
        (integer.clone(), "$value > 'a'", &[("4", false)]),
        (integer.clone(), "not($value > 'a')", &[("4", false)]),
        (integer.clone(), "$value + '1' = 5", &[("4", false)]),
        (integer.clone(), "$value is $value", &[("4", false)]),
        (integer.clone(), "$value | $value", &[("4", false)]),
        (integer.clone(), "$value treat as xs:string", &[("4", false)]),
        (integer, "if ($value = 4) then true() else $value > 'a'", &[("4", true), ("5", false)]),
    ]);
    // The only type errors that refuse a definition are static errors without the Static Typing Feature as well.
    let refused = Datatype::Integer.restrict().assertion(test("$value cast as xs:anyAtomicType"));
    let error = refused.build().unwrap_err();
    assert_eq!((error.kind(), error.code()), (DefinitionErrorKind::Assertion, Some("XPST0080")));
}
