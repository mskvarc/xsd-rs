use crate::scan::{
    fault::{Expected, Fault},
    numeral::{FloatNumeral, Sign, SpecialValue, decimal, float, integer, without_leading_zeros},
};
use alloc::{borrow::ToOwned, format};
use core::{cmp::Ordering, fmt::Debug};

/// Checks where a scanner refuses each literal, and what it expects there.
fn assert_faults<T: Debug + PartialEq>(scan: impl Fn(&'static str) -> Result<T, Fault>, cases: &[(&'static str, usize, Expected)]) {
    for &(literal, position, reason) in cases {
        assert_eq!(scan(literal), Err(Fault { position, reason }), "{literal:?}");
    }
}

#[test]
fn an_integer_is_read_as_written_with_its_number() {
    let read = |literal| integer(literal).map(|numeral| (numeral.sign, numeral.digits, numeral.magnitude()));
    assert_eq!(read("+007"), Ok((Sign::Plus, &b"007"[..], Some(7))));
    assert_eq!(read("-120"), Ok((Sign::Minus, &b"120"[..], Some(120))));
    assert_eq!(read("-000"), Ok((Sign::Minus, &b"000"[..], Some(0))));
}

#[test]
fn leading_zeros_end_at_the_first_other_digit() {
    for zeros in 0..40 {
        let zeros = "0".repeat(zeros);
        for rest in ["", "1", "10", "90000000000000000000000000000000"] {
            assert_eq!(without_leading_zeros(format!("{zeros}{rest}").as_bytes()), rest.as_bytes());
        }
    }
}

#[test]
fn a_magnitude_is_known_as_far_as_64_bits_go() {
    let magnitude = |literal: &str| integer(literal).map(|numeral| numeral.magnitude());
    // Each number of twenty digits that starts with a 1 and lies next to a bound, and others that wrap around to any side of
    // 10^19.
    let mut numbers = [0, 12, u128::from(u64::MAX) * 10, 10_u128.pow(38)].to_vec();
    for bound in [10_u128.pow(18), 10_u128.pow(19), 1 << 64, 2 * 10_u128.pow(19), 3 << 64, 10_u128.pow(20)] {
        numbers.extend(bound - 3..bound + 3);
    }
    numbers.extend((1..10).map(|first| first * 10_u128.pow(19) + 9_223_372_036_854_775_807));
    for number in numbers {
        for zeros in [0, 1, 19, 50] {
            let literal = format!("{}{number}", "0".repeat(zeros));
            assert_eq!(magnitude(&literal), Ok(u64::try_from(number).ok()), "{literal}");
        }
    }
}

#[test]
fn an_integer_is_on_one_side_of_zero_whatever_its_size() {
    let zeros = "0".repeat(30);
    // The last number is 2^64, of which nothing is left in 64 bits.
    let cases = [
        ("0", Ordering::Equal, Ordering::Equal),
        ("7", Ordering::Greater, Ordering::Less),
        ("18446744073709551616", Ordering::Greater, Ordering::Less),
    ];
    for (digits, plus, minus) in cases {
        for digits in [digits.to_owned(), format!("{zeros}{digits}")] {
            for (sign, side) in [("", plus), ("+", plus), ("-", minus)] {
                let literal = format!("{sign}{digits}");
                let numeral = integer(&literal).unwrap();
                let allowed = [
                    Ordering::is_lt,
                    Ordering::is_le,
                    Ordering::is_ge,
                    Ordering::is_gt,
                    Ordering::is_eq,
                    Ordering::is_ne,
                ];
                for is_allowed in allowed {
                    assert_eq!(numeral.has_side(is_allowed), is_allowed(side), "{literal}");
                }
            }
        }
    }
}

#[test]
fn an_integer_is_refused_where_it_ends() {
    assert_faults(
        integer,
        &[
            ("", 0, Expected::Digit),
            ("+", 1, Expected::Digit),
            ("+-1", 1, Expected::Digit),
            (" 1", 0, Expected::WhiteSpace),
            ("1.0", 1, Expected::Integer),
            ("12 ", 2, Expected::WhiteSpace),
            ("12 \t\n\r", 2, Expected::WhiteSpace),
            ("1 2", 1, Expected::Integer),
            ("1 2 ", 1, Expected::Integer),
            ("1\u{a0}", 1, Expected::Integer),
            ("-1e2", 2, Expected::Integer),
            ("\u{661}", 0, Expected::Digit),
        ],
    );
}

#[test]
fn a_decimal_is_read_as_written() {
    let read = |literal| decimal(literal).map(|numeral| (numeral.sign, numeral.integer, numeral.fraction));
    assert_eq!(read("+0012.3400"), Ok((Sign::Plus, &b"0012"[..], &b"3400"[..])));
    assert_eq!(read("-.50"), Ok((Sign::Minus, &b""[..], &b"50"[..])));
    assert_eq!(read("100."), Ok((Sign::Plus, &b"100"[..], &b""[..])));
    assert_eq!(read("0.0"), Ok((Sign::Plus, &b"0"[..], &b"0"[..])));
}

#[test]
fn a_decimal_is_refused_where_it_ends() {
    assert_faults(
        decimal,
        &[
            ("", 0, Expected::Digit),
            (".", 1, Expected::Digit),
            ("-.", 2, Expected::Digit),
            ("+-1", 1, Expected::Digit),
            ("1.2.3", 3, Expected::Decimal),
            ("1e3", 1, Expected::Decimal),
            ("1,5", 1, Expected::Decimal),
            ("INF", 0, Expected::Digit),
        ],
    );
}

#[test]
fn a_float_has_a_mantissa_and_an_exponent() {
    let mantissa = decimal("-.25").unwrap();
    let exponent = Some(integer("-03").unwrap());
    assert_eq!(float("-.25e-03"), Ok(FloatNumeral::Number { mantissa, exponent }));
    let mantissa = decimal("-0.250").unwrap();
    assert_eq!(float("-0.250"), Ok(FloatNumeral::Number { mantissa, exponent: None }));
}

#[test]
fn a_float_has_four_literals_that_are_no_numbers() {
    let cases = [
        ("NaN", SpecialValue::NotANumber),
        ("INF", SpecialValue::Infinity(Sign::Plus)),
        ("+INF", SpecialValue::Infinity(Sign::Plus)),
        ("-INF", SpecialValue::Infinity(Sign::Minus)),
    ];
    for (literal, value) in cases {
        assert_eq!(float(literal), Ok(FloatNumeral::Special(value)), "{literal}");
    }
}

#[test]
fn a_float_is_refused_where_it_ends() {
    assert_faults(
        float,
        &[
            ("", 0, Expected::Float),
            ("e5", 0, Expected::Float),
            ("1e", 2, Expected::Digit),
            ("1E+", 3, Expected::Digit),
            ("1e5.0", 3, Expected::Float),
            ("inf", 0, Expected::Float),
            ("Infinity", 1, Expected::Float),
            ("INFINITY", 3, Expected::End),
            ("IN", 2, Expected::Float),
            ("NAN", 1, Expected::Float),
            ("NaN0", 3, Expected::End),
            ("nan", 0, Expected::Float),
            ("-NaN", 1, Expected::Float),
            ("0x1p3", 1, Expected::Float),
        ],
    );
}
