//! The operations through a `Datatype`, and those on a value of any datatype.

use crate::cost::{assert_alike, assert_linear, digits};
use std::hint::black_box;
use xsd_rs::{Datatype, Value};

/// Makes a literal of about this length.
type Literal = fn(usize) -> String;

/// Literals of about any length that have a value, for one datatype of each kind.
const LITERALS: [(Datatype, Literal); 14] = [
    (Datatype::String, |length| "\u{ff21}\t".repeat(length / 4)),
    (Datatype::Token, |length| format!("a{}", " \u{ff21}".repeat(length / 4))),
    (Datatype::Language, |length| format!("a{}", "-b".repeat(length / 2))),
    (Datatype::Name, |length| ":a".repeat(length / 2)),
    (Datatype::NmTokens, |length| format!("a{}", " bcd".repeat(length / 4))),
    (Datatype::AnyUri, |length| "a b".repeat(length / 3)),
    (Datatype::Decimal, |length| format!("+0{}.{}0", digits(length / 2), digits(length / 2))),
    (Datatype::Integer, |length| format!("-{}", digits(length))),
    (Datatype::UnsignedByte, |length| format!("{}7", "0".repeat(length))),
    (Datatype::Double, |length| format!("{}E-5", digits(length))),
    (Datatype::HexBinary, |length| "0fB7".repeat(length / 4)),
    (Datatype::Base64Binary, |length| format!("AQID{}", " AQID".repeat(length / 5))),
    (Datatype::DateTime, |length| format!("2002-10-10T12:00:00.5{}Z", "0".repeat(length))),
    (Datatype::Duration, |length| format!("P{}1M", "0".repeat(length))),
];

#[test]
fn cost_1_every_operation_on_a_literal_is_linear() {
    for (datatype, literal) in LITERALS {
        let assert = |operation: &str, body: &dyn Fn(&str) -> bool| {
            let body = |text: &String| assert!(body(text), "{operation} fails for {datatype}");
            assert_linear(&format!("{operation} for {datatype}"), body, literal);
        };
        assert("validate", &|text| datatype.validate(text).is_ok());
        assert("parse", &|text| datatype.parse(text).is_ok());
        assert("parse_typed", &|text| datatype.parse_typed(text).is_ok());
        assert("canonicalize", &|text| datatype.canonicalize(text).is_ok());
        assert("is_canonical", &|text| datatype.is_canonical(text).is_ok());
        assert("normalize_white_space", &|text| !datatype.normalize_white_space(text).is_empty());
        let refused = |length| format!("{}\u{1}", literal(length));
        assert_linear(
            &format!("a refusal for {datatype}"),
            |text: &String| assert!(datatype.canonicalize(text).is_err()),
            refused,
        );
    }
}

#[test]
fn cost_2_every_operation_on_a_value_is_linear() {
    for (datatype, literal) in LITERALS {
        let pair = |length| [literal(length), literal(length)].map(|text| datatype.parse(&text).unwrap());
        let assert = |operation: &str, body: &dyn Fn(&Value, &Value) -> bool| {
            let body = |[one, other]: &[Value; 2]| assert!(body(one, other), "{operation} fails for {datatype}");
            assert_linear(&format!("{operation} for {datatype}"), body, pair);
        };
        assert("==", &|one, other| one == other);
        assert("<=", &|one, other| one <= other);
        assert("identical", &Value::identical);
        assert("to_string", &|one, _| !one.to_string().is_empty());
        assert("identity_key", &|one, other| one.identity_key() == other.identity_key());
        assert("equality_key", &|one, other| one.equality_key() == other.equality_key());
        assert("contains", &|one, _| datatype.contains(one) == Ok(true));
        assert("canonical", &|one, _| datatype.canonical_text(one).is_ok());
    }
}

#[test]
fn cost_3_the_size_of_a_number_costs_nothing() {
    // Both literals of a pair are read and written in the same way, so only the size of the number differs. Two durations have
    // the same units in their canonical texts, both exponents of 16 digits are too large for the parser of Rust, and both
    // decimals are too large for 128 bits.
    for (datatype, large, small) in [
        (Datatype::DayTimeDuration, "PT9223372036854775807S", "PT0000000000000090061S"),
        (Datatype::YearMonthDuration, "P18446744073709551615M", "P00000000000000000013M"),
        (Datatype::Date, "2147483647-12-31", "1000000000-12-31"),
        (Datatype::Date, "-2147483648-01-01", "-1000000000-01-01"),
        (Datatype::Double, "9E307", "9E001"),
        (Datatype::Double, "9E-9999999999999999", "9E-0000000000070000"),
        (
            Datatype::Decimal,
            "9999999999999999999999999999999999999999",
            "0340282366920938463463374607431768211456",
        ),
    ] {
        assert_alike(&|text| assert!(black_box(datatype).validate(text).is_ok()), large, small);
        assert_alike(&|text| assert!(black_box(datatype).parse(text).is_ok()), large, small);
        assert_alike(&|text| assert!(black_box(datatype).canonicalize(text).is_ok()), large, small);
    }
}
