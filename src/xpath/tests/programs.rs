//! The tests that calculate with small integers, compared with the evaluator.

use crate::{
    Context,
    Datatype,
    SimpleType,
    Value,
    definition::Limits,
    value::assessed::Assessed,
    xpath::{clock::Clock, dynamic_context::DynamicContext, failure::Failure, sequence::Sequence, tests::read_within},
};
use std::{format, vec::Vec};

/// The answers of the program and of the evaluator for a value with these items.
fn answers(test: &str, items: &[Value], simple_type: &SimpleType, limits: &Limits) -> (Option<bool>, Result<bool, Failure>) {
    let expression = read_within(test, limits).unwrap();
    let context = DynamicContext {
        variables: &[Sequence::of_value(Assessed::new(items, simple_type, None))],
        limits,
        clock: &Clock::new(&Context::new()),
    };
    (expression.holds_at_once(items, limits), expression.holds(context))
}

/// The integers of at most 18 digits that the tests ask about, among them those next to the border.
const SHORT: [&str; 12] = [
    "0",
    "1",
    "-1",
    "2",
    "3",
    "7",
    "-8",
    "100",
    "100000000000000000",
    "-100000000000000000",
    "999999999999999999",
    "-999999999999999999",
];

/// Integers of 19 digits and more.
const LONG: [&str; 6] = [
    "1000000000000000000",
    "-1000000000000000000",
    "9223372036854775807",
    "-9223372036854775808",
    "9223372036854775808",
    "340282366920938463463374607431768211456",
];

/// Asserts that a program agrees with the evaluator for every integer, and that a test of `$value` leaves the long ones to it. Returns
/// how many of the short ones the program answers.
fn agreements(test: &str) -> usize {
    let integer = SimpleType::from(Datatype::Integer);
    let known = SHORT.iter().chain(&LONG).filter(|literal| {
        let value = [integer.parse(literal).unwrap()];
        let (program, evaluator) = answers(test, &value, &integer, &Limits::new());
        if let Some(program) = program {
            assert!(SHORT.contains(literal) || !test.contains("$value"), "{test} for {literal}");
            assert_eq!(evaluator.ok(), Some(program), "{test} for {literal}");
        }
        program.is_some() && SHORT.contains(literal)
    });
    known.count()
}

#[test]
fn a_program_has_the_answer_of_the_evaluator() {
    let numbers = &[
        "$value",
        "2",
        "0",
        "-3",
        "- $value",
        "$value mod 2",
        "$value idiv 3",
        "$value * 7 - 1",
        "2 + $value * 3",
        "(5 - $value) mod -4",
    ];
    let relations = ["=", "!=", "<", "<=", ">", ">=", "eq", "ne", "lt", "le", "gt", "ge"];
    let comparisons = numbers
        .iter()
        .flat_map(|left| {
            relations
                .iter()
                .flat_map(move |relation| numbers.iter().map(move |right| format!("{left} {relation} {right}")))
        })
        .collect::<Vec<_>>();
    assert!(comparisons.iter().all(|test| agreements(test) == SHORT.len()));
    // Every seventh comparison stands beside another one.
    for (first, second) in comparisons.iter().step_by(7).zip(comparisons.iter().rev().step_by(11)) {
        for test in [
            format!("{first} and {second}"),
            format!("{first} or {second}"),
            format!("not({first}) and ({second} or $value)"),
            format!("not({first} or not({second}))"),
        ] {
            assert!(agreements(&test) == SHORT.len(), "{test}");
        }
    }
}

#[test]
fn a_test_that_fails_is_left_to_the_evaluator() {
    // A division by zero fails for each value, and only behind an operand that does not decide.
    assert_eq!(agreements("$value idiv 0 = 1"), 0);
    assert_eq!(agreements("$value mod ($value - $value) = 1"), 0);
    assert_eq!(agreements("$value != 100 or $value idiv 0 = 1"), 0);
}

#[test]
fn the_number_of_digits_decides_and_not_the_size() {
    // Nine times a number of 18 digits fits 64 bits for each of them, and ten times one does not for some, so none is asked.
    assert_eq!(agreements("$value * 9 ne 1"), SHORT.len());
    assert_eq!(agreements("$value * 10 ne 1"), 0);
    assert_eq!(agreements("$value * $value ge 0"), 0);
    assert_eq!(agreements("- $value ne 1"), SHORT.len());
    assert_eq!(agreements("$value ne 999999999999999999"), SHORT.len());
    assert_eq!(agreements("$value ne 1000000000000000000"), 0);
}

#[test]
fn anything_but_small_integers_is_left_to_the_evaluator() {
    for test in [
        "$value div 2 = 1",
        "$value = 1.5",
        "$value = 1e0",
        "$value = '1'",
        "$value = (1, 2)",
        "$value = 1 to 9",
        "abs($value) = 1",
        "if ($value) then true() else false()",
        "some $a in $value, $b in $value satisfies $a = $b",
        "some $a in (1, 2) satisfies $a = $value",
        "every $a in $value satisfies $value = 1",
        "$value instance of xs:integer",
        "exists($value)",
        "string-length(string($value)) = 1",
        "string-length($value) = 1",
        "(((((((($value + (1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + 1)))))))))))))))) = 1",
    ] {
        assert_eq!(agreements(test), 0, "{test}");
    }
    let many = (0..40).map(|number| format!("$value != {number}")).collect::<Vec<_>>().join(" and ");
    assert_eq!(agreements(&many), 0);
}

#[test]
fn every_item_of_a_list_is_asked_until_one_decides() {
    let list = SimpleType::list_of(Datatype::Integer).unwrap();
    for test in [
        "every $i in $value satisfies $i gt 0",
        "some $i in $value satisfies $i mod 2 = 0",
        "every $i in $value satisfies not($i = 3) and $i < 100",
        "some $i in $value satisfies $i idiv ($i - 3) = 4",
    ] {
        for literal in [
            "",
            "1",
            "0",
            "1 2 3",
            "4 5",
            "3 4",
            "4 3",
            "1 1 1 -1",
            "99999999999999999999 1",
            "1 99999999999999999999",
        ] {
            let value = list.parse(literal).unwrap();
            let (program, evaluator) = answers(test, value.items(), &list, &Limits::new());
            if let Some(program) = program {
                assert_eq!(evaluator.ok(), Some(program), "{test} for {literal:?}");
            }
            let is_long = literal.contains("99999999999999999999");
            assert!(program.is_some() || is_long || test.contains("idiv"), "{test} for {literal:?}");
        }
    }
    // A list is no single integer, unless it has one item.
    for (literal, expected) in [("5", Some(true)), ("5 5", None), ("", None)] {
        let value = list.parse(literal).unwrap();
        assert_eq!(answers("$value eq 5", value.items(), &list, &Limits::new()).0, expected, "{literal:?}");
    }
}

#[test]
fn the_length_of_a_string_counts_characters() {
    let string = SimpleType::from(Datatype::String);
    for text in ["", "a", "é", "a\u{1F600}b", &"x".repeat(1000)] {
        let value = [string.parse(text).unwrap()];
        for test in ["string-length($value) le 2", "string-length($value) mod 2 = 1", "not(string-length($value))"] {
            let (program, evaluator) = answers(test, &value, &string, &Limits::new());
            assert_eq!(program, evaluator.ok(), "{test} for {text:?}");
            assert!(program.is_some());
        }
        assert_eq!(answers("$value = 1", &value, &string, &Limits::new()).0, None);
    }
    let uri = SimpleType::from(Datatype::AnyUri);
    assert_eq!(answers("string-length($value) = 1", &[uri.parse("a").unwrap()], &uri, &Limits::new()).0, None);
}

#[test]
fn an_answer_that_the_budget_might_forbid_is_left_to_the_evaluator() {
    let list = SimpleType::list_of(Datatype::Integer).unwrap();
    let string = SimpleType::from(Datatype::String);
    let numbers = list.parse("7 ".repeat(100).trim_end()).unwrap();
    let text = string.parse(&"x".repeat(10_000)).unwrap();
    for (test, value, simple_type) in [
        ("every $i in $value satisfies - $i * 2 + 1 lt 0 and not($i = 3)", &numbers, &list),
        ("string-length($value) = 10000", &text, &string),
    ] {
        let mut has_answer = false;
        for limit in (0..13).map(|power| 1_u64 << power).flat_map(|power| [power, power + power / 2]) {
            for limits in [
                Limits::new().assertion_steps(limit),
                Limits::new().assertion_built_text(limit),
                Limits::new().assertion_digits(limit),
            ] {
                let (program, evaluator) = answers(test, value.items(), simple_type, &limits);
                if let Some(program) = program {
                    has_answer = true;
                    assert_eq!(evaluator.ok(), Some(program), "{test} with {limits:?}");
                }
            }
        }
        assert!(has_answer, "{test}");
    }
}

#[test]
fn signs_around_a_number_count_as_steps() {
    let integer = SimpleType::from(Datatype::Integer);
    let value = integer.parse("1").unwrap();
    for sign in ["+(", "-("] {
        let test = format!("{}$value{} != 0", sign.repeat(60), ")".repeat(60));
        for steps in 1..200 {
            let (program, evaluator) = answers(&test, value.items(), &integer, &Limits::new().assertion_steps(steps));
            assert!(program.is_none() || evaluator.ok() == program, "{steps} steps for {test}");
        }
    }
}
