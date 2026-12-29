//! Expressions of any size and depth. Each of them compiles, has a syntax error or exceeds a limit.

use crate::{
    error::Limit,
    regular_expression::{
        RegularExpression,
        dialect::UnknownBlocks,
        fault::Refusal,
        parser::MAX_NESTING,
        tests::{SIZE, compiled},
    },
};
use std::{format, string::String, thread};

/// The result of compiling an expression.
#[derive(Debug, PartialEq)]
enum Outcome {
    /// The expression compiles.
    Compiled,
    /// The expression exceeds this limit.
    Beyond(Limit),
    /// The expression has a syntax error at this position.
    Fault(usize),
}

/// Compiles an expression whose compiled form may take `size` bytes.
fn outcome(expression: &str, size: u64) -> Outcome {
    match RegularExpression::new([expression], UnknownBlocks::MatchEverything, size) {
        Ok(_) => Outcome::Compiled,
        Err(Refusal::Limit(limit)) => Outcome::Beyond(limit),
        Err(Refusal::Fault { fault, .. }) => Outcome::Fault(fault.position),
    }
}

/// This many nested groups around `x`, each with two branches, several atoms and a quantifier.
fn groups(depth: usize, quantifier: &str) -> String {
    format!("{}x{}", "(a|b".repeat(depth), format!("c|d){quantifier}").repeat(depth))
}

/// A character class expression with this many nested subtractions.
fn classes(depth: usize) -> String {
    format!("{}[^a]{}", "[^a-".repeat(depth), "]".repeat(depth))
}

/// Asserts the result of compiling a deeply nested expression on a small stack. It has the size of the main thread of a
/// program on Windows, which is the smallest stack that a caller is likely to have.
fn assert_on_small_stack(expression: String, size: u64, expected: &Outcome) {
    let shown = expression.clone();
    let thread = thread::Builder::new().stack_size(1 << 20).spawn(move || outcome(&expression, size)).unwrap();
    assert_eq!(&thread.join().unwrap(), expected, "{shown}");
}

#[test]
fn the_deepest_expression_fits_the_stack_of_a_thread() {
    // The compiler of the crate `regex` recurses to the deepest level before it checks any size. These two quantifiers take
    // more of the stack for each level than any other. They also double what they repeat, so the result is too large.
    for quantifier in ["{2,}", "{2,3}"] {
        let expression = groups(MAX_NESTING, quantifier).replace('x', r"[^\w\s]{2,}");
        assert_on_small_stack(expression, 1 << 16, &Outcome::Beyond(Limit::PatternSize));
        assert_on_small_stack(groups(MAX_NESTING, quantifier), 1 << 16, &Outcome::Beyond(Limit::PatternSize));
    }
    for quantifier in ["", "?", "*", "+", "{1,}"] {
        // The levels of groups and of classes add up, however they are divided.
        for depth in 0..=MAX_NESTING {
            let expression = |classes_in_it| groups(depth, quantifier).replace('x', &format!("{}*", classes(classes_in_it)));
            assert_on_small_stack(expression(MAX_NESTING - depth), SIZE, &Outcome::Compiled);
            assert_on_small_stack(expression(MAX_NESTING - depth + 1), SIZE, &Outcome::Beyond(Limit::Nesting));
        }
    }
    for depth in [300, 100_000] {
        assert_on_small_stack(groups(depth, "*"), SIZE, &Outcome::Beyond(Limit::Nesting));
        assert_on_small_stack(classes(depth), SIZE, &Outcome::Beyond(Limit::Nesting));
    }
}

#[test]
fn the_deepest_expression_can_be_one_of_several_branches() {
    // The `|` between two patterns is one more level for the crate `regex`, but not for a caller.
    let deepest = groups(MAX_NESTING, "*").replace('x', r"[^\w\s]*");
    let compiled = RegularExpression::new([&*deepest, "x|y"], UnknownBlocks::MatchEverything, SIZE).unwrap().0;
    assert!(compiled.matches("x") && compiled.matches("") && !compiled.matches("z"));
}

#[test]
fn a_syntax_error_is_reported_even_after_a_limit_is_exceeded() {
    assert_eq!(outcome(&"(".repeat(100_000), SIZE), Outcome::Fault(100_000));
    assert_eq!(outcome(&"[a-".repeat(100_000), SIZE), Outcome::Fault(300_000));
    assert_eq!(outcome(&format!("{})", groups(300, "")), SIZE), Outcome::Fault(groups(300, "").len()));
    assert_eq!(outcome("a{99999999999}?*", SIZE), Outcome::Fault(14));
    assert_eq!(outcome(&format!("{}]", "a".repeat(500_000)), SIZE), Outcome::Fault(500_000));
}

#[test]
fn cost_5_a_compiled_expression_has_a_largest_size() {
    let too_large = Outcome::Beyond(Limit::PatternSize);
    // These expressions are short, and what they compile to is too large. The ones after them are long themselves.
    for expression in ["a{100000000}", "((a{1000}){1000}){1000}", "(a?){4294967295}", r"\w{4000}"] {
        assert_eq!(outcome(expression, SIZE), too_large, "{expression}");
    }
    for part in ["a", "é", "[a-c]", r"\w", r"\p{IsGreek}", "()", "|", "(a|b)?", "a{0}", "[a-[b]]"] {
        assert_eq!(outcome(&part.repeat(800_000), SIZE), too_large, "{part}");
    }
    assert_eq!(outcome(&format!("[{}]", "a-c".repeat(500_000)), SIZE), too_large);
    // The compiled form of this expression would fit, because it is any character 3,000 times. But the syntax tree takes
    // several times the limit.
    assert_eq!(outcome(&r"[\w\W]".repeat(3_000), SIZE), too_large);
    // A long expression leaves less memory for the compiled form. So two halves that each fit can be too large together. The
    // compiled form of a character takes half the memory on 32 bits, and with these two lengths the same holds there.
    let (text, repeated) = ("a".repeat(270_000), "b{480000}");
    assert_eq!((outcome(&text, SIZE), outcome(repeated, SIZE)), (Outcome::Compiled, Outcome::Compiled));
    assert_eq!(outcome(&format!("{text}{repeated}"), SIZE), too_large);
    // The name of an unknown block is kept for the caller, so its length counts as well.
    assert_eq!(outcome(&format!(r"\p{{Is{}}}", "A".repeat(100_000_000)), SIZE), too_large);
    // The caller can lower and raise the limit.
    assert_eq!(outcome("[a-z]{100}", SIZE), Outcome::Compiled);
    assert_eq!(outcome("[a-z]{100}", 1_000), too_large);
    assert_eq!(outcome(r"\w{400}", 2 * SIZE), Outcome::Compiled);
    assert_eq!(outcome("a", 0), too_large);
}

#[test]
fn rx_19_too_many_repetitions_exceed_a_limit_and_are_not_a_syntax_error() {
    let digits = "9".repeat(100_000);
    for expression in [
        "a{4294967296}",
        "a{0,4294967296}",
        "a{99999999999999999999,}",
        &format!("a{{{digits}}}"),
        &format!("a{{1,{digits}}}"),
    ] {
        assert_eq!(outcome(expression, u64::MAX), Outcome::Beyond(Limit::PatternSize));
    }
    // An atom that matches only the empty text costs nothing, however often it is repeated.
    assert_eq!(outcome("(){4294967295}(a{0}){0,4294967295}", SIZE), Outcome::Compiled);
    assert_eq!(outcome(&format!("a{{{}2}}", "0".repeat(100_000)), SIZE), Outcome::Compiled);
}

#[test]
fn cost_5_a_text_is_read_once_whatever_the_expression_repeats() {
    // A backtracking matcher would try far too many alternatives ever to finish with these expressions.
    let text = "a".repeat(100_000);
    for expression in ["(a*)*b", "(a|a)*b", "(a|aa)+b", "(a?){50}(a*)*b", "(.*a){20}b"] {
        let expression = compiled(expression);
        assert!(!expression.matches(&text));
        assert!(expression.matches(&format!("{text}b")));
    }
}
