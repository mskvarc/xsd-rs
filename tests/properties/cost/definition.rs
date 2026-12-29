//! The operations of the datatypes that a caller defines, and making them.

use crate::cost::{assert_alike, assert_linear, digits, shortest};
use xsd_rs::{
    Datatype,
    SimpleType,
    Value,
    definition::Restriction,
    facet::{ExplicitTimezone, WhiteSpace},
};

/// Makes a literal of about this length.
type Literal = fn(usize) -> String;

/// Datatypes with each facet, and literals of about any length that they accept.
fn definitions() -> Vec<(SimpleType, Literal)> {
    let built = |restriction: Restriction<'_>| restriction.build().unwrap();
    let decimal = built(Datatype::Decimal.restrict().min_inclusive(0).max_exclusive(100).pattern("[0-9.]*"));
    let words = SimpleType::list_of(Datatype::Token).unwrap();
    let numbers = SimpleType::list_of(built(Datatype::Integer.restrict().max_inclusive(100).pattern("[0-9]*"))).unwrap();
    let either = SimpleType::union_of([&numbers, &words]).unwrap();
    let small = built(Datatype::Integer.restrict().assertion("$value lt 100"));
    let zeros: Literal = |length| format!("0.{}", digits(length));
    let items: Literal = |length| format!("1{}", " 23 ab".repeat(length / 6));
    vec![
        (
            built(Datatype::String.restrict().white_space(WhiteSpace::Collapse).min_length(1).pattern("[^x]*")),
            |length| format!("a{}", " \u{ff21}".repeat(length / 4)),
        ),
        (built(Datatype::AnyUri.restrict().max_length(1 << 40)), |length| "a b".repeat(length / 3)),
        (decimal.clone(), zeros),
        (built(decimal.restrict().total_digits(1 << 40).fraction_digits(1 << 39)), zeros),
        (built(Datatype::HexBinary.restrict().max_length(1 << 40).pattern("[0-9a-zA-Z]*")), |length| {
            "0fB7".repeat(length / 4)
        }),
        (
            built(Datatype::DateTime.restrict().explicit_timezone(ExplicitTimezone::Required).pattern(".*Z")),
            |length| format!("2002-10-10T12:00:00.5{}Z", "0".repeat(length)),
        ),
        (built(words.restrict().max_length(1 << 40).pattern("[^x]*")), items),
        (built(numbers.restrict().min_length(1)), |length| format!("1{}", " 23".repeat(length / 3))),
        (either.clone(), items),
        (built(either.restrict().pattern("[^x]*")), items),
        (built(either.restrict().assertion("count($value) ge 1")), items),
        (SimpleType::list_of(small).unwrap(), |length| format!("1{}", " 23".repeat(length / 3))),
        (built(Datatype::String.restrict().assertion("starts-with($value, 'a')")), |length| {
            "a".repeat(length)
        }),
    ]
}

#[test]
fn cost_3_the_size_of_an_integer_costs_an_assertion_nothing() {
    let datatype = Datatype::Integer.restrict().assertion("$value mod 7 ne 9").build().unwrap();
    for (large, small) in [
        ("999999999999999999", "100000000000000000"),
        ("9999999999999999999", "1000000000000000000"),
        ("-999999999999999999", "-100000000000000000"),
    ] {
        assert_alike(&|text| assert!(datatype.validate(text).is_ok()), large, small);
        assert_alike(&|text| assert!(datatype.validate(text).is_ok()), small, large);
    }
}

#[test]
fn every_operation_of_a_definition_is_linear() {
    for (simple_type, literal) in definitions() {
        let assert = |operation: &str, body: &dyn Fn(&str) -> bool| {
            let body = |text: &String| assert!(body(text), "{operation} fails for {simple_type:?}");
            assert_linear(&format!("{operation} for {simple_type:?}"), body, literal);
        };
        assert("validate", &|text| simple_type.validate(text).is_ok());
        assert("parse", &|text| simple_type.parse(text).is_ok());
        assert("canonicalize", &|text| simple_type.canonicalize(text).is_ok());
        assert("normalize_white_space", &|text| !simple_type.normalize_white_space(text).is_empty());
        assert("a refusal", &|text| simple_type.validate(&format!("{text}\u{1}")).is_err());
        let value = |length| simple_type.parse(&literal(length)).unwrap();
        let contains = |value: &Value| assert_ne!(simple_type.contains(value), Ok(false));
        assert_linear(&format!("contains for {simple_type:?}"), contains, value);
    }
}

/// So many decimals, each of which is written in a second way too.
fn numbers(count: usize) -> Vec<String> {
    (0..count).map(|number| format!("{number}.50")).collect()
}

/// A restriction of a datatype that enumerates these literals.
fn enumerated(datatype: Datatype, literals: &[String]) -> SimpleType {
    datatype.restrict().enumeration(literals).build().unwrap()
}

#[test]
fn making_an_enumeration_is_linear_and_a_check_does_not_walk_over_it() {
    for datatype in [Datatype::Decimal, Datatype::Double, Datatype::String] {
        assert_linear(
            &format!("an enumeration of {datatype}"),
            |literals: &Vec<String>| {
                enumerated(datatype, literals);
            },
            |length| numbers(length / 8),
        );
        let (few, many) = (enumerated(datatype, &numbers(32)), enumerated(datatype, &numbers(32_768)));
        let check = |simple_type: &SimpleType| {
            for literal in ["0.50", "15.50", "31.50"] {
                assert_eq!(simple_type.validate(literal), Ok(()));
            }
            assert!(simple_type.validate("0.75").is_err());
        };
        let ratios = (0..20).map(|_| shortest(&check, &many).as_secs_f64() / shortest(&check, &few).as_secs_f64());
        // A walk over the values takes about 1,000 times as long.
        let ratios = ratios.take_while(|ratio| *ratio > 10.0).collect::<Vec<_>>();
        assert!(ratios.len() < 20, "a check takes {ratios:.0?} times as long among 1,024 times the values");
    }
}
