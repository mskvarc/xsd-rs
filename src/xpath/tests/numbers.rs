//! The functions on numbers (XQuery 1.0 and XPath 2.0 Functions and Operators section 6.4).

use crate::xpath::tests::{assert_results, result};
use std::format;

#[test]
fn xp_33_the_examples_of_the_section_hold() {
    assert_results(&[
        ("abs(10.5)", "(xs:decimal(10.5))"),
        ("abs(-10.5)", "(xs:decimal(10.5))"),
        ("ceiling(10.5)", "(xs:decimal(11))"),
        ("ceiling(-10.5)", "(xs:decimal(-10))"),
        ("floor(10.5)", "(xs:decimal(10))"),
        ("floor(-10.5)", "(xs:decimal(-11))"),
        ("round(2.5)", "(xs:decimal(3))"),
        ("round(2.4999)", "(xs:decimal(2))"),
        ("round(-2.5)", "(xs:decimal(-2))"),
        ("round-half-to-even(0.5)", "(xs:decimal(0))"),
        ("round-half-to-even(1.5)", "(xs:decimal(2))"),
        ("round-half-to-even(2.5)", "(xs:decimal(2))"),
        ("round-half-to-even(3.567812E+3, 2)", "(xs:double(3567.81))"),
        ("round-half-to-even(4.7564E-3, 2)", "(xs:double(0))"),
        ("round-half-to-even(35612.25, -2)", "(xs:decimal(35600))"),
        // The note of section 6.4.5. The nearest `xs:float` is a little below 150.015.
        ("round-half-to-even(xs:float(150.0150), 2)", "(xs:float(150.01))"),
        ("round-half-to-even(xs:decimal(150.0150), 2)", "(xs:decimal(150.02))"),
    ]);
}

#[test]
fn xp_33_a_binary_number_keeps_the_sign_of_its_zero() {
    assert_results(&[
        ("abs(-0e0)", "(xs:double(0))"),
        ("abs(xs:double('-INF'))", "(xs:double(INF))"),
        ("abs(xs:float('NaN'))", "(xs:float(NaN))"),
        ("ceiling(-0.5e0)", "(xs:double(-0))"),
        ("ceiling(-0e0)", "(xs:double(-0))"),
        ("floor(-0e0)", "(xs:double(-0))"),
        ("floor(0.5e0)", "(xs:double(0))"),
        ("floor(-1e-300)", "(xs:double(-1))"),
        ("round(-0.5e0)", "(xs:double(-0))"),
        ("round(-0.4e0)", "(xs:double(-0))"),
        ("round(-2.5e0)", "(xs:double(-2))"),
        ("round(-2.6e0)", "(xs:double(-3))"),
        ("round(xs:float('2.5'))", "(xs:float(3))"),
        // Adding one half to this number would give 1 after rounding.
        ("round(0.49999999999999994e0)", "(xs:double(0))"),
        // The number is 2^51 + 1.5, and its last bit is worth one half.
        ("round(2251799813685249.5e0)", "(xs:double(2.25179981368525E15))"),
        ("round(1e300) eq 1e300", "(true)"),
        ("round-half-to-even(-0.5e0)", "(xs:double(-0))"),
        ("round-half-to-even(-0.001e0, 2)", "(xs:double(-0))"),
        ("round-half-to-even(xs:double('INF'), 2)", "(xs:double(INF))"),
        ("round-half-to-even(xs:float('NaN'), -2)", "(xs:float(NaN))"),
        ("round(xs:double('-INF'))", "(xs:double(-INF))"),
    ]);
}

#[test]
fn xp_33_an_exact_number_is_rounded_at_any_place() {
    assert_results(&[
        ("round-half-to-even(1.25, 99999999999999999999)", "(xs:decimal(1.25))"),
        ("round-half-to-even(125, -99999999999999999999)", "(0)"),
        ("round-half-to-even(1.25, 1)", "(xs:decimal(1.2))"),
        ("round-half-to-even(1.35, 1)", "(xs:decimal(1.4))"),
        ("round-half-to-even(1.2500001, 1)", "(xs:decimal(1.3))"),
        ("round-half-to-even(99.99, 1)", "(xs:decimal(100))"),
        ("round-half-to-even(49, -2)", "(0)"),
        ("round-half-to-even(50, -2)", "(0)"),
        ("round-half-to-even(51, -2)", "(100)"),
        ("round-half-to-even(-150, -2)", "(-200)"),
        ("round-half-to-even(50, -3)", "(0)"),
        ("round-half-to-even(7)", "(7)"),
        ("round(-0.5)", "(xs:decimal(0))"),
        ("ceiling(0.0001)", "(xs:decimal(1))"),
        ("floor(-0.0001)", "(xs:decimal(-1))"),
        ("floor(-0.0)", "(xs:decimal(0))"),
    ]);
    // This number has more digits than an operand of a calculation may have, and a carry runs through all of them.
    let nines = "9".repeat(5_000);
    assert_eq!(result(&format!("ceiling({nines}.1)")), format!("(xs:decimal(1{}))", "0".repeat(5_000)));
    assert_eq!(result(&format!("floor(-{nines}.1)")), format!("(xs:decimal(-1{}))", "0".repeat(5_000)));
    let tiny = format!("0.{}15", "0".repeat(20_000));
    assert_eq!(
        result(&format!("round-half-to-even({tiny}, 20001)")),
        format!("(xs:decimal(0.{}2))", "0".repeat(20_000))
    );
}

#[test]
fn xp_33_the_result_has_the_numeric_type_of_the_argument() {
    for function in ["abs", "ceiling", "floor", "round", "round-half-to-even"] {
        assert_eq!(result(&format!("{function}(())")), "()", "{function}");
        assert_eq!(result(&format!("{function}('1')")), "XPTY0004", "{function}");
        assert_eq!(result(&format!("{function}((1, 2))")), "XPTY0004", "{function}");
        assert_eq!(result(&format!("{function}(xs:untypedAtomic('7'))")), "(xs:double(7))", "{function}");
        assert_eq!(result(&format!("{function}(xs:byte('7'))")), "(7)", "{function}");
        assert_eq!(result(&format!("{function}(7.0)")), "(xs:decimal(7))", "{function}");
        assert_eq!(result(&format!("{function}(xs:float('7'))")), "(xs:float(7))", "{function}");
    }
}
