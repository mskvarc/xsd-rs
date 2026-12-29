//! The boundary between the two forms, compared with numbers that are written and compared as texts.

use crate::{
    Datatype,
    Error,
    Value,
    error::Limit,
    numeric::{Decimal, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger, decimal::Form},
};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::{
    cmp::Ordering,
    hash::{BuildHasher, BuildHasherDefault},
};
use std::hash::DefaultHasher;

/// 2^128 − 1, the largest number without its point that the small form holds.
const LARGEST: &str = "340282366920938463463374607431768211455";

/// More digits than any number of these tests has on one side of its point.
const WIDTH: usize = 90;

/// A number as the digits on both sides of its point, without the zeros that do not change it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Reference {
    is_negative: bool,
    integer: String,
    fraction: String,
}

impl Reference {
    /// The number `digits` / 10^`scale`, or its negative.
    fn new(is_negative: bool, digits: &str, scale: usize) -> Reference {
        let digits = format!("{digits:0>scale$}");
        let (integer, fraction) = digits.split_at(digits.len() - scale);
        let (integer, fraction) = (integer.trim_start_matches('0'), fraction.trim_end_matches('0'));
        Reference {
            is_negative: is_negative && !(integer.is_empty() && fraction.is_empty()),
            integer: integer.to_string(),
            fraction: fraction.to_string(),
        }
    }

    /// The canonical representation.
    fn text(&self) -> String {
        let sign = if self.is_negative { "-" } else { "" };
        let integer = if self.integer.is_empty() { "0" } else { &self.integer };
        let point = if self.fraction.is_empty() { "" } else { "." };
        format!("{sign}{integer}{point}{}", self.fraction)
    }

    /// Whether the small form holds the number.
    fn is_small(&self) -> bool {
        let digits = format!("{}{}", self.integer, self.fraction);
        let digits = digits.trim_start_matches('0');
        let is_in_range = digits.len() < LARGEST.len() || digits.len() == LARGEST.len() && digits <= LARGEST;
        is_in_range && self.fraction.len() <= 38
    }

    /// The order of the numbers, by texts that have as many digits on each side of the point.
    fn order(&self, other: &Reference) -> Ordering {
        let key = |number: &Reference| format!("{:0>WIDTH$}{:0<WIDTH$}", number.integer, number.fraction);
        match (self.is_negative, other.is_negative) {
            (false, false) => key(self).cmp(&key(other)),
            (true, true) => key(other).cmp(&key(self)),
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
        }
    }

    /// Literals of the number, with and without the zeros and the signs that do not change it.
    fn literals(&self) -> Vec<String> {
        let signs: &[&str] = match (self.is_negative, self.text() == "0") {
            (true, _) => &["-"],
            (false, true) => &["", "+", "-"],
            (false, false) => &["", "+"],
        };
        let zeros = ["", "0", "0000000000000000000000000"];
        let mut literals = Vec::new();
        for sign in signs {
            for leading in zeros {
                for trailing in zeros {
                    literals.push(format!("{sign}{leading}{}.{}{trailing}", self.integer, self.fraction));
                }
                literals.push(format!("{sign}{leading}{}", self.integer));
            }
        }
        // A point needs a digit on one side, and only an integer goes without one.
        literals.retain(|literal| literal.contains(|character: char| character.is_ascii_digit()));
        literals.retain(|literal| self.fraction.is_empty() || literal.contains('.'));
        literals
    }
}

/// Every way to make the number `digits` / 10^`scale` or its negative.
fn values(is_negative: bool, digits: &str, scale: usize) -> Vec<Decimal> {
    let number = Reference::new(is_negative, digits, scale);
    let mut values = number.literals().iter().map(|literal| literal.parse().unwrap()).collect::<Vec<Decimal>>();
    let signed = |digits: &str| format!("{}{digits}", if is_negative { "-" } else { "" }).parse::<i128>();
    for zeros in 0..3 {
        let scaled = Decimal::from_scaled_digits(
            is_negative,
            format!("00{digits}{}", "0".repeat(zeros)).as_bytes(),
            i64::try_from(scale + zeros).unwrap(),
        );
        values.push(scaled.unwrap());
        if let Ok(unscaled) = signed(&format!("{digits}{}", "0".repeat(zeros))) {
            values.push(Decimal::new(unscaled, u32::try_from(scale + zeros).unwrap()).unwrap());
        }
    }
    if let Ok(unscaled) = digits.parse::<u128>() {
        let magnitude = tempora::Decimal::new(unscaled, u8::try_from(scale).unwrap());
        values.extend(magnitude.map(|magnitude| Decimal::from_parts(is_negative, magnitude.mantissa(), magnitude.scale())));
    }
    if scale == 0 {
        values.extend(signed(digits).map(Decimal::from));
        values.extend(digits.parse::<u128>().ok().filter(|_| !is_negative).map(Decimal::from));
    }
    values
}

/// Digits next to the end of the small form, to the powers of ten and to the ends of the 64 bits that the scanner reads.
fn digits() -> Vec<String> {
    let mut digits = ["0", "1", "5", "9", "10", "12", "18446744073709551615", "18446744073709551616"]
        .map(String::from)
        .to_vec();
    let start = LARGEST.strip_suffix("1455").unwrap();
    digits.extend((1440..=1470).map(|end| format!("{start}{end}")));
    digits.extend((0..10).flat_map(|digit| [format!("{LARGEST}{digit}"), format!("{digit}{LARGEST}")]));
    for zeros in [18, 19, 20, 37, 38, 39, 40] {
        digits.push("9".repeat(zeros));
        digits.push(format!("1{}", "0".repeat(zeros)));
        digits.push(format!("1{}1", "0".repeat(zeros)));
    }
    digits
}

/// Each number next to the boundary with the value of its canonical representation.
fn neighbours() -> Vec<(Reference, Decimal)> {
    let mut neighbours = Vec::new();
    for digits in digits() {
        for scale in 0..=41 {
            for is_negative in [false, true] {
                let number = Reference::new(is_negative, &digits, scale);
                let value = number.text().parse().unwrap();
                neighbours.push((number, value));
            }
        }
    }
    neighbours
}

/// The hash of a value under fixed keys.
fn hash(value: &Decimal) -> u64 {
    BuildHasherDefault::<DefaultHasher>::default().hash_one(value)
}

#[test]
fn a_value_next_to_the_boundary_has_one_form_however_it_is_made() {
    let mut forms = [0, 0];
    for digits in digits() {
        for scale in 0..=41 {
            for is_negative in [false, true] {
                let number = Reference::new(is_negative, &digits, scale);
                let expected = number.text().parse::<Decimal>().unwrap();
                for value in values(is_negative, &digits, scale) {
                    assert_eq!(matches!(value.value, Form::Small(_)), number.is_small(), "{value}");
                    assert_eq!((&value, value.to_string()), (&expected, number.text()));
                    assert_eq!((hash(&value), value.cmp(&expected)), (hash(&expected), Ordering::Equal), "{value}");
                    forms[usize::from(number.is_small())] += 1;
                }
            }
        }
    }
    assert!(forms.iter().all(|count| *count > 10_000), "{forms:?}");
}

#[test]
fn a_small_value_is_its_sign_and_its_absolute_value() {
    for (number, value) in neighbours() {
        let again = value
            .magnitude()
            .map(|magnitude| Decimal::from_parts(value.is_negative(), magnitude.mantissa(), magnitude.scale()));
        assert_eq!(again, number.is_small().then_some(value));
    }
}

#[test]
fn both_forms_have_one_order_one_hash_and_one_text() {
    let mut neighbours = neighbours();
    neighbours.sort_by(|(left, _), (right, _)| left.order(right));
    // The next ones are equal or next to each value, and the others are anywhere.
    let count = neighbours.len();
    for (index, (number, value)) in neighbours.iter().enumerate() {
        let others = (0..12).map(|step| index + step).chain((1..12).map(|step| index + step * 499));
        for (other_number, other) in others.map(|other| &neighbours[other % count]) {
            let order = number.order(other_number);
            assert_eq!((value.cmp(other), other.cmp(value)), (order, order.reverse()), "{value} and {other}");
            let is_equal = order == Ordering::Equal;
            assert_eq!(
                (value == other, value.to_string() == other.to_string()),
                (is_equal, is_equal),
                "{value} and {other}"
            );
            assert_eq!(hash(value) == hash(other), is_equal, "{value} and {other}");
            let (value, other) = (Value::from(value.clone()), Value::from(other.clone()));
            assert_eq!(
                (value.identity_key() == other.identity_key(), value.equality_key() == other.equality_key()),
                (is_equal, is_equal),
                "{value} and {other}"
            );
        }
    }
}

#[test]
fn both_forms_count_the_same_digits() {
    for (number, value) in neighbours() {
        let fraction = u64::try_from(number.fraction.len()).unwrap();
        // The facet `totalDigits` counts every digit after the point, zeros at the start of a fraction included.
        let digits = u64::try_from(number.integer.len()).unwrap() + fraction;
        assert_eq!((value.total_digits(), value.fraction_digits()), (digits.max(1), fraction), "{value}");
        assert_eq!((value.is_integer(), value.is_negative()), (fraction == 0, number.is_negative), "{value}");
    }
}

#[test]
fn a_width_and_a_fill_apply_to_both_forms() {
    let large = format!("-1{}", "0".repeat(40)).parse::<Decimal>().unwrap();
    let small = "-12.5".parse::<Decimal>().unwrap();
    assert_eq!(
        format!("{small:>8}|{small:<8}|{small:08}|{:+}", Decimal::from(7)),
        "   -12.5|-12.5   |-00012.5|+7"
    );
    assert_eq!(format!("{large:*>44}"), format!("**{large}"));
    assert_eq!(format!("{small:.1}|{large:.0}"), format!("-12.5|{large}"));
}

#[test]
fn a_number_shows_its_type_and_its_text_when_it_is_debugged() {
    let shown = |literal: &str| format!("{:?}", literal.parse::<Decimal>().unwrap());
    assert_eq!(shown("-012.50"), "Decimal(-12.5)");
    let digits = "9".repeat(50);
    assert_eq!(shown(&digits), format!("Decimal({digits})"));
    let numbers = (
        Integer::from(-7),
        NonNegativeInteger::from(7_u8),
        PositiveInteger::try_from(7).unwrap(),
        NonPositiveInteger::try_from(0).unwrap(),
        NegativeInteger::try_from(-7).unwrap(),
    );
    assert_eq!(
        format!("{numbers:?}"),
        "(Integer(-7), NonNegativeInteger(7), PositiveInteger(7), NonPositiveInteger(0), NegativeInteger(-7))"
    );
}

#[test]
fn digits_and_a_scale_have_one_value_whatever_zeros_they_hold() {
    let scaled = |negative, digits: &str, scale| Decimal::from_scaled_digits(negative, digits.as_bytes(), scale).unwrap();
    for digits in digits() {
        for scale in 0..=41 {
            for is_negative in [false, true] {
                let number = Reference::new(is_negative, &digits, scale);
                let expected = number.text().parse::<Decimal>().unwrap();
                let scale = i64::try_from(scale).unwrap();
                for zeros in [1, 2, 25] {
                    let (digits, more) = (format!("{}{digits}{}", "0".repeat(zeros), "0".repeat(zeros)), i64::try_from(zeros).unwrap());
                    assert_eq!(scaled(is_negative, &digits, scale + more), expected, "{digits} / 10^{scale}");
                }
                assert_eq!(scaled(is_negative, &digits, scale), expected, "{digits} / 10^{scale}");
            }
        }
    }
    // A scale below zero puts zeros behind the digits.
    for (digits, scale, literal) in [("125", -2, "12500"), ("10", -1, "100"), ("07", -40, &format!("7{}", "0".repeat(40)))] {
        assert_eq!(scaled(true, digits, scale), format!("-{literal}").parse().unwrap(), "{digits} / 10^{scale}");
    }
}

#[test]
fn a_scale_adds_at_most_131072_zeros_on_either_side() {
    let scaled = |digits: &str, scale| Decimal::from_scaled_digits(false, digits.as_bytes(), scale).map(|value| value.to_string());
    let error = Err(Error::unsupported(Datatype::Decimal, Limit::Exponent));
    assert_eq!(scaled("1", -131_072), Ok(format!("1{}", "0".repeat(131_072))));
    assert_eq!(scaled("10", -131_072), Ok(format!("1{}", "0".repeat(131_073))));
    assert_eq!(scaled("1", -131_073), error);
    // The digits hold the 131,073 zeros themselves.
    let held = format!("1{}", "0".repeat(131_073));
    assert_eq!(scaled(&held, 0), Ok(held.clone()));
    assert_eq!(scaled(&held, 131_074), Ok(String::from("0.1")));
    assert_eq!(scaled(&held, 262_145), Ok(format!("0.{}1", "0".repeat(131_071))));
    assert_eq!(scaled(&held, 262_146), error);
    assert_eq!(scaled("12", 131_073), Ok(format!("0.{}12", "0".repeat(131_071))));
    assert_eq!(scaled("12", 131_074), error);
    for scale in [i64::MIN, i64::MAX, 4_000_000_000, -4_000_000_000] {
        assert_eq!(scaled("1", scale), error, "{scale}");
        assert_eq!(scaled("000", scale), Ok(String::from("0")), "{scale}");
        assert_eq!(scaled("", scale), Ok(String::from("0")), "{scale}");
    }
}

#[test]
fn two_small_numbers_have_the_order_of_their_texts() {
    let magnitudes = [
        0,
        1,
        2,
        9,
        11,
        99,
        101,
        12_345,
        u64::MAX.into(),
        u128::from(u64::MAX) - 1,
        u128::from(u64::MAX) + 2,
        i128::MAX.unsigned_abs(),
        i128::MAX.unsigned_abs() + 1,
        u128::MAX,
    ];
    let mut numbers = Vec::new();
    for magnitude in magnitudes {
        for scale in [0, 1, 2, 17, 18, 19, 20, 38] {
            for is_negative in [false, true] {
                let reference = Reference::new(is_negative, &magnitude.to_string(), scale);
                numbers.push((reference.text().parse::<Decimal>().unwrap(), reference));
            }
        }
    }
    for (left, left_reference) in &numbers {
        for (right, right_reference) in &numbers {
            let order = left_reference.order(right_reference);
            assert_eq!(left.cmp(right), order, "{left} and {right}");
            assert_eq!((left == right, left < right), (order.is_eq(), order.is_lt()), "{left} and {right}");
            if let (Ok(left), Ok(right)) = (Integer::try_from(left.clone()), Integer::try_from(right.clone())) {
                assert_eq!((left.cmp(&right), left < right), (order, order.is_lt()), "{left} and {right}");
            }
        }
    }
}
