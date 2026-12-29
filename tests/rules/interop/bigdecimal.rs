//! `BigDecimal`.

use crate::{expectations::read, interop::assert_refused};
use bigdecimal::BigDecimal;
use std::hash::{BuildHasher, RandomState};
use xsd_rs::{
    Error,
    error::{ErrorKind, Limit},
    numeric::{Decimal, Integer, NonNegativeInteger},
};

/// A number that the other crate reads.
fn big(text: &str) -> BigDecimal {
    text.parse().unwrap()
}

/// The unscaled number and the scale.
fn parts(number: &BigDecimal) -> (String, i64) {
    let (unscaled, scale) = number.as_bigint_and_scale();
    (unscaled.to_string(), scale)
}

#[test]
fn iop_1_a_decimal_is_the_same_number_in_both_crates() {
    let cases = [
        ("12.50", "125", 1),
        ("-12.50", "-125", 1),
        ("0", "0", 0),
        ("-0.00", "0", 0),
        ("1000", "1000", 0),
        ("0.001", "1", 3),
        ("-0.001000", "-1", 3),
        ("340282366920938463463374607431768211455", "340282366920938463463374607431768211455", 0),
        ("-34028236692093846346337460743176821145.6", "-340282366920938463463374607431768211456", 1),
        ("0.0000000000000000000000000000000000000012", "12", 40),
    ];
    for (literal, unscaled, scale) in cases {
        let value = read::<Decimal>(literal);
        let number = BigDecimal::from(&value);
        assert_eq!(parts(&number), (unscaled.to_owned(), scale), "{literal}");
        assert_eq!(number, big(literal), "{literal}");
        assert_eq!(Decimal::try_from(&number), Ok(value.clone()), "{literal}");
        assert_eq!(Decimal::try_from(BigDecimal::from(value.clone())), Ok(value), "{literal}");
        assert_eq!(Decimal::try_from(big(literal)), Ok(read(literal)), "{literal}");
    }
}

#[test]
fn iop_1_an_integer_is_the_same_number_in_both_crates() {
    for literal in ["0", "-1", "100", "340282366920938463463374607431768211456"] {
        let value = read::<Integer>(literal);
        assert_eq!(parts(&BigDecimal::from(&value)), (literal.to_owned(), 0));
        assert_eq!(BigDecimal::from(value.clone()), big(literal));
        assert_eq!(Integer::try_from(&big(literal)), Ok(value.clone()));
        assert_eq!(Integer::try_from(big(&format!("{literal}.000"))), Ok(value));
    }
    assert_eq!(Integer::try_from(big("12e2")), Ok(Integer::from(1200)));
    assert_eq!(Integer::try_from(big("1e20000")), Ok(read(&format!("1{}", "0".repeat(20_000)))));
    for text in ["0.5", "-12.01", "1e-1"] {
        assert_refused!(
            Integer::try_from(big(text)),
            ValueSpace,
            Integer,
            "the number has a fraction, and an integer has none"
        );
    }
}

#[test]
fn iop_7_an_integer_with_a_bound_at_zero_converts_through_an_integer() {
    let count = Integer::try_from(big("12e2")).and_then(NonNegativeInteger::try_from).unwrap();
    assert_eq!(count, read("1200"));
    assert_eq!(BigDecimal::from(Integer::from(count)), big("1200"));
    let refused = Integer::try_from(big("-1")).and_then(NonNegativeInteger::try_from);
    assert_eq!(refused.map_err(|error| error.kind()), Err(ErrorKind::ValueSpace));
}

#[test]
fn dec_18_an_exponent_adds_at_most_131072_zeros() {
    assert_eq!(Decimal::try_from(big("1e-131072")), Decimal::new(1, 131_072));
    let large = Decimal::try_from(big("-1e131072")).unwrap();
    assert_eq!(large.to_string(), format!("-1{}", "0".repeat(131_072)));
    assert_eq!(Decimal::try_from(BigDecimal::new(1250.into(), 3)), Decimal::new(125, 2));
    assert_eq!(Decimal::try_from(BigDecimal::new(1250.into(), -1)), Ok(Decimal::from(12_500)));
    // The zeros that the number holds do not count.
    let held = format!("1{}", "0".repeat(20_000));
    assert_eq!(Decimal::try_from(big(&held)), Ok(read(&held)));
    assert_eq!(Decimal::try_from(big(&format!("{held}e-20000"))), Ok(Decimal::from(1)));
    assert_eq!(Decimal::try_from(big(&format!("{held}e-151072"))), Decimal::new(1, 131_072));
}

/// Asserts that a number is beyond the limit, for a decimal and for an integer.
fn assert_beyond_the_limit(number: &BigDecimal) {
    let refusal = |error: Error| (error.kind(), error.limit(), error.simple_type().to_string());
    let limit = Some(Limit::Exponent);
    let error = Decimal::try_from(number).map_err(refusal);
    assert_eq!(error, Err((ErrorKind::Unsupported, limit, String::from("xs:decimal"))), "{number:?}");
    let error = Integer::try_from(number).map_err(refusal);
    assert_eq!(error, Err((ErrorKind::Unsupported, limit, String::from("xs:integer"))), "{number:?}");
}

#[test]
fn iop_5_a_number_with_billions_of_zeros_is_refused_before_they_are_written() {
    for text in ["1e4000000000", "1e-4000000000", "-12e4000000000", "1e131073", "1e-131073", "10e-131074"] {
        assert_beyond_the_limit(&big(text));
    }
    // No memory holds as many zeros, so writing them would end the process.
    for scale in [i64::MIN, i64::MAX] {
        assert_beyond_the_limit(&BigDecimal::new(1.into(), scale));
        assert_eq!(Decimal::try_from(BigDecimal::new(0.into(), scale)), Ok(Decimal::from(0)));
    }
}

#[test]
fn iop_6_a_long_number_is_the_same_in_both_crates() {
    // Around the lengths at which the digits are taken together in another way.
    for length in [1, 18, 19, 20, 38, 39, 999, 1000, 1001, 1002, 2001, 4003, 30_011] {
        let digits = "9080706050403020101".chars().cycle().take(length).collect::<String>();
        for literal in [digits.clone(), format!("-{digits}.{digits}"), format!("0.000{digits}")] {
            let value = read::<Decimal>(&literal);
            let number = BigDecimal::from(&value);
            assert_eq!(number, big(&literal), "{length} digits");
            assert_eq!(number.fractional_digit_count(), value.fraction_digits().cast_signed(), "{length} digits");
            assert_eq!(Decimal::try_from(number), Ok(value), "{length} digits");
        }
    }
}

#[test]
fn equal_numbers_have_equal_hashes_after_the_way_through_this_crate() {
    let hashes = RandomState::new();
    for texts in [["12.50", "12.5"], ["100", "1e2"], ["0.0", "0"], ["-3.000", "-3"], ["120.0", "12e1"]] {
        let hash = |number: &BigDecimal| hashes.hash_one(number);
        let [first, second] = texts.map(big);
        let back = BigDecimal::from(Decimal::try_from(&first).unwrap());
        assert!(first == second && back == first, "{texts:?}");
        assert_eq!((hash(&first), hash(&back)), (hash(&second), hash(&second)), "{texts:?}");
    }
}
