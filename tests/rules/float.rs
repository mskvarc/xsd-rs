//! `xs:float` and `xs:double`.

use std::{cmp::Ordering, fmt::Debug};
use xsd_rs::{
    Datatype,
    Primitive,
    XsdType,
    error::ErrorKind,
    facet::{Cardinality, Ordered},
    literal::Lexical,
    numeric::{Double, Float},
};

/// The value of a literal of `xs:float`.
fn float(literal: &str) -> Float {
    xsd_rs::parse(literal).unwrap_or_else(|error| panic!("{literal:?} is {error}"))
}

/// The value of a literal of `xs:double`.
fn double(literal: &str) -> Double {
    xsd_rs::parse(literal).unwrap_or_else(|error| panic!("{literal:?} is {error}"))
}

/// Asserts that two literals have the same value under each datatype.
fn assert_same(literal: &str, other: &str) {
    assert!(float(literal).identical(&float(other)), "{literal} and {other} as floats");
    assert!(double(literal).identical(&double(other)), "{literal} and {other} as doubles");
}

/// Asserts that a text is a literal of both datatypes.
fn assert_literal(text: &str) {
    assert!(Lexical::<Float>::new(text).is_ok() && xsd_rs::parse::<Float>(text).is_ok(), "{text:?}");
    assert!(Lexical::<Double>::new(text).is_ok() && xsd_rs::parse::<Double>(text).is_ok(), "{text:?}");
}

/// Asserts that a text is no literal of either datatype, and at which byte.
fn assert_refused(text: &str, position: usize) {
    fn assert<T: Debug + PartialEq + XsdType>(text: &str, position: usize) {
        let error = xsd_rs::parse::<T>(text).unwrap_err();
        assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(position)), "{text:?}");
        assert_eq!(*error.simple_type(), T::DATATYPE);
        assert_eq!(Lexical::<T>::new(text).unwrap_err(), error);
    }
    assert::<Float>(text, position);
    assert::<Double>(text, position);
}

/// The numeral of 2^-`power`, with every digit of it.
fn negative_power_of_two(power: usize) -> String {
    // 2^-n is 5^n / 10^n.
    let mut digits = vec![1_u8];
    for _ in 0..power {
        let mut carry = 0;
        for digit in &mut digits {
            let product = *digit * 5 + carry;
            (*digit, carry) = (product % 10, product / 10);
        }
        digits.extend((carry > 0).then_some(carry));
    }
    let digits = digits.iter().rev().map(|digit| char::from(b'0' + digit)).collect::<String>();
    format!("0.{digits:0>power$}")
}

/// The values of 32 bits that a literal of `xs:float` has, and those of 64 bits that one of `xs:double` has.
fn bits(literal: &str) -> (u32, u64) {
    (float(literal).get().to_bits(), double(literal).get().to_bits())
}

#[test]
fn flt_1_the_floats_are_those_of_32_bits() {
    // The largest one is (2^24 − 1) × 2^104, and the smallest one above zero is 2^-149.
    assert_eq!(float("340282346638528859811704183484516925440").get(), f32::MAX);
    assert_eq!(float(&negative_power_of_two(149)).get(), f32::from_bits(1));
    assert_eq!(float("16777215").get(), 16_777_215.0);
    let special = ["0", "-0", "INF", "-INF", "NaN"].map(float);
    for (index, value) in special.iter().enumerate() {
        assert!(special.iter().enumerate().all(|(other, special)| value.identical(special) == (index == other)));
    }
    assert!(Float::new(f32::from_bits(0xFFC0_0001)).identical(&float("NaN")), "there is one notANumber");
}

#[test]
fn flt_2_the_doubles_are_those_of_64_bits() {
    // The largest one is (2^53 − 1) × 2^971, which is 2^1024 − 2^971, and the smallest one above zero is 2^-1074.
    assert_eq!(double("1.7976931348623157081452742373170435679807E308").get(), f64::MAX);
    assert_eq!(double(&negative_power_of_two(1074)).get(), f64::from_bits(1));
    assert_eq!(double("9007199254740991").get(), 9_007_199_254_740_991.0);
    let special = ["0", "-0", "INF", "-INF", "NaN"].map(double);
    for (index, value) in special.iter().enumerate() {
        assert!(special.iter().enumerate().all(|(other, special)| value.identical(special) == (index == other)));
    }
    assert!(
        Double::new(f64::from_bits(0xFFF8_0000_0000_0001)).identical(&double("NaN")),
        "there is one notANumber"
    );
}

#[test]
fn flt_3_a_literal_is_a_numeral_with_an_optional_exponent_or_a_special_value() {
    let numerals = [
        "1",
        "-1",
        "+1",
        "1.",
        ".5",
        "1.5",
        "1e5",
        "+1.0E+2",
        "-.25e-3",
        "0",
        "-0",
        "007.0",
        "1267.43233E12",
        "12.78e-2",
    ];
    for text in numerals.into_iter().chain(["INF", "+INF", "-INF", "NaN"]) {
        assert_literal(text);
    }
    let texts = [
        ("", 0),
        (".", 1),
        ("+", 1),
        ("-.", 2),
        ("1.2.3", 3),
        ("1,5", 1),
        ("1_000", 1),
        ("1f", 1),
        ("0x1p3", 1),
        ("1 000", 1),
    ];
    let white_space = [(" 1", 0), ("1 ", 1), ("INF ", 3), ("\tNaN", 0), ("1E5\n", 3)];
    for (text, position) in texts.into_iter().chain(white_space) {
        assert_refused(text, position);
    }
}

#[test]
fn flt_4_an_exponent_is_an_integer_behind_an_e_of_either_case() {
    for text in ["1e5", "1E5", "1e+5", "1E-5", ".5e0", "5.E00", "1E-0", "1e00000000000000000000000000001"] {
        assert_literal(text);
    }
    for (text, position) in [
        ("e5", 0),
        ("1e", 2),
        ("1e+", 3),
        ("1e5.0", 3),
        ("1e.5", 2),
        ("1ee5", 2),
        ("1E5E5", 3),
        ("1e 5", 2),
        (".e5", 1),
    ] {
        assert_refused(text, position);
    }
}

#[test]
fn flt_5_the_special_values_have_four_literals() {
    for text in ["INF", "+INF", "-INF", "NaN"] {
        assert_literal(text);
    }
    let texts = [
        ("inf", 0),
        ("Infinity", 1),
        ("-Infinity", 2),
        ("infinity", 0),
        ("INFINITY", 3),
        ("nan", 0),
        ("NAN", 1),
        ("+NaN", 1),
        ("-NaN", 1),
        ("--INF", 1),
        ("INFE5", 3),
        ("NaN0", 3),
        ("IN", 2),
        ("N", 1),
    ];
    for (text, position) in texts {
        assert_refused(text, position);
    }
}

#[test]
fn flt_6_the_special_literals_have_the_special_values() {
    assert_eq!((float("INF").get(), double("INF").get()), (f32::INFINITY, f64::INFINITY));
    assert_eq!((float("+INF").get(), double("+INF").get()), (f32::INFINITY, f64::INFINITY));
    assert_eq!((float("-INF").get(), double("-INF").get()), (f32::NEG_INFINITY, f64::NEG_INFINITY));
    assert!(float("NaN").get().is_nan() && double("NaN").get().is_nan());
}

#[test]
fn flt_7_a_numeral_is_an_exact_number_before_it_is_rounded() {
    for literal in ["100", "1.0E2", "+.01e4", "1000000E-4", "1000000.000E-0004", "0000100", "0.00001E7"] {
        assert_same(literal, "100");
    }
    // Neither the digits nor the exponent are values of the datatypes here.
    assert_same("123456789012345678901234567890E-30", "0.12345678901234567890123456789");
    assert_same("0.000000000000000000000000000001E30", "1");
}

#[test]
fn flt_7_an_exponent_undoes_any_number_of_zeros() {
    for length in [60_000, 65_536, 65_537, 70_000, 700_000] {
        let zeros = "0".repeat(length);
        assert_same(&format!("15{zeros}E-{length}"), "15");
        assert_same(&format!("-0.{zeros}15E{length}"), "-0.15");
        assert_same(&format!("+{zeros}2.5{zeros}E0{length}"), &format!("2.5E{length}"));
        assert_same(&format!("0.{zeros}1E+{zeros}{}", length + 3), "100");
        let digits = "9".repeat(length);
        assert_same(&format!("1{digits}.{digits}E-{length}"), "2");
        assert_same(&format!(".{zeros}E{length}"), "0");
        assert_same(&format!("-{zeros}1.{zeros}E-{length}"), "-0");
        assert_same(&format!("1{zeros}E-99999999999999999999999"), "0");
        assert_same(&format!("-.{zeros}1E99999999999999999999999"), "-INF");
    }
}

#[test]
fn flt_7_a_long_numeral_is_rounded_once_and_with_all_its_digits() {
    // From 655,360 on the exponents have one digit more than the parser of the standard library reads.
    for length in [60_000, 65_537, 70_000, 655_360, 700_000] {
        let zeros = "0".repeat(length);
        // A middle between two floats and one between two doubles, and the numbers next to them on both sides.
        let floats = [
            (format!("16777217{zeros}E-{length}"), 16_777_216.0),
            (format!("16777217{zeros}1E-{}", length + 1), 16_777_218.0),
            (format!("-0.{zeros}16777219E{}", length + 8), -16_777_220.0),
            (format!("0.{zeros}16777217{zeros}1E{}", length + 8), 16_777_218.0),
        ];
        for (literal, value) in floats {
            assert_eq!(float(&literal).get(), value, "{length} zeros");
        }
        let doubles = [
            (format!("9007199254740993{zeros}E-{length}"), 9_007_199_254_740_992.0),
            (format!("9007199254740993{zeros}1E-{}", length + 1), 9_007_199_254_740_994.0),
            (format!("-0.{zeros}9007199254740995E{}", length + 16), -9_007_199_254_740_996.0),
            (format!("0.{zeros}9007199254740993{zeros}1E{}", length + 16), 9_007_199_254_740_994.0),
        ];
        for (literal, value) in doubles {
            assert_eq!(double(&literal).get(), value, "{length} zeros");
        }
    }
}

#[test]
fn flt_8_a_number_goes_to_the_nearest_value_and_a_middle_to_the_even_one() {
    // From 2^24 on every second integer is a float, and from 2^53 on every second integer is a double.
    let floats = [
        ("16777217", 16_777_216.0),
        ("16777219", 16_777_220.0),
        ("-16777219", -16_777_220.0),
        ("16777217.0000000001", 16_777_218.0),
        // The last integers of which every one is a value, with the digits of an integer and with a point.
        ("8388607", 8_388_607.0),
        ("8388608", 8_388_608.0),
        ("8388609", 8_388_609.0),
        ("16777215", 16_777_215.0),
        ("16777216", 16_777_216.0),
        ("167772.15", 167_772.16),
    ];
    for (literal, value) in floats {
        assert_eq!(float(literal).get(), value, "{literal}");
    }
    let doubles = [
        ("9007199254740993", 9_007_199_254_740_992.0),
        ("9007199254740995", 9_007_199_254_740_996.0),
        ("9007199254740992999999999999999e-15", 9_007_199_254_740_992.0),
        ("9007199254740993.00000000000000000000000000000000001", 9_007_199_254_740_994.0),
        ("-900719925474099.5E1", -9_007_199_254_740_996.0),
        ("4503599627370495", 4_503_599_627_370_495.0),
        ("4503599627370496", 4_503_599_627_370_496.0),
        ("4503599627370497", 4_503_599_627_370_497.0),
        ("9007199254740991", 9_007_199_254_740_991.0),
        ("9007199254740992", 9_007_199_254_740_992.0),
    ];
    for (literal, value) in doubles {
        assert_eq!(double(literal).get(), value, "{literal}");
    }
    // The numeral lies just above the middle between two floats, and the double nearest to it is that middle.
    assert_eq!(float("1.00000005960464477539062500000001").get(), 1.0 + f32::EPSILON);
    // The two literals of section 2.2.1 that have the same float.
    assert_eq!(float("0.1"), float("0.10000000009"));
    assert_ne!(double("0.1"), double("0.10000000009"));
}

#[test]
fn flt_9_a_number_beyond_the_values_is_infinite_or_zero() {
    // The middle between the largest value and the power of two that would follow it is 2^128 − 2^103 for a float.
    let largest = (
        float("340282356779733661637539395458142568447"),
        float("-340282356779733661637539395458142568447"),
    );
    assert_eq!((largest.0.get(), largest.1.get()), (f32::MAX, f32::MIN));
    assert_eq!(float("340282356779733661637539395458142568448").get(), f32::INFINITY);
    assert_eq!(float("-340282356779733661637539395458142568448").get(), f32::NEG_INFINITY);
    // It is 2^1024 − 2^970, which is 1.797693134862315807...E308, for a double.
    assert_eq!(double("1.7976931348623158E308").get(), f64::MAX);
    assert_eq!(double("1.7976931348623159E308").get(), f64::INFINITY);
    // Half of the smallest value above zero is a middle, and zero is even.
    let (half_float, half_double) = (negative_power_of_two(150), negative_power_of_two(1075));
    assert_eq!((bits(&half_float).0, bits(&half_double).1), (0, 0));
    assert_eq!((bits(&format!("{half_float}1")).0, bits(&format!("{half_double}1")).1), (1, 1));
    assert_eq!((float("1e39").get(), double("1e400").get()), (f32::INFINITY, f64::INFINITY));
    assert_eq!((float("-1E39").get(), double("-1E400").get()), (f32::NEG_INFINITY, f64::NEG_INFINITY));
    assert_eq!((bits("1e-46").0, bits("1e-400").1), (0, 0));
}

#[test]
fn flt_10_a_zero_has_the_sign_of_its_literal() {
    for literal in ["-0", "-0.0", "-0E5", "-.0", "-1E-400", "-0E-99999999999999999999", "-0E99999999999999999999"] {
        assert_eq!(bits(literal), (1 << 31, 1 << 63), "{literal}");
    }
    for literal in ["0", "+0", "1E-400", "0E400", ".000", "+0.0e-0"] {
        assert_eq!(bits(literal), (0, 0), "{literal}");
    }
}

/// Numerals of every length up to 25 digits, with exponents across the range of both datatypes.
fn numerals() -> impl Iterator<Item = String> {
    let digits = "8446744073709551616123456";
    (1..=digits.len()).flat_map(move |length| {
        let digits = digits.split_at(digits.len() - length).1;
        (0..=length).flat_map(move |point| {
            let (integer, fraction) = digits.split_at(point);
            let exponents = (-60..=60).chain([-345, -330, -324, -308, 290, 308, 310]);
            exponents.map(move |exponent| format!("{integer}.{fraction}e{exponent}"))
        })
    })
}

#[test]
fn flt_11_the_rounding_is_that_of_ieee_754() {
    // The standard library documents that it rounds to the nearest value and a middle to the even one.
    for literal in numerals() {
        let expected = (literal.parse().map(f32::to_bits), literal.parse().map(f64::to_bits));
        let (single, double) = bits(&literal);
        assert_eq!((Ok(single), Ok(double)), expected, "{literal}");
    }
}

#[test]
fn flt_12_the_special_values_and_the_zeros_have_five_texts() {
    for (literal, canonical) in [
        ("INF", "INF"),
        ("+INF", "INF"),
        ("-INF", "-INF"),
        ("NaN", "NaN"),
        ("0", "0.0E0"),
        ("-0", "-0.0E0"),
        ("-.0E7", "-0.0E0"),
    ] {
        assert_eq!(float(literal).to_string(), canonical, "{literal}");
        assert_eq!(double(literal).to_string(), canonical, "{literal}");
    }
}

#[test]
fn flt_13_a_number_has_one_digit_before_the_point_and_an_exponent() {
    let cases = [
        ("1", "1.0E0"),
        ("+100", "1.0E2"),
        ("0.1", "1.0E-1"),
        ("1234.5", "1.2345E3"),
        ("-1.5e-7", "-1.5E-7"),
        ("10", "1.0E1"),
        ("-0.00102", "-1.02E-3"),
        ("999999", "9.99999E5"),
        ("1E10", "1.0E10"),
        ("7e-10", "7.0E-10"),
        ("3E38", "3.0E38"),
        ("-2E-38", "-2.0E-38"),
    ];
    for (literal, canonical) in cases {
        assert_eq!(float(literal).to_string(), canonical, "{literal}");
        assert_eq!(double(literal).to_string(), canonical, "{literal}");
    }
    assert_eq!(double("-6.02214076e+230").to_string(), "-6.02214076E230");
    assert_eq!(double("100000000000000000000000E-223").to_string(), "1.0E-200");
}

#[test]
fn flt_14_the_digits_are_the_fewest_whose_nearest_text_reads_back() {
    let doubles = [
        (f64::MAX, "1.7976931348623157E308"),
        (f64::from_bits(1), "5.0E-324"),
        (f64::MIN_POSITIVE, "2.2250738585072014E-308"),
        (0.1 + 0.2, "3.0000000000000004E-1"),
        (1.0 / 3.0, "3.333333333333333E-1"),
        (123_456_789_012_345.0, "1.23456789012345E14"),
        (1_234_567_890_123_456.0, "1.234567890123456E15"),
        // 2^-24 is 5.9604644775390625E-8, in the middle between two texts of 16 digits.
        (2_f64.powi(-24), "5.960464477539063E-8"),
        // The text 5.684341886080802E-14 reads as 2^-44 too, and 5.684341886080801E-14 is nearer and does not.
        (2_f64.powi(-44), "5.6843418860808015E-14"),
    ];
    for (number, canonical) in doubles {
        assert_eq!(Double::new(number).to_string(), canonical);
        assert_eq!(Double::new(-number).to_string(), format!("-{canonical}"));
        assert_eq!(double(canonical).get(), number);
    }
    let floats = [
        (f32::MAX, "3.4028235E38"),
        (f32::from_bits(1), "1.0E-45"),
        (f32::MIN_POSITIVE, "1.1754944E-38"),
        (1.0 / 3.0, "3.3333334E-1"),
        (16_777_216.0, "1.6777216E7"),
        // 2097152.25 is in the middle between two texts of 8 digits.
        (8_388_609.0 / 4.0, "2.0971523E6"),
        // The three powers of two whose shortest text is not the nearest one of its length.
        (2_f32.powi(-96), "1.26217745E-29"),
        (2_f32.powi(87), "1.54742505E26"),
        (2_f32.powi(90), "1.23794004E27"),
    ];
    for (number, canonical) in floats {
        assert_eq!(Float::new(number).to_string(), canonical);
        assert_eq!(Float::new(-number).to_string(), format!("-{canonical}"));
        assert_eq!(float(canonical).get(), number);
    }
}

#[test]
fn flt_15_the_zeros_are_equal_and_nan_equals_nothing() {
    assert_eq!((float("0"), double("0")), (float("-0"), double("-0")));
    assert_ne!((float("NaN"), float("INF")), (float("NaN"), float("INF")));
    assert_ne!(double("NaN"), double("NaN"));
    for literal in ["INF", "-INF", "1.5", "-1E-300"] {
        assert_eq!((float(literal), double(literal)), (float(literal), double(literal)), "{literal}");
        assert!(double(literal) != double("NaN") && double("NaN") != double(literal), "{literal}");
    }
    assert!(double("INF") != double("-INF") && double("1") != double("-1"));
}

#[test]
fn flt_16_the_order_is_that_of_the_numbers_and_nan_has_no_place() {
    fn assert_order<T: Debug + PartialOrd + XsdType>() {
        let read = |literal: &str| xsd_rs::parse::<T>(literal).unwrap();
        let sorted = ["-INF", "-3E38", "-1.5", "-1", "-1E-40", "0", "1E-40", "1", "1.5", "3E38", "INF"].map(read);
        for (index, value) in sorted.iter().enumerate() {
            for (other_index, other) in sorted.iter().enumerate() {
                assert_eq!(value.partial_cmp(other), Some(index.cmp(&other_index)), "{value:?} and {other:?}");
            }
            assert_eq!((value.partial_cmp(&read("NaN")), read("NaN").partial_cmp(value)), (None, None), "{value:?}");
        }
        assert_eq!(read("NaN").partial_cmp(&read("NaN")), None);
        assert_eq!(read("-0").partial_cmp(&read("0")), Some(Ordering::Equal));
        assert!(read("-1E-40") < read("-0") && read("-0") < read("1E-40"));
    }
    assert_order::<Float>();
    assert_order::<Double>();
}

#[test]
fn flt_17_identity_tells_the_zeros_apart_and_joins_nan() {
    fn assert_identity<T: Debug + XsdType>() {
        let read = |literal: &str| xsd_rs::parse::<T>(literal).unwrap();
        assert!(read("NaN").identical(&read("NaN")) && !read("NaN").identical(&read("1")) && !read("1").identical(&read("NaN")));
        assert!(!read("0").identical(&read("-0")) && read("-0").identical(&read("-0.0E5")));
        assert!(read("100").identical(&read("1.0E2")) && !read("INF").identical(&read("-INF")));
    }
    assert_identity::<Float>();
    assert_identity::<Double>();
    assert!(Double::new(-f64::NAN).identical(&Double::new(f64::NAN)));
}

#[test]
fn flt_21_the_fundamental_facets() {
    for datatype in [Datatype::Float, Datatype::Double] {
        assert_eq!((datatype.ordered(), datatype.bounded()), (Some(Ordered::Partial), Some(true)));
        assert_eq!((datatype.cardinality(), datatype.numeric()), (Some(Cardinality::Finite), Some(true)));
    }
}

#[test]
fn each_of_the_two_datatypes_is_primitive() {
    assert_eq!(
        (Datatype::Float.primitive(), Datatype::Double.primitive()),
        (Some(Primitive::Float), Some(Primitive::Double))
    );
}

#[test]
fn a_width_and_a_fill_apply_to_the_text() {
    let number = double("-12.5");
    assert_eq!(
        format!("[{number:>10}] [{number:<10}] [{number:*^10}]"),
        "[   -1.25E1] [-1.25E1   ] [*-1.25E1**]"
    );
    assert_eq!(
        format!("[{:6}] [{:<6}] [{:>6}]", float("INF"), float("NaN"), float("0")),
        "[   INF] [NaN   ] [ 0.0E0]"
    );
    // Nothing is rounded.
    assert_eq!(format!("{number:.1} {:.1} {:.1}", float("-INF"), float("NaN")), "-1.25E1 -INF NaN");
    assert_eq!(format!("{:+} {:+} {:+}", double("1"), double("INF"), double("NaN")), "+1.0E0 +INF NaN");
}

#[test]
fn a_number_is_shown_as_its_text() {
    let numbers = ["-INF", "NaN", "-0", "1e100"].map(double);
    assert_eq!(format!("{numbers:?}"), "[Double(-INF), Double(NaN), Double(-0.0E0), Double(1.0E100)]");
    assert_eq!(format!("{:?}", float("1.5")), "Float(1.5E0)");
}
