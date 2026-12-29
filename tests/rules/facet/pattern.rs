//! `pattern`.

use crate::facet::{assert_refused_by, assert_valid, built};
use xsd_rs::{
    Datatype,
    SimpleType,
    error::ErrorKind,
    facet::{FacetKind, Pattern},
};

/// The patterns of a datatype as they are written.
fn patterns(simple_type: &SimpleType) -> Vec<&str> {
    simple_type.facets().patterns().iter().map(Pattern::as_str).collect()
}

#[test]
fn pat_1_the_value_is_a_set_of_expressions_that_is_never_empty() {
    assert!(Datatype::String.facets().patterns().is_empty());
    let all = built(Datatype::String.restrict().pattern(""));
    assert_eq!(patterns(&all), [""]);
    assert_valid(&all, &[""]);
    assert_refused_by(&all, FacetKind::Pattern, &["a", " "]);
    let twice = built(all.restrict().pattern("a?"));
    assert_eq!(patterns(&twice), ["", "a?"]);
}

#[test]
fn pat_2_an_expression_matches_the_whole_literal() {
    let zip = built(Datatype::String.restrict().pattern("[0-9]{5}(-[0-9]{4})?"));
    assert_valid(&zip, &["12345", "12345-6789"]);
    assert_refused_by(&zip, FacetKind::Pattern, &["", "1234", "123456", " 12345", "12345-", "12345\n"]);
    // The literal is asked and not the value.
    let price = built(Datatype::Decimal.restrict().pattern(r"[0-9]+\.[0-9]{2}"));
    assert_valid(&price, &["12.50", "0.00"]);
    assert_refused_by(&price, FacetKind::Pattern, &["12.5", "12.500", "+12.50", "-1.00"]);
    let digits = built(Datatype::Boolean.restrict().pattern("[01]"));
    assert_valid(&digits, &["0", "1"]);
    assert_refused_by(&digits, FacetKind::Pattern, &["true"]);
}

#[test]
fn pat_3_the_patterns_of_all_steps_hold() {
    let short = built(Datatype::Token.restrict().pattern(".{2,4}"));
    let upper = built(short.restrict().pattern("[A-Z]*"));
    assert_eq!(patterns(&upper), [".{2,4}", "[A-Z]*"]);
    assert_valid(&upper, &["AB", "ABCD"]);
    assert_refused_by(&upper, FacetKind::Pattern, &["A", "ABCDE", "abc"]);
    // A step without a pattern keeps them, and so do the patterns of a built-in datatype.
    assert_eq!(patterns(&built(upper.restrict().max_length(3))), [".{2,4}", "[A-Z]*"]);
    let odd = built(Datatype::UnsignedByte.restrict().pattern("[0-9]*[13579]"));
    assert_eq!(patterns(&odd), [r"[\-+]?[0-9]+", "[0-9]*[13579]"]);
    assert_eq!(odd.validate("+7").unwrap_err().facet(), Some(FacetKind::Pattern));
    assert_eq!(odd.validate("7.").unwrap_err().kind(), ErrorKind::Lexical);
}

#[test]
fn pat_4_the_patterns_of_one_step_are_alternatives() {
    let code = built(Datatype::Token.restrict().pattern("[A-Z]{3}").pattern("[0-9]{3}|x"));
    assert_eq!(patterns(&code), ["[A-Z]{3}|[0-9]{3}|x"]);
    assert_valid(&code, &["EUR", "978", "x"]);
    assert_refused_by(&code, FacetKind::Pattern, &["EU", "EUR978", "xx"]);
}

#[test]
fn pat_5_the_pattern_of_a_list_is_about_its_literal() {
    // The example of section 2.4.1.2.
    let list = SimpleType::list_of(Datatype::Integer).unwrap();
    let list = built(list.restrict().pattern(r"123 (\d+\s)*456"));
    assert_valid(&list, &["123 456", "123 987 456", "123 987 567 456"]);
    assert_refused_by(&list, FacetKind::Pattern, &["123", "456", "", "123 456 789", "123 +987 456"]);
    let items = SimpleType::list_of(built(Datatype::Integer.restrict().pattern("[0-9]{3}"))).unwrap();
    assert_valid(&items, &["", "123", "123 456"]);
    let error = items.validate("123 45").unwrap_err();
    assert_eq!((error.facet(), error.item_range()), (Some(FacetKind::Pattern), Some(4..6)));
    assert_eq!(Some(error.simple_type()), items.item_type().as_ref());
}
