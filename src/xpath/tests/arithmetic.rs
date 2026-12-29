//! Arithmetic (XPath 2.0 section 3.4, and XQuery 1.0 and XPath 2.0 Functions and Operators section 6.2).

use crate::{
    definition::Limits,
    xpath::{
        item::Item,
        tests::{assert_results, result, result_with},
    },
};
use num_bigint::BigUint;
use std::{format, string::ToString};

#[test]
fn xp_17_an_operand_is_a_single_number_or_empty() {
    assert_results(&[
        ("$value mod 2", "(1)"),
        ("() + 1", "()"),
        ("1 + ()", "()"),
        ("1 + () + 'a'", "()"),
        ("-()", "()"),
        ("(1, 2) + 1", "XPTY0004"),
        ("1 + (1, 2)", "XPTY0004"),
        ("-(1, 2)", "XPTY0004"),
        ("'1' + 1", "XPTY0004"),
        ("1 + true()", "XPTY0004"),
        ("-'1'", "XPTY0004"),
        ("+'1'", "XPTY0004"),
        ("xs:anyURI('1') + 1", "XPTY0004"),
        ("xs:untypedAtomic('1') + 1", "(xs:double(2))"),
        ("-xs:untypedAtomic(' 1.5 ')", "(xs:double(-1.5))"),
        ("xs:untypedAtomic('a') + 1", "FORG0001"),
    ]);
}

#[test]
fn xp_32_exact_numbers_are_calculated_without_loss() {
    assert_results(&[
        ("1 + 2", "(3)"),
        ("1 - 2", "(-1)"),
        ("-2 * -3", "(6)"),
        ("0.1 + 0.2", "(xs:decimal(0.3))"),
        ("1.10 - 0.1", "(xs:decimal(1))"),
        ("1.5 * 1.5", "(xs:decimal(2.25))"),
        ("-0.0", "(xs:decimal(0))"),
        // The examples of sections 6.2.5.1 and 6.2.6.1.
        ("10 idiv 3", "(3)"),
        ("3 idiv -2", "(-1)"),
        ("-3 idiv 2", "(-1)"),
        ("-3 idiv -2", "(1)"),
        ("9.0 idiv 3", "(3)"),
        ("-3.5 idiv 3", "(-1)"),
        ("3.0 idiv 4", "(0)"),
        ("3.1E1 idiv 6", "(5)"),
        ("3.1E1 idiv 7", "(4)"),
        ("10 mod 3", "(1)"),
        ("6 mod -2", "(0)"),
        ("4.5 mod 1.2", "(xs:decimal(0.9))"),
        ("1.23E2 mod 0.6E1", "(xs:double(3))"),
        // The remainder has the sign of the dividend.
        ("-10 mod 3", "(-1)"),
        ("10 mod -3", "(1)"),
        ("-4.5 mod 1.2", "(xs:decimal(-0.9))"),
        // Numbers on both sides of the limits of 128 bits, where the calculation changes to big integers.
        ("170141183460469231731687303715884105727 + 1", "(170141183460469231731687303715884105728)"),
        ("340282366920938463463374607431768211455 + 1", "(340282366920938463463374607431768211456)"),
        ("-340282366920938463463374607431768211455 - 1", "(-340282366920938463463374607431768211456)"),
        ("18446744073709551616 * 18446744073709551616", "(340282366920938463463374607431768211456)"),
        ("18446744073709551615 * 18446744073709551617", "(340282366920938463463374607431768211455)"),
        ("340282366920938463463374607431768211456 idiv 18446744073709551616", "(18446744073709551616)"),
        ("-340282366920938463463374607431768211457 mod 2", "(-1)"),
        ("340282366920938463463374607431768211456 mod 0.7", "(xs:decimal(0.5))"),
        (
            "99999999999999999999.5 - 0.00000000000000000000000000000000000005",
            "(xs:decimal(99999999999999999999.49999999999999999999999999999999999995))",
        ),
        ("-(-340282366920938463463374607431768211456)", "(340282366920938463463374607431768211456)"),
    ]);
}

#[test]
fn xp_32_a_quotient_with_a_finite_expansion_is_exact_and_any_other_has_38_digits() {
    assert_results(&[
        ("10 div 2", "(xs:decimal(5))"),
        ("-3 div 2", "(xs:decimal(-1.5))"),
        ("1 div 8", "(xs:decimal(0.125))"),
        ("0 div 3", "(xs:decimal(0))"),
        ("3 div 0.3", "(xs:decimal(10))"),
        ("0.7 div 7", "(xs:decimal(0.1))"),
        ("1000 div 0.001", "(xs:decimal(1000000))"),
        // The reciprocal of 2^40 has 40 digits after the point, and all of them are kept.
        ("1 div 1099511627776", "(xs:decimal(0.0000000000009094947017729282379150390625))"),
        ("1 div 3", &format!("(xs:decimal(0.{}))", "3".repeat(38))),
        ("2 div 3", &format!("(xs:decimal(0.{}7))", "6".repeat(37))),
        ("-2 div 3", &format!("(xs:decimal(-0.{}7))", "6".repeat(37))),
        ("20 div 3", &format!("(xs:decimal(6.{}7))", "6".repeat(36))),
        ("1 div 30", &format!("(xs:decimal(0.0{}))", "3".repeat(38))),
        ("200 div 3", &format!("(xs:decimal(66.{}7))", "6".repeat(35))),
        // The first digit of this quotient is one place higher, and the quotient still has 38 digits.
        ("7 div 6", &format!("(xs:decimal(1.1{}7))", "6".repeat(35))),
        // The dividend has 38 digits after the point. The quotient keeps as many, although it then has 39 digits.
        (&format!("5.{}1 div 3", "0".repeat(37)), &format!("(xs:decimal(1.{}7))", "6".repeat(37))),
        // An operand has more digits after the point than 38 significant digits need.
        (&format!("1{}.01 div 3", "0".repeat(39)), &format!("(xs:decimal({}.34))", "3".repeat(39))),
        (&format!("1{} div 3", "0".repeat(40)), &format!("(xs:decimal({}))", "3".repeat(40))),
        (&format!("2{} div 3", "0".repeat(40)), &format!("(xs:decimal({}7))", "6".repeat(39))),
    ]);
    // One divided by 5^130 is 2^130 / 10^130, which has 40 significant digits.
    let power = |base: u32| BigUint::from(base).pow(130).to_string();
    let expected = format!("(xs:decimal(0.{:0>130}))", power(2));
    assert_eq!(result(&format!("1 div {}", power(5))), expected);
    let digits = |zeros: usize| format!("2 div (3 * 1.{}1)", "0".repeat(zeros));
    // An operand has 45 digits after the point, and the quotient keeps as many.
    let quotient = result(&digits(44));
    assert!(quotient.starts_with("(xs:decimal(0.6666666666"), "{quotient}");
    assert_eq!(quotient.len(), "(xs:decimal(0.))".len() + 45, "{quotient}");
}

#[test]
fn xp_32_a_division_by_zero_is_only_an_error_for_exact_numbers() {
    for operator in ["div", "idiv", "mod"] {
        for zero in ["0", "0.0"] {
            assert_eq!(result(&format!("1 {operator} {zero}")), "FOAR0001");
            assert_eq!(result(&format!("1.5 {operator} {zero}")), "FOAR0001");
            assert_eq!(result(&format!("340282366920938463463374607431768211456 {operator} {zero}")), "FOAR0001");
        }
    }
    assert_results(&[
        ("1e0 div 0", "(xs:double(INF))"),
        ("-1e0 div 0", "(xs:double(-INF))"),
        ("1 div -0e0", "(xs:double(-INF))"),
        ("0e0 div 0", "(xs:double(NaN))"),
        ("1e0 mod 0", "(xs:double(NaN))"),
        ("1e0 idiv 0", "FOAR0001"),
        ("xs:float('1') idiv -0e0", "FOAR0001"),
    ]);
}

#[test]
fn xp_32_floating_point_numbers_follow_ieee_754() {
    assert_results(&[
        ("0.1e0 + 0.2e0", "(xs:double(0.30000000000000004))"),
        ("xs:float('0.1') + xs:float('0.2')", "(xs:float(0.3))"),
        ("xs:float('3') - xs:float('1')", "(xs:float(2))"),
        ("xs:float('7') div xs:float('2')", "(xs:float(3.5))"),
        ("1e308 * 10", "(xs:double(INF))"),
        ("1e-323 div 1e10", "(xs:double(0))"),
        ("xs:float('1e38') * 10", "(xs:float(INF))"),
        ("xs:double('INF') - xs:double('INF')", "(xs:double(NaN))"),
        ("xs:double('INF') * 0", "(xs:double(NaN))"),
        ("-0e0", "(xs:double(-0))"),
        ("- -0e0", "(xs:double(0))"),
        ("-xs:double('NaN')", "(xs:double(NaN))"),
        ("-xs:float('INF')", "(xs:float(-INF))"),
        // Section 6.2.6.
        ("xs:double('INF') mod 2", "(xs:double(NaN))"),
        ("5e0 mod xs:double('INF')", "(xs:double(5))"),
        ("-0e0 mod 2", "(xs:double(-0))"),
        ("-5e0 mod 3", "(xs:double(-2))"),
        // Section 6.2.5.
        ("xs:double('INF') idiv 2", "FOAR0002"),
        ("xs:double('NaN') idiv 2", "FOAR0002"),
        ("2 idiv xs:double('NaN')", "FOAR0002"),
        ("2 idiv xs:double('-INF')", "(0)"),
        ("-7e0 idiv 2", "(-3)"),
        // The double for 0.1 is a little more than 0.1, so it fits into 1 only nine times. The rounded quotient would be 10.
        ("1e0 idiv 0.1e0", "(9)"),
        ("0.3e0 idiv 0.1e0", "(2)"),
        ("0e0 idiv 2", "(0)"),
        ("-0e0 idiv 2", "(0)"),
        ("0.5e0 idiv 1", "(0)"),
        ("2.5e0 idiv 1", "(2)"),
        ("-3.5e0 idiv 1", "(-3)"),
        ("7.5e0 idiv 2.5", "(3)"),
        // The numbers are 2^53 + 2 and one whose quotient lies between two doubles.
        ("9007199254740994e0 idiv 1", "(9007199254740994)"),
        ("9007199254740994e0 idiv -1", "(-9007199254740994)"),
        ("18014398509481988e0 idiv 2", "(9007199254740994)"),
        // The result is 2^70 with all of its digits.
        ("1.180591620717411303424e21 idiv 1", "(1180591620717411303424)"),
    ]);
}

#[test]
fn xp_32_an_integer_quotient_of_floating_point_numbers_is_exact_at_any_size() {
    let power = |exponent: u32| BigUint::from(2_u32).pow(exponent);
    // The largest number is (2^53 - 1) * 2^971, and the smallest one is 2^-1074.
    let largest = (power(53) - 1_u32) * power(971 + 1_074);
    assert_eq!(result("1.7976931348623157e308 idiv 5e-324"), format!("({largest})"));
    assert_eq!(result("1.7976931348623157e308 idiv -5e-324"), format!("(-{largest})"));
    assert_eq!(result("-1e0 idiv 5e-324"), format!("(-{})", power(1_074)));
    assert_results(&[
        ("1e308 idiv 1e-10 gt 5", "(true)"),
        ("5e-324 idiv 1.7976931348623157e308", "(0)"),
        ("-5e-324 idiv 1e0", "(0)"),
        // 2^60 is 3 * 384307168202282325 + 1, and the double next to 10^23 is 3 * 33333333333333330537130 + 2.
        ("1152921504606846976e0 idiv 3", "(384307168202282325)"),
        ("1e23 idiv 3", "(33333333333333330537130)"),
        ("1e23 idiv -3e0", "(-33333333333333330537130)"),
        ("xs:float('1e23') idiv xs:float('0.5')", "(199999995563926167224320)"),
        ("3e0 idiv xs:double('INF')", "(0)"),
    ]);
}

#[test]
fn xp_32_a_low_limit_of_digits_applies_to_short_numbers_too() {
    let with = |digits: u64, expression: &str| result_with(expression, Item::count(7).into(), &Limits::new().assertion_digits(digits));
    for operator in ["+", "-", "*", "div", "idiv", "mod"] {
        for expression in [
            format!("12345678901 {operator} 7"),
            format!("7 {operator} 12345678901"),
            format!("0.12345678901 {operator} 7"),
        ] {
            assert_eq!(with(10, &expression), "AssertionDigits", "{expression}");
            assert!(with(11, &expression).starts_with('('), "{expression}");
        }
    }
    // 2^127 has 39 digits.
    let expression = "170141183460469231731687303715884105728 idiv 1";
    assert_eq!(with(38, expression), "AssertionDigits");
    assert_eq!(with(39, expression), "(170141183460469231731687303715884105728)");
}

#[test]
fn xp_32_the_number_of_digits_of_an_operand_is_limited() {
    let of_digits = |digits: usize| "7".repeat(digits);
    let largest = result(&format!("{} + 1", of_digits(4096)));
    assert_eq!(largest, format!("({}8)", of_digits(4095)));
    for operator in ["+", "-", "*", "div", "idiv", "mod"] {
        assert_eq!(result(&format!("{} {operator} 3", of_digits(4097))), "AssertionDigits", "{operator}");
        assert_eq!(result(&format!("3 {operator} 0.{}", of_digits(4097))), "AssertionDigits", "{operator}");
    }
    let with = |digits: u64, expression: &str| result_with(expression, Item::count(7).into(), &Limits::new().assertion_digits(digits));
    let expression = format!("{} mod 2", of_digits(100));
    assert_eq!(with(100, &expression), "(1)");
    assert_eq!(with(99, &expression), "AssertionDigits");
    // A longer number can still be compared, because that takes no more time than reading it.
    assert_eq!(result(&format!("{} > 1", of_digits(10_000))), "(true)");
}
