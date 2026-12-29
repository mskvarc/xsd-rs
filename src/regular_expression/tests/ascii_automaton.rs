//! Which expressions get an automaton for the texts of ASCII, and what it answers.

use crate::regular_expression::{
    RegularExpression,
    ascii_automaton::LONGEST,
    dialect::UnknownBlocks,
    tests::{SIZE, compiled, matches},
};
use std::{format, string::String, vec::Vec};

/// The answer of the automaton of an expression. `None` when it has none for this text.
fn answer(expression: &str, text: &str) -> Option<bool> {
    let compiled = compiled(expression);
    let _checked = matches(&compiled, text);
    compiled.compiled.answers(text).0
}

#[test]
fn a_short_expression_is_answered_for_every_text_of_ascii() {
    for (expression, matched, refused) in [
        ("[A-Z]{2}[0-9]{3}", "AB123", "AB12x"),
        (r"\d{4}-\d{2}-\d{2}", "2002-10-10", "2002-10-1"),
        ("a|ab|abc", "abc", "abcd"),
        ("(a?){9}", "aaaaaaaaa", "aaaaaaaaaa"),
        ("", "", "a"),
        (".*", "any text", "two\nlines"),
        ("[^a]", "b", "a"),
        (r"[\i-[:]][\c-[:]]*", "name-1", "xs:name"),
        ("(a|b)*a(a|b){3}", "babaabb", "bbbbbbb"),
        ("aé|b", "b", "a"),
        ("[é-ü]?x", "x", "e"),
    ] {
        assert_eq!(answer(expression, matched), Some(true), "{expression} and {matched}");
        assert_eq!(answer(expression, refused), Some(false), "{expression} and {refused}");
    }
}

#[test]
fn a_text_with_another_character_is_left_to_regex() {
    for (expression, text, expected) in [
        ("aé", "aé", true),
        ("aé", "bé", false),
        (r"\d+", "12٣", true),
        (".*", "aé", true),
        ("[a-z]*", "aé", false),
        ("(ab)*é", "ababé", true),
        ("(ab)*é", "abbbé", false),
        ("x", "yé", false),
    ] {
        assert_eq!(answer(expression, text), None, "{expression} and {text}");
        assert_eq!(matches(&compiled(expression), text), expected, "{expression} and {text}");
    }
}

#[test]
fn a_long_text_is_left_to_regex() {
    for expression in ["a*b?", ".*", "(a|b)*"] {
        for length in [LONGEST - 1, LONGEST, LONGEST + 1, 100] {
            let matched = "a".repeat(length);
            let refused = format!("{}\n", "a".repeat(length - 1));
            let is_known = length <= LONGEST;
            assert_eq!(answer(expression, &matched), is_known.then_some(true), "{expression} and {length}");
            assert_eq!(answer(expression, &refused), is_known.then_some(false), "{expression} and {length}");
        }
    }
}

#[test]
fn a_large_expression_has_no_automaton() {
    let long = "a?".repeat(130);
    for expression in [r"\p{L}+", r"\w*", r"\W", r"[\p{Lu}a]", "[a-z]{1,1000}", "(a|b)*a(a|b){20}", "a{100000}", &long] {
        assert_eq!(answer(expression, "a"), None, "{expression}");
    }
    // The table would be a large part of what a low limit allows.
    for (size, expected) in [(SIZE, Some(true)), (64 << 10, Some(true)), (16 << 10, None)] {
        let (low, _) = RegularExpression::new(["a+"], UnknownBlocks::MatchEverything, size).unwrap();
        assert_eq!(low.compiled.answers("aa").0, expected, "{size}");
        assert!(low.matches("aa"));
    }
}

#[test]
fn every_short_text_has_the_answer_of_regex() {
    let texts = (0..=5_u32).flat_map(|length| {
        (0..4_usize.pow(length)).map(move |number| {
            (0..length)
                .map(|place| ['a', 'b', '1', 'é'][number / 4_usize.pow(place) % 4])
                .collect::<String>()
        })
    });
    let texts = texts.collect::<Vec<_>>();
    for expression in [
        "(a|ab)(b|1)*",
        "[^b]*",
        "a{2,}b?",
        "(a*b)*",
        "(é|a1)*",
        "a.?b.?1?",
        r"\d*[ab]{1,3}\D?",
        "((a|b)(b|1))*a?",
    ] {
        let compiled = compiled(expression);
        let count = texts.iter().filter(|text| matches(&compiled, text)).count();
        assert!(count > 0 && count < texts.len(), "{expression} matches {count}");
        let known = texts.iter().filter(|text| compiled.compiled.answers(text).0.is_some()).count();
        assert_eq!(known, texts.iter().filter(|text| text.is_ascii()).count(), "{expression}");
    }
}
