//! Definitions with any text in every place that takes one.

use crate::{
    agreement::assert_agreement,
    any_definition::Definitions,
    any_input::FRAGMENTS,
    generator::{Random, sequences},
};
use std::{hint::black_box, thread};
use xsd_rs::{
    Context,
    Datatype,
    SimpleType,
    definition::{Assertion, DefinitionError, Limits},
};

/// Parts of regular expressions.
const PATTERN_FRAGMENTS: [&str; 34] = [
    "(",
    ")",
    "[",
    "]",
    "[^",
    "-[",
    "{",
    "}",
    ",",
    "{2,1}",
    "{0,}",
    "{99999999999999999999}",
    "*",
    "+",
    "?",
    "|",
    "-",
    "\\",
    "\\p{L}",
    "\\P{IsBasicLatin}",
    "\\p{IsNope}",
    "\\p{",
    "\\i",
    "\\c",
    "\\d",
    "\\w",
    "\\1",
    "^",
    "$",
    ".",
    "a",
    "\u{10ffff}",
    "\0",
    "a-z",
];

/// Parts of the expressions of XPath, among them calls that read a text as an expression, a date or a number.
const TEST_FRAGMENTS: [&str; 60] = [
    "$value",
    "$x",
    "1",
    "1e999999999",
    "0.1",
    "-",
    "+",
    " div ",
    " idiv ",
    " mod ",
    "*",
    "(",
    ")",
    "[",
    "]",
    ",",
    "'",
    "''",
    "\"",
    "(:",
    ":)",
    "'a'",
    "'\u{10ffff}'",
    " = ",
    " eq ",
    " lt ",
    " is ",
    " to ",
    "1 to 99999999999",
    "for $x in ",
    " return ",
    "if (",
    ") then ",
    " else ",
    "some $x in ",
    " satisfies ",
    " cast as ",
    " castable as ",
    " instance of ",
    " treat as ",
    "xs:integer",
    "xs:date('",
    "xs:QName('p:a')",
    "item()",
    "?",
    "empty(",
    "count(",
    "matches($value, '",
    "replace(",
    "tokenize(",
    "(a*)*\\1",
    "string(",
    "codepoints-to-string(",
    "substring(",
    "round-half-to-even(",
    "sum(",
    "/",
    "::",
    "@",
    ".",
];

/// Expressions that can stand in themselves, as what comes before the inner one and what comes behind it.
const NESTED: [(&str, &str); 13] = [
    ("(", ")"),
    ("(", ")*"),
    ("(a|", ")"),
    ("[a-[", "]]"),
    ("not(", ")"),
    ("1 + (", ")"),
    ("-(", ")"),
    ("(1, ", ")"),
    ("1[", "]"),
    ("if (1) then ", " else 1"),
    ("if (", ") then 1 else 1"),
    ("for $x in 1 return ", ""),
    ("some $x in 1 satisfies ", ""),
];

/// Limits that end a test soon.
fn limits() -> Limits {
    Limits::new()
        .assertion_steps(2_000)
        .assertion_items(2_000)
        .assertion_built_text(1 << 16)
        .assertion_backtracking_steps(2_000)
        .pattern_size(1 << 16)
}

/// Writes the error, whose place is one between two characters of the text.
fn report(definition: Result<SimpleType, DefinitionError>, text: &str) -> Option<SimpleType> {
    let error = match definition {
        Ok(definition) => return Some(definition),
        Err(error) => error,
    };
    assert!(error.position().is_none_or(|position| text.is_char_boundary(position)), "{text:?} is {error}");
    black_box((error.to_string(), format!("{error:?}"), error.is_violation(), error.code().is_some()));
    None
}

/// Defines a datatype with the text as its pattern and one with the text as its test, and asks both about literals.
/// Returns how many of the two exist.
fn define(text: &str, literals: &[&str]) -> usize {
    let assertion = Assertion::new(text).namespace("xs", "http://www.w3.org/2001/XMLSchema");
    let definitions = [
        Datatype::String.restrict().pattern(text).limits(limits()).build(),
        Datatype::Decimal.restrict().assertion(assertion).limits(limits()).build(),
    ];
    let definitions = definitions.into_iter().filter_map(|definition| report(definition, text)).collect::<Vec<_>>();
    for definition in &definitions {
        for literal in literals.iter().copied().chain([text]) {
            black_box((definition.parse(literal).is_ok(), definition.canonicalize(literal).is_ok()));
        }
    }
    definitions.len()
}

#[test]
fn cost_8_no_expression_makes_a_definition_panic() {
    for (fragments, least) in [(&PATTERN_FRAGMENTS[..], 1_000), (&TEST_FRAGMENTS[..], 100)] {
        let texts = sequences(fragments, 2, 6_000, 9);
        let defined = texts.iter().map(|text| define(text, &["1", "-0.50", "a"])).sum::<usize>();
        assert!(defined > least && defined < 2 * texts.len(), "{defined} definitions from {} texts", texts.len());
    }
}

#[test]
fn cost_8_a_long_expression_needs_no_deep_stack() {
    let run = || {
        for fragment in PATTERN_FRAGMENTS
            .into_iter()
            .chain(TEST_FRAGMENTS)
            .chain(["not(", "1 + (", "-(", "((a", "[a-[", "(a|", "1, ("])
        {
            for tail in ["", "1", "a"] {
                black_box(define(&format!("{}{tail}", fragment.repeat(5_000)), &["1"]));
            }
        }
    };
    thread::Builder::new().stack_size(1 << 20).spawn(run).unwrap().join().unwrap();
}

/// An expression that stops too early is refused before a tree of it exists, so each of these is complete.
#[test]
fn cost_8_an_expression_of_many_levels_needs_no_deep_stack() {
    let run = || {
        let mut defined = 0;
        for (before, behind) in NESTED {
            for depth in [1, 20, 200, 5_000] {
                defined += define(&format!("{}1{}", before.repeat(depth), behind.repeat(depth)), &["1"]);
            }
        }
        defined
    };
    let defined = thread::Builder::new().stack_size(1 << 20).spawn(run).unwrap().join().unwrap();
    assert!(defined > 2 * NESTED.len(), "only {defined} definitions");
}

#[test]
fn cost_8_no_text_makes_a_definition_of_several_levels_panic() {
    let texts = sequences(&FRAGMENTS, 1, 400, 4);
    let texts = texts.iter().map(String::as_str).collect::<Vec<_>>();
    let patterns = sequences(&PATTERN_FRAGMENTS, 1, 400, 4);
    let patterns = patterns.iter().map(String::as_str).collect::<Vec<_>>();
    let context = Context::new().namespace("p", "http://example.org/").unparsed_entity("a");
    let mut random = Random::new(0x2545_f491_4f6c_dd1d);
    let mut values = 0;
    for _ in 0..2_000 {
        let mut definitions = Definitions {
            choose: &mut |bound| random.below(bound),
            literals: &texts,
            patterns: &patterns,
        };
        let definition = definitions.datatype(3);
        let mut text = || texts[random.below(texts.len())];
        black_box(report(definition.named(text(), text()), "").map(|named| (named.to_string(), format!("{named:?}"))));
        for _ in 0..10 {
            values += usize::from(assert_agreement(&definition, text(), &context).is_some());
        }
    }
    assert!(values > 1_000, "only {values} values");
}
