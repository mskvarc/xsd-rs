//! Boolean, the decimals, the integers and the floating-point numbers (XSD 1.1 Part 2 sections 3.3.2 to 3.3.5 and 3.4.13
//! to 3.4.25).

use crate::{
    automaton::Automaton,
    generator::literals,
    lexical_spaces::{assert_lexical_space, assert_on_slots, is_literal},
};
use std::ops::RangeInclusive;
use xsd_rs::{
    XsdType,
    error::ErrorKind,
    literal::Lexical,
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
};

const DECIMAL: &str = r"(\+|-)?([0-9]+(\.[0-9]*)?|\.[0-9]+)";
const FLOAT: &str = r"(\+|-)?([0-9]+(\.[0-9]*)?|\.[0-9]+)([Ee](\+|-)?[0-9]+)?|(\+|-)?INF|NaN";
const INTEGER: &str = r"[\-+]?[0-9]+";

const SIGNS: &[&str] = &["", "+", "-", "--", "+-"];
const MANTISSAS: &[&str] = &[
    "", "0", "7", "42", "007", "1.", "0.", ".5", ".05", "1.5", "12.50", ".", "..5", "1..5", "1.5.", "a", "1a", " 1", "1 ", "INF", "+INF", "-INF", "NaN",
    "+NaN", "-NaN", "inf", "Inf", "INFINITY", "nan", "NAN", "+.", "-.", "-.E6", "1.e5", ".5E-1", "E5", "1E", "1E+",
];
const EXPONENTS: &[&str] = &[
    "",
    "E6",
    "e5",
    "E+5",
    "e-5",
    "E-1",
    "E0",
    "E",
    "e",
    "E+",
    "e-",
    "E5.",
    "E.5",
    "E1.5",
    "EE5",
    "E+-5",
    "E99999999999999999999",
    "e-99999999999999999999",
    "E 5",
    "x",
];
const ALPHABET: &str = "0123456789+-.EeINFaf ";

#[test]
fn boolean() {
    let slots = &[&["", "true", "false", "1", "0", "TRUE", "t", "fals"][..], &["", " ", "e", "1", "true"]];
    assert_on_slots::<bool>("true|false|1|0", slots, "truefals10 T");
}

#[test]
fn decimal() {
    assert_on_slots::<Decimal>(DECIMAL, &[SIGNS, MANTISSAS, EXPONENTS], ALPHABET);
}

#[test]
fn float_and_double() {
    assert_on_slots::<Float>(FLOAT, &[SIGNS, MANTISSAS, EXPONENTS], ALPHABET);
    assert_on_slots::<Double>(FLOAT, &[SIGNS, MANTISSAS, EXPONENTS], ALPHABET);
}

/// Integers near the bounds of the datatype `T`, whose Rust values are those of `range`.
fn integers(bounds: &[i128]) -> Vec<String> {
    let mut magnitudes = ["", "0", "1", "9", "10", "05", "0a", "5.", "5.0", " 5", "99999999999999999999"]
        .map(String::from)
        .to_vec();
    for bound in bounds {
        magnitudes.extend([bound - 1, *bound, bound + 1].map(|near| near.unsigned_abs().to_string()));
    }
    let magnitudes = magnitudes.iter().map(String::as_str).collect::<Vec<_>>();
    literals(
        &[SIGNS, &["", "0", "000000000000000000000000"], &magnitudes],
        "0123456789+-. ",
        is_literal::<Integer>,
    )
}

/// The integer that a literal writes, or the nearest one that an `i128` holds.
fn clamped(literal: &str) -> i128 {
    match literal.parse() {
        Ok(value) => value,
        Err(_) if literal.starts_with('-') => i128::MIN,
        Err(_) => i128::MAX,
    }
}

/// Asserts that `T` accepts the integers of `range`, and refuses each other one without a place.
fn assert_range<T: XsdType>(range: &RangeInclusive<i128>) {
    let automaton = Automaton::new(INTEGER);
    let bounds = [*range.start(), *range.end()].map(|bound| bound.clamp(-(1 << 70), 1 << 70));
    let mut accepted = 0;
    for text in integers(&bounds) {
        let position = automaton.fault(&text);
        let is_expected = position.is_none() && range.contains(&clamped(&text));
        match Lexical::<T>::new(&text) {
            Ok(_) => assert!(is_expected, "{text:?} is no literal of {}", T::DATATYPE),
            Err(error) => {
                assert!(!is_expected, "{text:?} is a literal of {}", T::DATATYPE);
                let found = (error.kind(), error.position(), error.simple_type().clone());
                assert_eq!(found, (ErrorKind::Lexical, position, T::DATATYPE.into()), "{text:?}");
            }
        }
        accepted += usize::from(is_expected);
    }
    assert!(accepted > 0, "no text is a literal of {}", T::DATATYPE);
}

#[test]
fn integer() {
    assert_lexical_space::<Integer>(INTEGER, &integers(&[]));
}

#[test]
fn integers_without_a_bound_on_one_side() {
    assert_range::<NonPositiveInteger>(&(i128::MIN..=0));
    assert_range::<NegativeInteger>(&(i128::MIN..=-1));
    assert_range::<NonNegativeInteger>(&(0..=i128::MAX));
    assert_range::<PositiveInteger>(&(1..=i128::MAX));
}

#[test]
fn integers_with_two_bounds() {
    assert_range::<i64>(&(-9_223_372_036_854_775_808..=9_223_372_036_854_775_807));
    assert_range::<i32>(&(-2_147_483_648..=2_147_483_647));
    assert_range::<i16>(&(-32_768..=32_767));
    assert_range::<i8>(&(-128..=127));
    assert_range::<u64>(&(0..=18_446_744_073_709_551_615));
    assert_range::<u32>(&(0..=4_294_967_295));
    assert_range::<u16>(&(0..=65_535));
    assert_range::<u8>(&(0..=255));
}
