//! Which one of several patterns or assertions an error names.

use crate::{
    definition::{list_of, union_of},
    facet::built,
};
use xsd_rs::{
    Datatype,
    Error,
    SimpleType,
    TypedValue,
    definition::{Assertion, Limits, Restriction},
    error::ErrorKind,
    facet::{FacetKind, Pattern},
};

/// The facet that refused and the number of the pattern or the assertion.
type Place = (Option<FacetKind>, Option<usize>);

/// The place in an error.
fn place(error: &Error) -> Place {
    (error.facet(), error.facet_index())
}

/// The place of a pattern.
const fn pattern(index: usize) -> Place {
    (Some(FacetKind::Pattern), Some(index))
}

/// The place of an assertion.
const fn assertion(index: usize) -> Place {
    (Some(FacetKind::Assertions), Some(index))
}

/// The place in the refusal of a literal, which is the same whether the literal is checked, read or rewritten.
#[track_caller]
fn refused(simple_type: &SimpleType, literal: &str) -> Place {
    let error = simple_type.validate(literal).expect_err(literal);
    assert_eq!(simple_type.parse(literal).as_ref(), Err(&error), "{literal:?}");
    assert_eq!(simple_type.canonicalize(literal).as_ref(), Err(&error), "{literal:?}");
    place(&error)
}

/// A restriction of a datatype by one step after the other, each with these assertions.
fn asserted(base: impl Into<SimpleType>, steps: &[&[&str]]) -> SimpleType {
    let test = |test: &&str| Assertion::new(*test).namespace("xs", "http://www.w3.org/2001/XMLSchema");
    steps.iter().fold(base.into(), |base, step| {
        built(step.iter().map(test).fold(base.restrict(), Restriction::assertion))
    })
}

#[test]
fn err_11_a_pattern_counts_one_for_each_step_with_that_of_the_built_in_datatype_first() {
    let word = built(Datatype::NmToken.restrict().pattern("[a-z]+").pattern("[0-9]+"));
    // A step without a pattern counts nothing.
    let three = built(built(word.restrict().max_length(9)).restrict().pattern(".{3}"));
    let patterns = three.facets().patterns().iter().map(Pattern::as_str).collect::<Vec<_>>();
    assert_eq!(patterns, [r"\c+", "[a-z]+|[0-9]+", ".{3}"]);
    assert_eq!([refused(&word, "a1"), refused(&three, "a1")], [pattern(1), pattern(1)]);
    assert_eq!([refused(&three, "ab"), refused(&three, "12")], [pattern(2), pattern(2)]);
    // The grammar of the built-in datatype refuses before its pattern does, and another facet has no number.
    assert_eq!(refused(&three, "a b"), (None, None));
    assert_eq!(refused(&built(word.restrict().length(2)), "abc"), (Some(FacetKind::Length), None));
    // The base type of this one has no pattern.
    assert_eq!(refused(&built(Datatype::Token.restrict().pattern("a")), "b"), pattern(0));
    // The patterns of a list and of a union are their own.
    assert_eq!(refused(&list_of(&three), "abc ab"), pattern(2));
    let either = union_of([three, Datatype::Integer.into()]);
    assert_eq!(refused(&built(either.restrict().pattern("a.*|1")), "abcd"), (None, None));
    assert_eq!(refused(&built(either.restrict().pattern("a.*|1")), "bcd"), pattern(0));
}

#[test]
fn err_11_a_value_and_a_canonical_representation_are_refused_by_a_pattern_with_its_number() {
    let word = built(Datatype::NmToken.restrict().pattern("[a-z]+"));
    let error = TypedValue::new(&word, Datatype::NmToken.parse("1").unwrap()).unwrap_err();
    assert_eq!((error.kind(), place(&error)), (ErrorKind::ValueSpace, pattern(1)));
    let two_digits = built(Datatype::Integer.restrict().pattern("[0-9]{2}"));
    let error = two_digits.canonicalize("01").unwrap_err();
    assert_eq!((error.kind(), place(&error)), (ErrorKind::NoCanonicalForm, pattern(1)));
}

#[test]
fn err_11_each_assertion_counts_with_those_of_the_base_type_first() {
    let number = asserted(Datatype::Integer, &[&["$value > 0", "$value < 100"], &["10 idiv ($value - 5) < 9"]]);
    for (literal, index) in [("0", 0), ("100", 1), ("101", 1), ("6", 2)] {
        assert_eq!(refused(&number, literal), assertion(index), "{literal}");
        let error = TypedValue::new(&number, Datatype::Integer.parse(literal).unwrap()).unwrap_err();
        assert_eq!((error.kind(), place(&error)), (ErrorKind::ValueSpace, assertion(index)), "{literal}");
    }
    // This test divides by zero, which counts as false.
    assert_eq!(refused(&number, "5"), assertion(2));
    // The item of a list has the number in its own datatype.
    let two = asserted(list_of(&number), &[&["count($value) = 2"]]);
    assert_eq!([refused(&two, "7 100"), refused(&two, "7")], [assertion(1), assertion(0)]);
}

#[test]
fn err_11_a_test_that_nobody_can_decide_has_no_number() {
    let without_steps = |test: &str| Datatype::Integer.restrict().assertion(test).limits(Limits::new().assertion_steps(0));
    let costly = built(without_steps("$value > 0"));
    let error = costly.validate("1").unwrap_err();
    assert_eq!((error.kind(), place(&error)), (ErrorKind::Unsupported, (None, None)));
    // A false one behind it is the reason for a refusal.
    assert_eq!(refused(&asserted(&costly, &[&["$value < 9"]]), "9"), assertion(1));
}

#[test]
fn err_11_an_assertion_that_leaves_a_list_open_has_its_number() {
    let numbers = list_of(union_of([Datatype::Integer, Datatype::Decimal]));
    let no_integer = "every $item in $value satisfies not($item instance of xs:integer)";
    let pair = asserted(&numbers, &[&["count($value) = 2", no_integer]]);
    let error = pair.contains(&numbers.parse("1.0 2.0").unwrap()).unwrap_err();
    assert_eq!((error.kind(), place(&error)), (ErrorKind::NoCanonicalForm, assertion(1)));
}

#[test]
fn err_11_a_number_never_counts_in_another_datatype_than_the_one_that_is_named() {
    // Another member type reads the text `1` as a number, which the assertion refuses.
    let text = asserted(union_of([Datatype::Integer, Datatype::String]), &[&["not($value instance of xs:integer)"]]);
    let one = Datatype::String.parse("1").unwrap();
    let error = text.canonical_text(&one).unwrap_err();
    assert_eq!((error.kind(), place(&error)), (ErrorKind::NoCanonicalForm, assertion(0)));
    assert_eq!(*error.simple_type(), text);
    // A list has no canonical representation then, and the assertion is not one of the list.
    let list = asserted(list_of(&text), &[&["count($value) > 0"]]);
    let words = Datatype::NmTokens.parse("a 1").unwrap();
    let error = list.canonical_text(&words).unwrap_err();
    assert_eq!((error.kind(), error.simple_type()), (ErrorKind::NoCanonicalForm, &list));
    assert_eq!(place(&error), (Some(FacetKind::Assertions), None));
    assert_eq!(error.reason().to_string(), "the facet assertions does not allow the canonical representation");
}
