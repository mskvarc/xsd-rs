//! `xs:integer` and the twelve datatypes derived from it.

use std::fmt::Debug;
use xsd_rs::{
    Datatype,
    Error,
    XsdType,
    error::ErrorKind,
    facet::{Cardinality, Ordered},
    literal::Lexical,
    numeric::{Decimal, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
};

/// One of the thirteen datatypes.
struct Row {
    /// The datatype.
    datatype: Datatype,
    /// Its smallest and its largest value, as section 3.4 of the Recommendation has them.
    bounds: (Option<i128>, Option<i128>),
    /// The canonical representation of the value of a literal.
    canonical: fn(&str) -> Result<String, Error>,
    /// Whether the check of a literal, which gives no value, accepts it.
    is_literal: fn(&str) -> bool,
}

impl Row {
    /// The row of the Rust type `T`.
    fn new<T: XsdType>(minimum: Option<i128>, maximum: Option<i128>) -> Row {
        Row {
            datatype: T::DATATYPE,
            bounds: (minimum, maximum),
            canonical: |literal| xsd_rs::parse::<T>(literal).map(|value| value.to_string()),
            is_literal: |literal| Lexical::<T>::new(literal).is_ok(),
        }
    }

    /// Whether the integer is in the value space.
    fn contains(&self, integer: i128) -> bool {
        self.bounds.0.is_none_or(|minimum| minimum <= integer) && self.bounds.1.is_none_or(|maximum| integer <= maximum)
    }

    /// Asserts that a literal of an integer has this canonical representation, or is refused for its value.
    fn assert_read(&self, literal: &str, expected: Option<&str>) {
        assert_eq!((self.is_literal)(literal), expected.is_some(), "{literal:?} as {}", self.datatype);
        match (self.canonical)(literal) {
            Ok(canonical) => assert_eq!(Some(canonical.as_str()), expected, "{literal:?} as {}", self.datatype),
            Err(error) => {
                assert_eq!(expected, None, "{literal:?} as {}", self.datatype);
                let found = (error.kind(), error.position(), error.simple_type().nearest_built_in());
                assert_eq!(found, (ErrorKind::Lexical, None, self.datatype), "{literal:?}");
            }
        }
    }
}

/// The thirteen datatypes.
fn rows() -> [Row; 13] {
    [
        Row::new::<Integer>(None, None),
        Row::new::<NonPositiveInteger>(None, Some(0)),
        Row::new::<NegativeInteger>(None, Some(-1)),
        Row::new::<NonNegativeInteger>(Some(0), None),
        Row::new::<PositiveInteger>(Some(1), None),
        Row::new::<i64>(Some(-9_223_372_036_854_775_808), Some(9_223_372_036_854_775_807)),
        Row::new::<i32>(Some(-2_147_483_648), Some(2_147_483_647)),
        Row::new::<i16>(Some(-32_768), Some(32_767)),
        Row::new::<i8>(Some(-128), Some(127)),
        Row::new::<u64>(Some(0), Some(18_446_744_073_709_551_615)),
        Row::new::<u32>(Some(0), Some(4_294_967_295)),
        Row::new::<u16>(Some(0), Some(65_535)),
        Row::new::<u8>(Some(0), Some(255)),
    ]
}

/// The literals that a datatype accepts among `literals`.
fn accepted<T: XsdType>(literals: &[&'static str]) -> Vec<&'static str> {
    let is_literal = |literal: &&str| xsd_rs::parse::<T>(literal).is_ok();
    literals.iter().copied().filter(is_literal).collect()
}

/// Zero, one and a number with zeros at the start, with every sign.
const SIGNED: [&str; 15] = ["0", "+0", "-0", "000", "+000", "-000", "5", "+5", "-5", "1", "+1", "-1", "001", "+001", "-001"];

#[test]
fn int_1_the_value_space_is_every_integer() {
    for literal in ["0", "-1", "12678967543233", &"9".repeat(200), &format!("-1{}", "0".repeat(200))] {
        let integer = xsd_rs::parse::<Integer>(literal).unwrap();
        assert_eq!(integer.to_string(), literal);
        assert_eq!(Integer::try_from(xsd_rs::parse::<Decimal>(literal).unwrap()), Ok(integer));
    }
    let error = Integer::try_from(Decimal::new(15, 1).unwrap()).unwrap_err();
    assert_eq!(
        (error.kind(), error.simple_type().nearest_built_in()),
        (ErrorKind::ValueSpace, Datatype::Integer)
    );
}

#[test]
fn an_integer_knows_its_sign_and_the_number_of_its_digits() {
    let long = format!("-{}", "9".repeat(60));
    for (literal, is_negative, digits) in [("0", false, 1), ("-0", false, 1), ("0100", false, 3), ("-12", true, 2), (&long, true, 60)] {
        let integer = xsd_rs::parse::<Integer>(literal).unwrap();
        assert_eq!((integer.is_negative(), integer.total_digits()), (is_negative, digits), "{literal}");
    }
}

#[test]
fn int_2_a_literal_is_digits_with_an_optional_sign() {
    let refused = [
        ("", 0),
        ("+", 1),
        ("-", 1),
        ("1.", 1),
        ("1.0", 1),
        (".0", 0),
        ("1e2", 1),
        (" 1", 0),
        ("1 ", 1),
        ("0x1F", 1),
        ("\u{661}", 0),
        ("+-1", 1),
        ("--1", 1),
        ("1,000", 1),
    ];
    for row in rows() {
        for (text, position) in refused {
            let error = (row.canonical)(text).unwrap_err();
            let found = (error.kind(), error.position(), error.simple_type().nearest_built_in());
            assert_eq!(found, (ErrorKind::Lexical, Some(position), row.datatype), "{text:?}");
            assert!(!(row.is_literal)(text), "{text:?} as {}", row.datatype);
        }
    }
    for literal in ["1.", "1.0", ".0"] {
        assert!(xsd_rs::parse::<Decimal>(literal).unwrap().is_integer(), "{literal}");
    }
}

#[test]
fn int_3_leading_zeros_do_not_change_the_value() {
    for zeros in [0, 1, 10, 17, 18, 19, 20, 100] {
        let zeros = "0".repeat(zeros);
        for digits in ["0", "7", "1234567890123456789", "340282366920938463463374607431768211456"] {
            for sign in ["", "+", "-"] {
                let literal = format!("{sign}{zeros}{digits}");
                let integer = xsd_rs::parse::<Integer>(&literal).unwrap();
                assert_eq!(integer, xsd_rs::parse(&format!("{sign}{digits}")).unwrap(), "{literal}");
                assert_eq!(Decimal::from(integer), xsd_rs::parse(&literal).unwrap(), "{literal}");
            }
        }
    }
}

#[test]
fn int_4_canonical_integer_has_no_plus_and_no_leading_zero() {
    for (literal, canonical) in [("+007", "7"), ("-0", "0"), ("-007", "-7"), ("+0", "0"), ("+100000", "100000"), ("0", "0")] {
        assert_eq!(xsd_rs::parse::<Integer>(literal).unwrap().to_string(), canonical, "{literal}");
    }
}

/// Asserts that a format changes the width and the sign of the text of 7 or of -7, and no digit.
fn assert_padded<T: XsdType>(literal: &str) {
    let value = xsd_rs::parse::<T>(literal).unwrap();
    let number = literal.parse::<i32>().unwrap();
    assert_eq!(
        format!("[{value:>5}] [{value:<5}] [{value:*^5}] [{value:05}] [{value:+}] [{value:.3}] [{value:5.0}]"),
        format!("[{number:>5}] [{number:<5}] [{number:*^5}] [{number:05}] [{number:+}] [{number}] [{number:5}]"),
        "{}",
        T::DATATYPE
    );
}

#[test]
fn int_4_a_format_pads_the_text_and_a_precision_has_no_effect() {
    assert_padded::<Integer>("7");
    assert_padded::<Integer>("-7");
    assert_padded::<NonNegativeInteger>("7");
    assert_padded::<PositiveInteger>("7");
    assert_padded::<NonPositiveInteger>("-7");
    assert_padded::<NegativeInteger>("-7");
}

#[test]
fn int_5_a_derived_datatype_has_the_integers_within_its_bounds() {
    let rows = rows();
    // Each bound of the table with the integers next to it, for every datatype.
    let bounds = rows.iter().flat_map(|row| [row.bounds.0, row.bounds.1]).flatten();
    for near in bounds.flat_map(|bound| [bound - 1, bound, bound + 1]) {
        let literal = near.to_string();
        for row in &rows {
            row.assert_read(&literal, row.contains(near).then_some(literal.as_str()));
        }
    }
    let beyond = "9".repeat(60);
    for row in &rows {
        row.assert_read(&beyond, row.bounds.1.is_none().then_some(beyond.as_str()));
        let below = format!("-{beyond}");
        row.assert_read(&below, row.bounds.0.is_none().then_some(below.as_str()));
    }
}

#[test]
fn int_5_the_examples_of_the_recommendation_are_literals() {
    let examples: [&[&str]; 13] = [
        &["-1", "0", "12678967543233", "+100000"],
        &["-1", "0", "-12678967543233", "-100000"],
        &["-1", "-12678967543233", "-100000"],
        &["1", "0", "12678967543233", "+100000"],
        &["1", "12678967543233", "+100000"],
        &["-1", "0", "12678967543233", "+100000"],
        &["-1", "0", "126789675", "+100000"],
        &["-1", "0", "12678", "+10000"],
        &["-1", "0", "126", "+100"],
        &["0", "12678967543233", "100000"],
        &["0", "1267896754", "100000"],
        &["0", "12678", "10000"],
        &["0", "126", "100"],
    ];
    for (row, literals) in rows().iter().zip(examples) {
        for literal in literals {
            row.assert_read(literal, Some(literal.trim_start_matches('+')));
        }
    }
}

#[test]
fn int_6_only_a_zero_goes_without_a_minus_in_non_positive_integer() {
    let expected = ["0", "+0", "-0", "000", "+000", "-000", "-5", "-1", "-001"];
    assert_eq!(accepted::<NonPositiveInteger>(&SIGNED), expected);
}

#[test]
fn int_7_negative_integer_has_a_minus_and_a_digit_that_is_no_zero() {
    assert_eq!(accepted::<NegativeInteger>(&SIGNED), ["-5", "-1", "-001"]);
}

#[test]
fn int_8_only_a_zero_has_a_minus_in_non_negative_integer() {
    let expected = ["0", "+0", "-0", "000", "+000", "-000", "5", "+5", "1", "+1", "001", "+001"];
    assert_eq!(accepted::<NonNegativeInteger>(&SIGNED), expected);
}

#[test]
fn int_9_positive_integer_has_a_digit_that_is_no_zero_and_no_minus() {
    assert_eq!(accepted::<PositiveInteger>(&SIGNED), ["5", "+5", "1", "+1", "001", "+001"]);
}

#[test]
fn int_10_an_unsigned_integer_may_have_a_sign() {
    let expected = accepted::<NonNegativeInteger>(&SIGNED);
    assert_eq!(accepted::<u64>(&SIGNED), expected);
    assert_eq!(accepted::<u32>(&SIGNED), expected);
    assert_eq!(accepted::<u16>(&SIGNED), expected);
    assert_eq!(accepted::<u8>(&SIGNED), expected);
    assert_eq!((xsd_rs::parse::<u8>("+255"), xsd_rs::parse::<u8>("-0")), (Ok(255), Ok(0)));
}

#[test]
fn int_11_a_signed_integer_is_valid_by_its_value_alone() {
    assert_eq!(accepted::<i64>(&SIGNED), SIGNED);
    assert_eq!(accepted::<i32>(&SIGNED), SIGNED);
    assert_eq!(accepted::<i16>(&SIGNED), SIGNED);
    assert_eq!(accepted::<i8>(&SIGNED), SIGNED);
    assert_eq!(
        accepted::<i8>(&["+127", "0127", "-128", "-0128", "128", "+0128", "-129"]),
        ["+127", "0127", "-128", "-0128"]
    );
}

#[test]
fn int_12_every_datatype_writes_the_canonical_integer() {
    for row in rows() {
        for literal in SIGNED {
            let value = literal.parse::<i128>().unwrap();
            let canonical = value.to_string();
            row.assert_read(literal, row.contains(value).then_some(canonical.as_str()));
        }
    }
}

/// Asserts that the values of the literals, which stand in their order, are equal and ordered as the numbers are.
fn assert_order<T: XsdType + Ord>(literals: &[&str]) {
    let values = literals.iter().map(|literal| xsd_rs::parse::<T>(literal).unwrap()).collect::<Vec<_>>();
    for (index, value) in values.iter().enumerate() {
        for (other_index, other) in values.iter().enumerate() {
            let is_same = index == other_index;
            assert_eq!(value.cmp(other), index.cmp(&other_index), "{value} and {other} as {}", T::DATATYPE);
            assert_eq!((value == other, value.identical(other)), (is_same, is_same), "{value} and {other}");
        }
    }
}

#[test]
fn int_13_the_order_is_that_of_the_numbers() {
    let (large, larger) = (format!("1{}", "0".repeat(50)), "9".repeat(51));
    let (small, smaller) = (format!("-{large}"), format!("-{larger}"));
    assert_order::<Integer>(&[&smaller, &small, "-10", "-9", "0", "9", "10", &large, &larger]);
    assert_order::<NonPositiveInteger>(&[&smaller, &small, "-10", "-9", "0"]);
    assert_order::<NegativeInteger>(&[&smaller, &small, "-10", "-9", "-1"]);
    assert_order::<NonNegativeInteger>(&["0", "9", "10", &large, &larger]);
    assert_order::<PositiveInteger>(&["1", "9", "10", &large, &larger]);
    assert_order::<i64>(&["-9223372036854775808", "-10", "-9", "0", "9", "10", "9223372036854775807"]);
    assert_order::<i32>(&["-10", "-9", "0", "9", "10"]);
    assert_order::<i16>(&["-10", "-9", "0", "9", "10"]);
    assert_order::<i8>(&["-10", "-9", "0", "9", "10"]);
    assert_order::<u64>(&["0", "9", "10", "18446744073709551615"]);
    assert_order::<u32>(&["0", "9", "10"]);
    assert_order::<u16>(&["0", "9", "10"]);
    assert_order::<u8>(&["0", "9", "10"]);
}

#[test]
fn int_14_one_number_is_one_value_in_every_type() {
    let one = Decimal::from(1);
    assert_eq!(xsd_rs::parse::<Decimal>("1.0"), Ok(one.clone()));
    let as_decimals = [
        Decimal::from(xsd_rs::parse::<Integer>("1").unwrap()),
        Decimal::from(xsd_rs::parse::<NonNegativeInteger>("+1").unwrap()),
        Decimal::from(xsd_rs::parse::<PositiveInteger>("01").unwrap()),
        Decimal::from(xsd_rs::parse::<i64>("1").unwrap()),
        Decimal::from(xsd_rs::parse::<i32>("1").unwrap()),
        Decimal::from(xsd_rs::parse::<i16>("1").unwrap()),
        Decimal::from(xsd_rs::parse::<i8>("1").unwrap()),
        Decimal::from(xsd_rs::parse::<u64>("1").unwrap()),
        Decimal::from(xsd_rs::parse::<u32>("1").unwrap()),
        Decimal::from(xsd_rs::parse::<u16>("1").unwrap()),
        Decimal::from(xsd_rs::parse::<u8>("1").unwrap()),
        Decimal::from(1_i128),
        Decimal::from(1_u128),
        Decimal::from(1_isize),
        Decimal::from(1_usize),
    ];
    assert!(as_decimals.iter().all(|value| value.identical(&one)), "{as_decimals:?}");
    let minus = Decimal::from(-1);
    assert_eq!(Decimal::from(xsd_rs::parse::<NegativeInteger>("-1").unwrap()), minus);
    assert_eq!(Decimal::from(xsd_rs::parse::<NonPositiveInteger>("-1").unwrap()), minus);
}

/// Asserts that a conversion refuses with this kind and names this datatype.
fn assert_refused<T: Debug>(result: Result<T, Error>, kind: ErrorKind, datatype: Datatype) {
    let error = result.unwrap_err();
    let found = (error.kind(), error.position(), error.simple_type().nearest_built_in());
    assert_eq!(found, (kind, None, datatype));
}

/// Asserts that `T` takes each integer that it holds from `Decimal`, `Integer` and an `i128`, and refuses the others.
macro_rules! assert_narrowed {
    ($($type:ty),*) => {
        $(
            let row = rows().into_iter().find(|row| row.datatype == <$type>::DATATYPE).unwrap();
            let bounds = [row.bounds.0, row.bounds.1].into_iter().flatten();
            for number in bounds.flat_map(|bound| [bound - 1, bound, bound + 1]).chain([i128::MIN, 0, i128::MAX]) {
                let results = [<$type>::try_from(Decimal::from(number)), <$type>::try_from(Integer::from(number))];
                for result in results {
                    if row.contains(number) {
                        assert_eq!(result.unwrap().to_string(), number.to_string(), "{}", row.datatype);
                    } else {
                        assert_refused(result, ErrorKind::ValueSpace, row.datatype);
                    }
                }
            }
            assert_refused(<$type>::try_from(Decimal::new(-15, 1).unwrap()), ErrorKind::ValueSpace, row.datatype);
        )*
    };
}

#[test]
fn int_14_a_conversion_to_a_datatype_keeps_the_value_or_refuses_it() {
    assert_narrowed!(NonPositiveInteger, NegativeInteger, NonNegativeInteger, PositiveInteger);
    assert_narrowed!(i64, i32, i16, i8, u64, u32, u16, u8);
    assert_refused(NegativeInteger::try_from(0), ErrorKind::ValueSpace, Datatype::NegativeInteger);
    assert_refused(NonPositiveInteger::try_from(1_i8), ErrorKind::ValueSpace, Datatype::NonPositiveInteger);
    assert_refused(NonNegativeInteger::try_from(-1), ErrorKind::ValueSpace, Datatype::NonNegativeInteger);
    assert_refused(PositiveInteger::try_from(0_u8), ErrorKind::ValueSpace, Datatype::PositiveInteger);
    assert_refused(u8::try_from(NonNegativeInteger::from(256_u16)), ErrorKind::ValueSpace, Datatype::UnsignedByte);
    assert_refused(PositiveInteger::try_from(0), ErrorKind::ValueSpace, Datatype::PositiveInteger);
    let zero = PositiveInteger::try_from(NonNegativeInteger::from(0_u8));
    assert_refused(zero, ErrorKind::ValueSpace, Datatype::PositiveInteger);
    let zero = NonPositiveInteger::try_from(0).unwrap();
    assert_refused(NegativeInteger::try_from(zero.clone()), ErrorKind::ValueSpace, Datatype::NegativeInteger);
    assert_eq!(NonNegativeInteger::try_from(Integer::from(zero)), Ok(NonNegativeInteger::from(0_u8)));
}

#[test]
fn int_14_a_conversion_to_another_integer_of_rust_keeps_the_value_or_refuses_it() {
    for number in [i128::MIN, -1, 0, 1, i128::MAX] {
        assert_eq!(i128::try_from(Integer::from(number)), Ok(number));
        assert_eq!(i128::try_from(Decimal::from(number)), Ok(number));
    }
    assert_eq!(u128::try_from(Decimal::from(u128::MAX)), Ok(u128::MAX));
    assert_eq!(isize::try_from(Integer::from(isize::MIN)), Ok(isize::MIN));
    assert_eq!(usize::try_from(PositiveInteger::try_from(usize::MAX).unwrap()), Ok(usize::MAX));

    let kind = ErrorKind::NoCounterpart;
    assert_refused(i128::try_from(Integer::from(1_u128 << 127)), kind, Datatype::Integer);
    assert_refused(u128::try_from(NegativeInteger::try_from(-1).unwrap()), kind, Datatype::NegativeInteger);
    assert_refused(i128::try_from(Decimal::new(5, 1).unwrap()), kind, Datatype::Decimal);
    let long = xsd_rs::parse::<NonNegativeInteger>(&"9".repeat(50)).unwrap();
    assert_refused(u128::try_from(long.clone()), kind, Datatype::NonNegativeInteger);
    assert_refused(usize::try_from(long), kind, Datatype::NonNegativeInteger);
    assert_refused(
        isize::try_from(NonPositiveInteger::try_from(i128::MIN).unwrap()),
        kind,
        Datatype::NonPositiveInteger,
    );
}

/// Asserts that a number of each source converts into each integer of Rust as the same `i128` does, borrowed and owned. A
/// refusal has the kind and the datatype of the target, or that of the source where the target has none.
macro_rules! assert_converted {
    ($number:ident: $($source:ident),*) => {
        $(
            if let Ok(value) = xsd_rs::parse::<$source>(&$number.to_string()) {
                assert_converted!(value, $number, ErrorKind::ValueSpace => i8, i16, i32, i64, u8, u16, u32, u64);
                assert_converted!(value, $number, ErrorKind::NoCounterpart, $source::DATATYPE => i128, isize, u128, usize);
            }
        )*
    };
    ($value:ident, $number:ident, $kind:expr => $($target:ident),*) => {
        $(assert_converted!($value, $number, $kind, $target::DATATYPE => $target);)*
    };
    ($value:ident, $number:ident, $kind:expr, $datatype:expr => $($target:ident),*) => {
        $(
            for result in [$target::try_from(&$value), $target::try_from($value.clone())] {
                match $target::try_from($number) {
                    Ok(number) => assert_eq!(result, Ok(number)),
                    Err(_) => assert_refused(result, $kind, $datatype),
                }
            }
        )*
    };
}

#[test]
fn int_14_a_borrowed_number_converts_as_an_owned_one() {
    let mut refused = 0;
    for bits in [0, 7, 8, 15, 16, 31, 32, 63, 64, 126] {
        let bound = 1_i128 << bits;
        for number in [-bound - 1, -bound, -bound + 1, bound - 1, bound, bound + 1] {
            assert_converted!(number: Decimal, Integer, NonPositiveInteger, NegativeInteger, NonNegativeInteger, PositiveInteger);
            refused += usize::from(u8::try_from(&Integer::from(number)).is_err());
        }
    }
    assert!((30..60).contains(&refused), "{refused} of 60");
    let half = Decimal::new(15, 1).unwrap();
    assert_refused(i64::try_from(&half), ErrorKind::ValueSpace, Datatype::Long);
    assert_refused(i128::try_from(&half), ErrorKind::NoCounterpart, Datatype::Decimal);
    let long = xsd_rs::parse::<Integer>(&"9".repeat(50)).unwrap();
    assert_refused(u64::try_from(&long), ErrorKind::ValueSpace, Datatype::UnsignedLong);
    assert_refused(u128::try_from(&long), ErrorKind::NoCounterpart, Datatype::Integer);
}

#[test]
fn int_16_the_fundamental_facets() {
    for row in rows() {
        let is_bounded = row.bounds.0.is_some() && row.bounds.1.is_some();
        let cardinality = if is_bounded { Cardinality::Finite } else { Cardinality::CountablyInfinite };
        let found = (
            row.datatype.ordered(),
            row.datatype.numeric(),
            row.datatype.bounded(),
            row.datatype.cardinality(),
        );
        assert_eq!(
            found,
            (Some(Ordered::Total), Some(true), Some(is_bounded), Some(cardinality)),
            "{}",
            row.datatype
        );
    }
}

#[test]
fn int_17_a_literal_of_any_length_is_judged_by_its_value() {
    assert_eq!(xsd_rs::parse::<i8>("000000000000000000000000000127"), Ok(127));
    let zeros = "0".repeat(1000);
    for row in rows().iter().filter(|row| row.bounds.0.is_some() && row.bounds.1.is_some()) {
        for bound in [row.bounds.0, row.bounds.1].into_iter().flatten() {
            for near in [bound - 1, bound, bound + 1] {
                let sign = if near < 0 { "-" } else { "+" };
                let canonical = near.to_string();
                let literal = format!("{sign}{zeros}{}", near.unsigned_abs());
                row.assert_read(&literal, row.contains(near).then_some(canonical.as_str()));
            }
        }
        row.assert_read(&"1".repeat(1000), None);
        row.assert_read("18446744073709551617", None);
    }
}

#[test]
fn dec_19_an_integer_is_rounded_as_the_decimal_is() {
    // 2^53 + 1 lies halfway between two values, and 2^53 is the even one.
    for (literal, expected) in [("9007199254740993", 9_007_199_254_740_992.0), ("-7", -7.0), ("0", 0.0)] {
        let number: Integer = literal.parse().unwrap();
        assert_eq!(number.to_f64_nearest().to_bits(), f64::to_bits(expected), "{literal}");
    }
    let huge: Integer = format!("-1{}", "0".repeat(400)).parse().unwrap();
    assert_eq!(huge.to_f64_nearest(), f64::NEG_INFINITY);
}
