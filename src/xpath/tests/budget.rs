//! The exact cost of functions and casts, in bytes and steps.
//!
//! Each test limits the part of the budget that the cost in question uses up first.

use crate::{
    Datatype,
    Value,
    binary::{Base64Binary, HexBinary},
    definition::Limits,
    name::{Notation, QName},
    numeric::Decimal,
    text::XmlString,
    uri::AnyUri,
    xpath::{
        item::Item,
        sequence::Sequence,
        tests::{result_with, values_of},
    },
};
use std::{format, string::String, vec, vec::Vec};

/// The smallest value of one part of the budget with which an expression can be evaluated. `limited` sets that part, and all
/// others are large enough.
pub(super) fn least(limited: fn(Limits, u64) -> Limits, expression: &str, value: &Sequence<'_>) -> u64 {
    let endless = Limits::new().assertion_steps(u64::MAX).assertion_items(u64::MAX).assertion_built_text(u64::MAX);
    let (mut least, mut enough) = (0, 1 << 32);
    while least < enough {
        let middle = u64::midpoint(least, enough);
        if result_with(expression, value.clone(), &limited(endless.clone(), middle)) == "AssertionBudget" {
            least = middle + 1;
        } else {
            enough = middle;
        }
    }
    least
}

/// The number of steps that an expression costs.
fn steps(expression: &str) -> u64 {
    least(Limits::assertion_steps, expression, &Sequence::EMPTY)
}

#[test]
fn an_exact_calculation_with_ten_million_digits_has_a_bounded_cost() {
    let number = "7".repeat(10_000_000).parse::<Decimal>().unwrap();
    let value = Value::from(number);
    let with = |expression: &str, limits: &Limits| result_with(expression, Item::borrowed(&value, Datatype::Integer).into(), limits);
    // Each of these would take minutes, even when the caller allows any number of digits.
    for (limits, exceeded) in [
        (Limits::new(), "AssertionDigits"),
        (Limits::new().assertion_digits(u64::MAX), "AssertionBudget"),
    ] {
        for operator in ["+", "-", "*", "div", "idiv", "mod"] {
            assert_eq!(with(&format!("$value {operator} $value"), &limits), exceeded, "{operator}");
        }
    }
    // Whatever takes no longer than reading the number is allowed.
    for expression in [
        "$value eq $value",
        "round-half-to-even($value, -1) gt $value",
        "xs:double($value) eq xs:double('INF')",
    ] {
        assert_eq!(with(expression, &Limits::new().assertion_built_text(1 << 30)), "(true)", "{expression}");
    }
}

/// Asserts that an expression over a value pays for exactly this many bytes of text before it builds them.
fn assert_text(expression: &str, value: &Value, datatype: Datatype, bytes: u64) {
    let with = |limits: &Limits| result_with(expression, Item::borrowed(value, datatype).into(), limits);
    assert_eq!(with(&Limits::new().assertion_built_text(bytes - 1)), "AssertionBudget", "{expression}");
    assert_eq!(with(&Limits::new().assertion_built_text(bytes)), "(true)", "{expression}");
    // The bytes also cost steps, one for each 64 bytes.
    assert_eq!(with(&Limits::new().assertion_steps(bytes / 64)), "AssertionBudget", "{expression}");
}

#[test]
fn a_long_value_is_paid_for_before_it_is_copied() {
    let digits = 100_000;
    let integer = Value::from("-".chars().chain("7".repeat(digits).chars()).collect::<String>().parse::<Decimal>().unwrap());
    for function in ["abs", "ceiling", "floor", "round", "round-half-to-even", "xs:double", "xs:float"] {
        assert_text(&format!("exists({function}($value))"), &integer, Datatype::Integer, 100_000);
    }
    // The same holds for the text that a decimal is converted through when it is promoted to an `xs:double` or an `xs:float`.
    assert_text("exists($value + 1e0)", &integer, Datatype::Integer, 100_000);
    assert_text("$value lt xs:float('1')", &integer, Datatype::Integer, 100_001);
    let number = Value::from(format!("-{}.5", "7".repeat(digits)).parse::<Decimal>().unwrap());
    for function in ["abs", "ceiling", "floor", "round", "round-half-to-even", "xs:integer"] {
        assert_text(&format!("exists({function}($value))"), &number, Datatype::Decimal, 100_001);
    }
    assert_text("exists(round-half-to-even($value, 0))", &number, Datatype::Decimal, 100_001);
    // The text of a number also has a sign and a point.
    assert_text("exists(string($value))", &number, Datatype::Decimal, 100_003);
    assert_text("exists(xs:token($value))", &number, Datatype::Decimal, 100_003);
    let small = Value::from(format!("0.{}7", "0".repeat(digits)).parse::<Decimal>().unwrap());
    assert_text("exists(string($value))", &small, Datatype::Decimal, 100_003);
    let octets = Value::from(HexBinary::from([7_u8; 1_000].repeat(100)));
    assert_text("exists(string($value))", &octets, Datatype::HexBinary, 200_000);
    assert_text("exists(xs:base64Binary($value))", &octets, Datatype::HexBinary, 100_000);
    let octets = Value::from(Base64Binary::from([7_u8; 1_000].repeat(100)));
    assert_text("exists(string($value))", &octets, Datatype::Base64Binary, 133_336);
    assert_text("exists(xs:hexBinary($value))", &octets, Datatype::Base64Binary, 100_000);
    let name = Value::from(QName::new("http://example.org/", &"a".repeat(digits)).unwrap());
    assert_text("exists(string($value))", &name, Datatype::QName, 100_000);
    let name = Notation::assume_declared(QName::new("http://example.org/", &"a".repeat(digits)).unwrap());
    assert_text("exists(string($value))", &name.into(), Datatype::Notation, 100_000);
    // Without the budget each of these would take 100 MB.
    for function in ["abs", "round", "string"] {
        let expression = format!("count(for $i in 1 to 1000 return {function}($value))");
        let result = result_with(&expression, Item::borrowed(&number, Datatype::Decimal).into(), &Limits::new());
        assert_eq!(result, "AssertionBudget", "{function}");
    }
}

#[test]
fn a_text_is_paid_for_when_it_is_read_and_when_it_is_built() {
    let text = Value::from(XmlString::try_from("a ".repeat(50_000)).unwrap());
    // The text is paid for before its whitespace is processed, so the length is that of the literal.
    for target in ["xs:token", "xs:normalizedString", "xs:anyURI"] {
        assert_text(&format!("exists({target}($value))"), &text, Datatype::String, 100_000);
    }
    let text = Value::from(XmlString::try_from("7".repeat(100_000)).unwrap());
    assert_text("exists(xs:integer($value))", &text, Datatype::String, 100_000);
    assert_text("$value castable as xs:integer", &text, Datatype::String, 100_000);
    // A cast between two string types copies nothing, and a cast from `xs:anyURI` copies the text.
    let without_text = result_with(
        "exists(xs:untypedAtomic($value))",
        Item::borrowed(&text, Datatype::String).into(),
        &Limits::new().assertion_built_text(0),
    );
    assert_eq!(without_text, "(true)");
    let uri = Value::from(AnyUri::try_from("a".repeat(100_000)).unwrap());
    assert_text("exists(xs:untypedAtomic($value))", &uri, Datatype::AnyUri, 100_000);
    assert_text("exists(xs:token($value))", &uri, Datatype::AnyUri, 100_000);
    // Texts of a few characters are paid for too.
    let number = Value::from(Decimal::from(-7));
    assert_text("exists(string($value))", &number, Datatype::Integer, 2);
    assert_text("exists(string($value gt 0))", &number, Datatype::Integer, 5);
    assert_text("exists(string(1.5e0))", &number, Datatype::Integer, 3);
    assert_text("exists(string(implicit-timezone()))", &number, Datatype::Integer, 4);
    assert_text("exists(default-collation())", &number, Datatype::Integer, 58);
}

#[test]
fn a_double_is_paid_for_by_the_digits_of_its_exact_value() {
    let number = Value::from(Decimal::from(-7));
    for (expression, bytes) in [
        // 2^-1074 has 1,074 digits after the point. The sign, the first digit and the point add three characters.
        ("exists(xs:decimal(5e-324))", 1_077),
        ("exists(xs:decimal(1.5e0))", 4),
        // 10^23 is between 2^76 and 2^77, and three bits hold less than one digit.
        ("exists(xs:integer(1e23))", 28),
        ("exists(xs:decimal(0e0))", 3),
        // The quotient is 2^1074, which has 1,075 bits. Three bits are counted as a digit, and the first digit is added.
        ("exists(1e0 idiv 5e-324)", 359),
    ] {
        assert_text(expression, &number, Datatype::Integer, bytes);
    }
}

#[test]
fn an_aggregate_takes_two_steps_for_each_item() {
    let numbers = (0..1_000).map(|number| Value::from(Decimal::from(number))).collect::<Vec<_>>();
    let integer = Datatype::Integer.into();
    let with = |expression: &str, steps: u64| result_with(expression, values_of(&numbers, &integer), &Limits::new().assertion_steps(steps));
    for function in ["sum", "avg", "max", "min"] {
        // The type of every item is checked before the first one is used. The two calls and the variable cost three steps.
        let expression = format!("exists({function}($value))");
        assert_eq!(with(&expression, 2_002), "AssertionBudget", "{function}");
        assert_eq!(with(&expression, 2_003), "(true)", "{function}");
    }
}

#[test]
fn xp_24_each_predicate_takes_a_step() {
    let with_predicates = |count: usize| steps(&format!("5{}", "[1]".repeat(count)));
    // The number costs one step as well.
    assert_eq!(with_predicates(1_000) - with_predicates(10), 2 * 990);
}

#[test]
fn xp_24_a_predicate_that_does_not_use_the_item_is_evaluated_once() {
    let numbers = (0..1_000).map(|number| Value::from(Decimal::from(number))).collect::<Vec<_>>();
    let integer = Datatype::Integer.into();
    let more = |expression: &str| {
        let taken = |items: &[Value]| least(Limits::assertion_steps, expression, &values_of(items, &integer));
        taken(&numbers) - taken(&numbers[..10])
    };
    for once in ["1", "$value[2] + 1", "exists($value)", "last()", "last() - 1", "false()", "$value[last()] - 1"] {
        assert_eq!(more(&format!("empty($value[{once}])")), 0, "{once}");
    }
    assert_eq!(more("empty($value[.])"), 990);
    // An iteration costs one step for the variable, one for the comparison, six for the first operand and four for the second
    // one.
    assert_eq!(more("every $i in 2 to count($value) satisfies $value[$i - 1] lt $value[$i]"), 12 * 990);
}

#[test]
fn xp_24_a_copy_of_a_number_is_paid_for_by_its_digits() {
    let number = "7".repeat(6_400);
    let text = |expression: &str| least(Limits::assertion_built_text, expression, &Sequence::EMPTY);
    for sign in ["-", "+"] {
        assert_eq!(text(&format!("count(for $i in 1 to 3 return {sign}{number})")), 3 * 6_400, "{sign}");
        assert_eq!(text(&format!("count({sign}0.{number})")), 6_400, "{sign}");
        assert_eq!(steps(&format!("count({sign}{number})")) - steps(&format!("count({sign}7)")), 100, "{sign}");
    }
    // The range has a single integer, which is the operand itself.
    assert_eq!(text(&format!("count({number} to {number})")), 0);
}

#[test]
fn xp_24_a_comparison_takes_a_step_for_64_bytes_that_it_reads() {
    let long = "7".repeat(6_400);
    for pattern in [
        "1 < ~",
        "~ > 1",
        "1 = ~",
        "0.~ eq 1",
        "-1 ge ~",
        "count(~ to 1)",
        "xs:QName('ex:a~') eq xs:QName('a')",
        "xs:QName('a') ne xs:QName('ex:a~')",
        "'~' = '~'",
    ] {
        let of_length = |digits: &str| steps(&pattern.replace('~', digits));
        assert_eq!(of_length(&long) - of_length("7"), 100, "{pattern}");
    }
    let notation = |length: usize| {
        let name = QName::new("http://example.org/", &"a".repeat(length)).unwrap();
        let values = [Value::from(Notation::assume_declared(name))];
        least(Limits::assertion_steps, "$value eq $value", &values_of(&values, &Datatype::Notation.into()))
    };
    assert_eq!(notation(6_400) - notation(1), 200);
}

#[test]
fn a_cast_to_a_derived_type_takes_a_step_for_64_digits_that_it_checks() {
    let number = |digits: usize| Value::from("7".repeat(digits).parse::<Decimal>().unwrap());
    for target in ["nonNegativeInteger", "positiveInteger", "nonPositiveInteger", "negativeInteger", "long"] {
        let expression = format!("$value castable as xs:{target}");
        let taken = |value: &Value| least(Limits::assertion_steps, &expression, &Item::borrowed(value, Datatype::Integer).into());
        assert_eq!(taken(&number(6_400)) - taken(&number(1)), 100, "{target}");
    }
}

#[test]
fn each_item_costs_a_step_when_it_is_visited_and_an_item_when_it_is_stored() {
    // The difference in cost between 1,000 items of a value and 10 of them.
    let more = |limited: fn(Limits, u64) -> Limits, expression: &str, atomic: &Value, datatype: Datatype| {
        let items = vec![atomic.clone(); 1_000];
        let simple_type = datatype.into();
        let taken = |items: &[Value]| least(limited, expression, &values_of(items, &simple_type));
        taken(&items) - taken(&items[..10])
    };
    let number = Value::from(Decimal::from(7));
    let uri = Value::from(AnyUri::try_from(String::from("a")).unwrap());
    // `instance of` checks each item, and a general comparison tests each pair until one is related.
    assert_eq!(more(Limits::assertion_steps, "$value instance of xs:integer+", &number, Datatype::Integer), 990);
    assert_eq!(more(Limits::assertion_steps, "$value = -1", &number, Datatype::Integer), 990);
    assert_eq!(more(Limits::assertion_steps, "$value = (1, 2, 3)", &number, Datatype::Integer), 3 * 990);
    // When a range does not contain the number, its two ends are enough to decide the comparison.
    assert_eq!(more(Limits::assertion_steps, "$value = 8 to 10", &number, Datatype::Integer), 2 * 990);
    // A predicate stores the items that it selects, and so does the conversion of an argument to strings.
    assert_eq!(more(Limits::assertion_items, "count($value[. gt 0])", &number, Datatype::Integer), 990);
    assert_eq!(more(Limits::assertion_items, "string-join($value, '') = ''", &uri, Datatype::AnyUri), 990);
}

#[test]
fn a_name_and_a_percent_encoded_character_are_paid_for_to_the_byte() {
    let text = |expression: &str| least(Limits::assertion_built_text, expression, &Sequence::EMPTY);
    // The text `ab:c` consists of the prefix, a colon and the local part.
    assert_eq!(text("exists(string(QName('u', 'ab:c')))") - text("exists(QName('u', 'ab:c'))"), 4);
    // The two bytes of U+00E9 become `%C3%A9`.
    assert_eq!(text("exists(encode-for-uri('\u{e9}'))"), 6);
}

#[test]
fn two_ranges_are_compared_by_the_items_of_the_shorter_one() {
    for expression in ["(1 to 10) = (100 to 1000000)", "(100 to 1000000) = (1 to 10)"] {
        assert!(steps(expression) < 1_000, "{expression}");
    }
}

#[test]
fn a_search_in_a_short_text_costs_steps_too() {
    // Each search costs one step, and one more for each 4 KiB of the 16 KiB that the compiled form may take.
    assert!(steps("every $i in 1 to 100 satisfies matches('a', 'a')") >= 500);
}

#[test]
fn a_comparison_of_octets_takes_a_step_for_64_of_them() {
    for (short, long, datatype) in [
        (
            Value::from(HexBinary::from([7; 64])),
            Value::from(HexBinary::from([7; 6_400])),
            Datatype::HexBinary,
        ),
        (
            Value::from(Base64Binary::from([7; 64])),
            Value::from(Base64Binary::from([7; 6_400])),
            Datatype::Base64Binary,
        ),
    ] {
        let taken = |value: &Value| least(Limits::assertion_steps, "$value eq $value", &Item::borrowed(value, datatype).into());
        assert_eq!(taken(&long) - taken(&short), 99, "{datatype}");
    }
}
