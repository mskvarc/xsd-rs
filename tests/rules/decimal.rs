//! `xs:decimal`.

use std::{
    cmp::Ordering,
    collections::HashSet,
    hash::{BuildHasher, BuildHasherDefault, DefaultHasher},
};
use xsd_rs::{
    Datatype,
    XsdType,
    error::{ErrorKind, Limit},
    facet::{Cardinality, Ordered},
    literal::Lexical,
    numeric::{Decimal, Integer},
};

/// The value of a literal.
fn decimal(literal: &str) -> Decimal {
    xsd_rs::parse(literal).unwrap_or_else(|error| panic!("{literal:?} is {error}"))
}

/// The value `unscaled` / 10^`scale`.
fn scaled(unscaled: i128, scale: u32) -> Decimal {
    Decimal::new(unscaled, scale).unwrap()
}

/// Asserts that a text is no literal, and at which byte.
fn assert_refused(text: &str, position: usize) {
    let error = xsd_rs::parse::<Decimal>(text).unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(position)), "{text:?}");
    assert_eq!(*error.simple_type(), Datatype::Decimal);
    assert_eq!(Lexical::<Decimal>::new(text).unwrap_err(), error);
}

#[test]
fn dec_1_every_integer_over_a_power_of_ten_is_a_value() {
    for unscaled in [i128::MIN, -1234, -10, -1, 0, 1, 7, 100, 98_765, i128::MAX] {
        for scale in [0, 1, 2, 5, 38, 39, 60] {
            let digits = format!("{:0>width$}", unscaled.unsigned_abs(), width = scale + 1);
            let (integer, fraction) = digits.split_at(digits.len() - scale);
            let sign = if unscaled < 0 { "-" } else { "" };
            let literal = format!("{sign}{integer}.{fraction}");
            assert_eq!(scaled(unscaled, scale.try_into().unwrap()), decimal(&literal), "{literal}");
        }
    }
}

#[test]
fn dec_2_precision_and_the_sign_of_zero_are_no_part_of_the_value() {
    let long = format!("1{}", "0".repeat(60));
    let spellings = [
        ["2", "2.0", "2.00", "+002."],
        ["0", "-0", "+0.0", "-.000"],
        ["-12.5", "-12.50", "-012.5", "-0012.500"],
        [&long, &format!("{long}."), &format!("{long}.00"), &format!("+0{long}")],
    ];
    for literals in spellings {
        let values = literals.map(decimal);
        assert_eq!(values.iter().collect::<HashSet<_>>().len(), 1, "{literals:?}");
        assert!(values.iter().all(|value| value.to_string() == literals[0]), "{values:?}");
    }
    assert!(!decimal("-0").is_negative());
}

#[test]
fn dec_3_a_literal_is_digits_with_an_optional_sign_and_point() {
    let examples = ["-1.23", "12678967.543233", "+100000.00", "210"];
    let others = ["0", "-0", "+0", "1.", ".5", "-.5", "+.5", "000", "0.0", "00012.3400"];
    for literal in examples.iter().chain(&others) {
        assert!(
            Lexical::<Decimal>::new(literal).is_ok() && xsd_rs::parse::<Decimal>(literal).is_ok(),
            "{literal:?}"
        );
    }
    for (text, position) in [
        ("", 0),
        (".", 1),
        ("+", 1),
        ("-", 1),
        ("-.", 2),
        ("+-1", 1),
        ("1.2.3", 3),
        ("..5", 1),
        ("0x10", 1),
    ] {
        assert_refused(text, position);
    }
}

#[test]
fn dec_4_only_the_ten_digits_of_ascii_are_digits() {
    for character in ('\0'..=char::MAX).filter(|character| character.is_numeric() && !character.is_ascii()) {
        assert_refused(&character.to_string(), 0);
    }
    assert_refused("1\u{661}", 1);
    assert_refused("1.\u{FF11}", 2);
    assert_eq!(('0'..='9').map(|digit| decimal(&digit.to_string())).max(), Some(Decimal::from(9)));
}

#[test]
fn dec_5_there_is_no_exponent_no_special_value_and_no_separator() {
    let texts = [
        ("1e3", 1),
        ("1E3", 1),
        ("1.5e0", 3),
        ("INF", 0),
        ("-INF", 1),
        ("NaN", 0),
        ("1,5", 1),
        ("1_000", 1),
    ];
    let white_space = [(" 1", 0), ("1 ", 1), ("1 000", 1), ("\t1", 0), ("1\n", 1), ("- 1", 1)];
    for (text, position) in texts.into_iter().chain(white_space) {
        assert_refused(text, position);
    }
}

#[test]
fn dec_6_the_digits_and_the_sign_give_the_value() {
    let cases = [
        ("-1.23", -123, 2),
        ("12678967.543233", 12_678_967_543_233, 6),
        ("+100000.00", 100_000, 0),
        ("210", 210, 0),
        (".5", 5, 1),
        ("-.50", -5, 1),
        ("1.", 1, 0),
        ("00012.3400", 1234, 2),
        ("00.00070", 7, 4),
        ("-00000000000000000000000000000012.5000000000000000000000000000000", -125, 1),
        ("99999999999999999999.9", 999_999_999_999_999_999_999, 1),
    ];
    for (literal, unscaled, scale) in cases {
        assert_eq!(decimal(literal), scaled(unscaled, scale), "{literal}");
    }
}

#[test]
fn dec_7_canonical_integer_has_no_point() {
    for (literal, canonical) in [("+100000.00", "100000"), ("1.", "1"), ("-007.0", "-7"), ("-0", "0"), ("+.0", "0"), ("000", "0")] {
        assert_eq!(decimal(literal).to_string(), canonical, "{literal}");
    }
    let digits = "1234567890".repeat(10);
    assert_eq!(decimal(&format!("-00{digits}.000")).to_string(), format!("-{digits}"));
}

#[test]
fn dec_8_canonical_fraction_has_a_digit_on_both_sides_of_the_point() {
    let cases = [
        (".5", "0.5"),
        ("-.50", "-0.5"),
        ("0012.3400", "12.34"),
        ("-1.23", "-1.23"),
        ("+12678967.543233", "12678967.543233"),
        ("100.001", "100.001"),
        ("0.0010", "0.001"),
    ];
    for (literal, canonical) in cases {
        assert_eq!(decimal(literal).to_string(), canonical, "{literal}");
    }
    let digits = "1234567890".repeat(10);
    assert_eq!(decimal(&format!("-.{digits}")).to_string(), format!("-0.{}", digits.trim_end_matches('0')));
}

/// The literals of values in their order, from the smallest to the largest.
fn sorted() -> Vec<String> {
    let zeros = "0".repeat(45);
    let mut literals = vec![format!("-2{zeros}"), format!("-1{zeros}.5"), format!("-1{zeros}")];
    literals.extend(["-100", "-99.9", "-10", "-9", "-1.5", "-1.05", "-1", "-0.5", "-0.05"].map(String::from));
    literals.extend([
        format!("-0.{zeros}1"),
        "0".to_owned(),
        format!("0.{zeros}09"),
        format!("0.{zeros}1"),
        format!("0.{zeros}11"),
    ]);
    literals.extend(["0.05", "0.5", "1", "1.05", "1.5", "9", "10", "99.9", "100"].map(String::from));
    literals.extend([
        format!("9{}", "0".repeat(44)),
        format!("1{zeros}"),
        format!("1{zeros}.5"),
        format!("1{zeros}.51"),
    ]);
    literals
}

#[test]
fn dec_8_a_format_pads_the_text_and_a_precision_has_no_effect() {
    let price = decimal("12.50");
    assert_eq!(
        format!("[{price:>6}] [{price:<6}] [{price:*^6}] [{price:06}] [{price:+}]"),
        "[  12.5] [12.5  ] [*12.5*] [0012.5] [+12.5]"
    );
    assert_eq!(format!("[{:06}] [{:+}]", decimal("-.5"), decimal("-.5")), "[-000.5] [-0.5]");
    // Nothing is rounded, and no zero is added.
    let long = format!("1.{}5", "0".repeat(60));
    for literal in ["12.5", "0.999", "7", "-1.005", &long] {
        let value = decimal(literal);
        assert_eq!([format!("{value:.0}"), format!("{value:.2}"), format!("{value:.80}")], [literal; 3]);
    }
    assert_eq!(format!("{price:7.0}"), "   12.5");
}

#[test]
fn dec_9_equality_is_identity() {
    let literals = sorted();
    let hash = |value: &Decimal| BuildHasherDefault::<DefaultHasher>::default().hash_one(value);
    for (index, literal) in literals.iter().enumerate() {
        let (value, spelling) = (decimal(literal), decimal(literal.replacen('-', "-00", 1).as_str()));
        assert_eq!((&spelling, hash(&spelling)), (&value, hash(&value)));
        for (other_index, other) in literals.iter().map(|other| decimal(other)).enumerate() {
            let is_same = index == other_index;
            assert_eq!((value == other, value.identical(&other)), (is_same, is_same), "{value} and {other}");
        }
    }
}

#[test]
fn dec_10_the_order_is_that_of_the_numbers() {
    let values = sorted().iter().map(|literal| decimal(literal)).collect::<Vec<_>>();
    for (index, value) in values.iter().enumerate() {
        for (other_index, other) in values.iter().enumerate() {
            let order = index.cmp(&other_index);
            assert_eq!((value.cmp(other), value.partial_cmp(other)), (order, Some(order)), "{value} and {other}");
        }
    }
    assert_eq!(decimal("2.50").cmp(&decimal("+02.5")), Ordering::Equal);
}

#[test]
fn dec_12_the_fundamental_facets() {
    let datatype = Datatype::Decimal;
    assert_eq!((datatype.ordered(), datatype.bounded()), (Some(Ordered::Total), Some(false)));
    assert_eq!((datatype.cardinality(), datatype.numeric()), (Some(Cardinality::CountablyInfinite), Some(true)));
}

#[test]
fn dec_13_no_literal_has_too_many_digits() {
    let most = 9_999_999_999_999_999;
    for scale in 0..=16 {
        for unscaled in [most, -most, most - 1, 1, 1_000_000_000_000_001] {
            let value = scaled(unscaled, scale);
            assert_eq!(decimal(&value.to_string()), value);
        }
    }
    assert_eq!(scaled(most, 16).to_string(), "0.9999999999999999");
    for length in [38, 39, 40, 1000, 100_000] {
        let digits = "7".repeat(length);
        for literal in [digits.clone(), format!("0.{digits}"), format!("-{digits}.{digits}")] {
            assert_eq!(decimal(&literal).to_string(), literal);
        }
    }
}

/// The smallest `t` for which the value is `i` / 10^`n` with `|i|` below 10^`t` and `n` at most `t`, and the smallest `n`
/// for which it is `i` / 10^`n`, found by trying each.
fn counted(unscaled: i128, scale: u32) -> (u64, u64) {
    let coefficient = |n: u32| {
        let (number, divisor) = (unscaled * 10_i128.pow(n), 10_i128.pow(scale));
        (number % divisor == 0).then_some((number / divisor).abs())
    };
    let is_total = |t: &u32| (0..=*t).filter_map(coefficient).any(|i| i < 10_i128.pow(*t));
    let total = (1..12).find(is_total).unwrap();
    let fraction = (0..12).find(|n| coefficient(*n).is_some()).unwrap();
    (total.into(), fraction.into())
}

/// Numbers with zeros at either end and without.
const UNSCALED: [i128; 14] = [0, 1, -1, 5, 9, 10, 12, 99, 100, 101, -120, 999, 1000, 1010];

#[test]
fn dec_14_the_digits_after_the_point_are_counted_without_trailing_zeros() {
    for unscaled in UNSCALED {
        for scale in 0..6 {
            assert_eq!(scaled(unscaled, scale).fraction_digits(), counted(unscaled, scale).1, "{unscaled} / 10^{scale}");
        }
    }
    assert_eq!(decimal(&format!("0.{}10", "0".repeat(98))).fraction_digits(), 99);
    assert_eq!(decimal(&"9".repeat(99)).fraction_digits(), 0);
}

#[test]
fn dec_15_the_digits_are_the_fewest_that_write_the_value() {
    for (literal, digits) in [("100", 3), ("0.001", 3), ("12.5", 3), ("0", 1), ("-0.50", 1), ("0012.340", 4)] {
        assert_eq!(decimal(literal).total_digits(), digits, "{literal}");
    }
    for unscaled in UNSCALED {
        for scale in 0..6 {
            assert_eq!(scaled(unscaled, scale).total_digits(), counted(unscaled, scale).0, "{unscaled} / 10^{scale}");
        }
    }
    assert_eq!(decimal(&format!("0.{}10", "0".repeat(98))).total_digits(), 99);
    assert_eq!(decimal(&format!("-{}.5", "9".repeat(99))).total_digits(), 100);
    assert_eq!(decimal(&format!("1{}", "0".repeat(99))).total_digits(), 100);
}

#[test]
fn dec_16_a_decimal_without_a_fraction_is_an_integer() {
    let long = format!("-{}", "9".repeat(60));
    for literal in ["0", "-12.0", "1.", &long] {
        let value = decimal(literal);
        assert!(value.is_integer(), "{literal}");
        let integer = Integer::try_from(value.clone()).unwrap();
        assert_eq!((integer.to_string(), Decimal::from(integer)), (value.to_string(), value));
    }
    for literal in ["0.5", "-12.01", &format!("{long}.1"), &format!("0.{}1", "0".repeat(60))] {
        let value = decimal(literal);
        assert!(!value.is_integer(), "{literal}");
        let error = Integer::try_from(value).unwrap_err();
        assert_eq!((error.kind(), error.position()), (ErrorKind::ValueSpace, None), "{literal}");
        assert_eq!(*error.simple_type(), Datatype::Integer);
    }
}

#[test]
fn dec_18_a_scale_adds_at_most_131072_zeros() {
    // The number 10^-131072 has 131,071 zeros behind the point and one before it.
    let smallest = scaled(1, 131_072);
    assert_eq!(smallest.to_string(), format!("0.{}1", "0".repeat(131_071)));
    assert_eq!(scaled(-1000, 131_075), scaled(-1, 131_072));
    assert_eq!(scaled(99, 131_073).total_digits(), 131_073);
    assert_eq!(scaled(0, u32::MAX), Decimal::from(0));
    for (unscaled, scale) in [(1, 131_073), (-10, 131_074), (99, 131_074), (1, 4_000_000_000), (i128::MIN, u32::MAX)] {
        let error = Decimal::new(unscaled, scale).unwrap_err();
        assert_eq!(
            (error.kind(), error.limit()),
            (ErrorKind::Unsupported, Some(Limit::Exponent)),
            "{unscaled} / 10^{scale}"
        );
        assert!(!error.is_violation());
        assert_eq!(*error.simple_type(), Datatype::Decimal);
    }
}

/// 2^1024 − 2^970, which lies halfway between the largest `f64` and 2^1024.
const HALFWAY_TO_INFINITY: &str = "17976931348623158079372897140530341507993413271003782693617377898044496829276475094664901797758720709633028641\
    66928879109465555478519404026306574886715058206819089020007083836762738548458177115317644757302700698555713669\
    59622842914819860834936475292719074168444365510704342711559699508093042880177904174497792";

/// Asserts the bits of the nearest `f64` of a literal and of its negative.
fn assert_nearest(literal: &str, expected: f64) {
    assert_eq!(decimal(literal).to_f64_nearest().to_bits(), expected.to_bits(), "{literal}");
    let negative = decimal(&format!("-{literal}")).to_f64_nearest();
    assert_eq!(negative.to_bits(), (-expected).to_bits(), "-{literal}");
}

#[test]
fn dec_19_a_decimal_is_rounded_to_the_nearest_f64_and_ties_to_the_even_one() {
    for (literal, expected) in [
        ("1", 1.0),
        ("12.50", 12.5),
        ("0.1", 0.1),
        ("0.3", 0.3),
        // 2^53 and the numbers behind it, where only every second integer is a value.
        ("9007199254740992", 9_007_199_254_740_992.0),
        ("9007199254740993", 9_007_199_254_740_992.0),
        ("9007199254740993.00000000000000000000000000000000000000000000000001", 9_007_199_254_740_994.0),
        ("9007199254740995", 9_007_199_254_740_996.0),
        ("9007199254740994.99999999999999999999999999999999999999999999999999", 9_007_199_254_740_994.0),
        // The values lie 1/8, 1/64 and 1/512 apart here. The digits without the point are no `f64`, so a program that rounds
        // them first and divides then rounds twice, and gets the value beside this one.
        ("900719925474099.7", 3_602_879_701_896_399.0 / 4.0),
        ("900719925474100.1", 7_205_759_403_792_801.0 / 8.0),
        ("90071992547409.97", 2_882_303_761_517_119.0 / 32.0),
        ("9007199254740.999", 4_611_686_018_427_391.0 / 512.0),
        // 2^128 − 1 and 2^128 lie on both sides of the numbers whose digits fit 128 bits.
        ("340282366920938463463374607431768211455", f64::from_bits(0x47F0_0000_0000_0000)),
        ("340282366920938463463374607431768211456", f64::from_bits(0x47F0_0000_0000_0000)),
    ] {
        assert_nearest(literal, expected);
    }
    // Zero has no sign.
    assert_eq!(decimal("-0").to_f64_nearest().to_bits(), 0);
}

#[test]
fn dec_19_a_number_at_an_end_of_the_range_is_rounded_as_a_literal_is() {
    assert_nearest(&format!("{:.0}", f64::MAX), f64::MAX);
    assert_nearest(HALFWAY_TO_INFINITY, f64::INFINITY);
    let (start, last) = HALFWAY_TO_INFINITY.split_at(HALFWAY_TO_INFINITY.len() - 1);
    assert_eq!(last, "2");
    assert_nearest(&format!("{start}1.{}", "9".repeat(50)), f64::MAX);
    assert_nearest(&format!("1{}", "0".repeat(309)), f64::INFINITY);
    assert_nearest(&format!("1{}", "0".repeat(1_000_000)), f64::INFINITY);

    // Every digit of 2^−1074, the smallest value above zero. Half of it is 2^−1075, which is as near to zero.
    let smallest = format!("{:.1074}", f64::from_bits(1));
    assert_nearest(&smallest, f64::from_bits(1));
    let half = format!("0.{}", half_of(smallest.strip_prefix("0.").unwrap()));
    assert_nearest(&half, 0.0);
    assert_nearest(&format!("{half}1"), f64::from_bits(1));
    assert_nearest(&format!("0.{}1", "0".repeat(1_000_000)), 0.0);
    assert_nearest(&format!("{:.1074}", f64::MIN_POSITIVE), f64::MIN_POSITIVE);
}

/// The digits behind the point of half the number that these digits write there.
fn half_of(digits: &str) -> String {
    let mut rest = 0;
    let halves = digits.bytes().chain(*b"0").map(|digit| {
        let number = 10 * rest + (digit - b'0');
        rest = number % 2;
        char::from(b'0' + number / 2)
    });
    halves.collect()
}
