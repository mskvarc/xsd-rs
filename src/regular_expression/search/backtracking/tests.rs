//! The backtracking matcher, against the standard, a count of its steps by hand and the limits.

use crate::{
    error::Limit,
    regular_expression::{
        dialect::Flags,
        fault::Refusal,
        parser::MAX_NESTING,
        search::{
            Search,
            tests::{STEPS, search},
        },
        tests::{SIZE, compiled},
    },
};
use std::{format, string::String, thread, time::Instant, vec, vec::Vec};

/// The first match in a text and what its groups have captured, each as a start and an end in bytes.
fn captures(expression: &str, letters: &str, text: &str) -> Option<Vec<Option<(usize, usize)>>> {
    let search = search(expression, letters);
    let captures = search.captures(&search.haystack(text), 0, &mut STEPS.clone()).unwrap()?;
    Some(captures.into_iter().map(|range| range.map(|range| (range.start, range.end))).collect())
}

/// Whether an expression matches anywhere in a text, and how many of `steps` steps the search takes.
fn outcome(expression: &str, text: &str, steps: u64) -> (Result<bool, Limit>, u64) {
    let search = search(expression, "");
    let mut left = steps;
    let is_match = search.is_match(&search.haystack(text), &mut left);
    (is_match, steps - left)
}

#[test]
fn every_instruction_and_every_character_takes_a_step() {
    for (expression, text, is_match, steps) in [
        // To set up the whole match and the group takes 2 steps. The first start position takes four instructions and one
        // character of the back-reference. At each of the two others the second instruction fails.
        ("(a)\\1", "ab", false, 2 + 5 + 2 * 2),
        // The run takes both letters and finds no third one. Then the matcher backtracks, and the run gives one letter back.
        ("(a*)\\1", "aa", true, 2 + (1 + 3 + 1 + 2) + (1 + 2)),
        // Each iteration takes one step for the loop and one for the back-reference. One more step leaves the loop.
        ("()\\1{3}", "", true, 3 + 2 + 1 + 3 * 2 + 1),
        // The third of three branches matches, after two splits.
        ("()\\1(b|c|a)", "a", true, 3 + 3 + 1 + (1 + 1) + (1 + 1) + 1 + 1),
        // An anchored expression is only tried at the start of the text.
        ("^(a)\\1", "bbbbbbbb", false, 2 + 3),
    ] {
        assert_eq!(outcome(expression, text, STEPS), (Ok(is_match), steps), "{expression}");
        assert_eq!(outcome(expression, text, steps), (Ok(is_match), steps), "{expression}");
        assert_eq!(outcome(expression, text, steps - 1).0, Err(Limit::AssertionBudget), "{expression}");
    }
}

#[test]
fn a_mandatory_iteration_can_match_the_empty_text() {
    for (expression, letters, text, expected) in [
        // Two iterations match the start of the text, and the third one matches the letter.
        ("(a|^){3}b\\1", "", "aba", [Some((0, 3)), Some((0, 1))]),
        ("(a|^){3,}b\\1", "", "aba", [Some((0, 3)), Some((0, 1))]),
        // The iterations match a letter, the end of the line and the line feed.
        ("(\n|b|$){3,}c\\1", "m", "b\nc\n", [Some((0, 4)), Some((1, 2))]),
        ("(|a){2}\\1", "", "aa", [Some((0, 0)), Some((0, 0))]),
        ("(|a){2}\\1$", "", "aa", [Some((0, 2)), Some((0, 1))]),
    ] {
        assert_eq!(captures(expression, letters, text).as_deref(), Some(expected.as_slice()), "{expression:?}");
    }
}

#[test]
fn an_unbounded_loop_ends_after_an_empty_iteration() {
    for (expression, text, expected) in [
        // The last iteration of the group captures the empty text, so the back-reference stands for the empty text.
        ("b(a|$)+\\1", "ba", [Some((0, 2)), Some((2, 2))]),
        ("(a*)*b\\1", "aab", [Some((0, 3)), Some((2, 2))]),
        ("(a*)+?b\\1", "aabaa", [Some((0, 5)), Some((0, 2))]),
        ("(a|b|)*?c\\1", "abcb", [Some((0, 4)), Some((1, 2))]),
        // A bounded loop continues after an empty iteration, and here the last iteration is empty too.
        ("(a|){2,5}b\\1", "ab", [Some((0, 2)), Some((1, 1))]),
        ("(a|){0}b\\1", "ab", [Some((1, 2)), None]),
    ] {
        assert_eq!(captures(expression, "", text).as_deref(), Some(expected.as_slice()), "{expression:?}");
    }
}

#[test]
fn backtracking_restores_the_groups() {
    for (expression, text, expected) in [
        // The first branch captures its group before it fails.
        ("(a)b\\1|a(b)\\2", "abb", vec![Some((0, 3)), None, Some((1, 2))]),
        // The second and the third iteration match before the rest fails. After that the group holds what the first one
        // captured.
        ("(a|b)+bb\\1", "abba", vec![Some((0, 4)), Some((0, 1))]),
        // The attempt at the start position before the match captures the group.
        ("(a)c|b\\1", "ab", vec![Some((1, 2)), None]),
    ] {
        assert_eq!(captures(expression, "", text), Some(expected), "{expression:?}");
    }
}

#[test]
fn two_characters_are_the_same_when_they_are_case_variants_of_each_other() {
    for (first, second, is_same) in [
        ('k', '\u{212a}', true),
        ('\u{3b8}', '\u{3d1}', true),
        ('\u{3b8}', '\u{3f4}', true),
        ('\u{398}', '\u{3d1}', true),
        ('\u{398}', '\u{3f4}', true),
        ('\u{df}', '\u{1e9e}', true),
        // The two characters of the first pair are not case-variants of each other, although both are variants of U+03B8.
        ('\u{3d1}', '\u{3f4}', false),
        ('a', 'b', false),
    ] {
        for text in [String::from_iter([first, second]), String::from_iter([second, first])] {
            assert_eq!(captures("^(.)\\1$", "i", &text).is_some(), is_same, "{text:?}");
            assert_eq!(captures("^(.)\\1$", "", &text), None, "{text:?}");
        }
    }
}

#[test]
fn a_class_has_the_same_characters_with_and_without_a_back_reference() {
    let near = |character: char| (0..3).filter_map(move |more| char::from_u32(u32::from(character).checked_add(more)?.checked_sub(1)?));
    let characters = ('\0'..=char::MAX)
        .step_by(997)
        .chain(['\0', '\n', '\r', ' ', '-', 'A', 'Z', 'a', 'z', '\u{3b1}', '\u{d7ff}', '\u{e000}', '\u{10ffff}']);
    let characters = characters.flat_map(near).collect::<Vec<_>>();
    for class in [
        "a",
        "\\s",
        "\\S",
        "\\i",
        "\\C",
        "\\d",
        "\\w",
        "\\W",
        "\\p{Lu}",
        "\\P{L}",
        "\\p{IsGreek}",
        "\\p{IsHighSurrogates}",
        "\\P{IsHighSurrogates}",
        "[a]",
        "[^a]",
        "[a-z-[aeiou]]",
        "[\\w-[^A-Z\\p{Nd}-[M-Z]]]",
        "[^\\p{Cn}\\p{Co}]",
    ] {
        let (alone, repeated) = (compiled(class), search(&format!("^{class}()\\1$"), ""));
        for character in &characters {
            let text = String::from(*character);
            let is_match = repeated.is_match(&repeated.haystack(&text), &mut STEPS.clone());
            assert_eq!(is_match, Ok(alone.matches(&text)), "{class} and {character:?}");
        }
    }
}

#[test]
fn an_expression_of_any_depth_and_size_takes_little_of_the_stack() {
    let outcome = |expression: String| {
        let compile = move || {
            let search = Search::new(&expression, Flags::default(), SIZE, MAX_NESTING)?;
            Ok(search.is_match(&search.haystack("aabdd"), &mut STEPS.clone())?)
        };
        thread::Builder::new().stack_size(192 << 10).spawn(compile).unwrap().join().unwrap()
    };
    // Nested groups, each with two branches and a quantifier, around a back-reference.
    let groups = |depth: usize, quantifier: &str| format!("(a){}\\1{}", "(a|b".repeat(depth), format!("c|d){quantifier}").repeat(depth));
    let classes = |depth: usize| format!("(a)\\1{}[^a]{}", "[^a-".repeat(depth), "]".repeat(depth));
    for quantifier in ["", "?", "*", "+?", "{2,3}", "{4294967295}"] {
        assert!(
            matches!(outcome(groups(MAX_NESTING, quantifier)), Ok(_) | Err(Refusal::Limit(Limit::AssertionBudget))),
            "{quantifier}"
        );
        assert_eq!(
            outcome(groups(MAX_NESTING + 1, quantifier)),
            Err(Refusal::Limit(Limit::Nesting)),
            "{quantifier}"
        );
    }
    assert_eq!(outcome(classes(MAX_NESTING)), Ok(true));
    assert_eq!(outcome(classes(MAX_NESTING + 1)), Err(Refusal::Limit(Limit::Nesting)));
    assert_eq!(outcome(format!("(a)\\1{}", "(b?|c)*".repeat(15_000))), Ok(true));
}

#[test]
fn the_size_of_a_program_follows_the_length_of_the_expression() {
    let outcome = |expression: &str, size: u64| Search::new(expression, Flags::default(), size, MAX_NESTING).map(|_| ());
    // The number of repetitions does not change the size.
    assert_eq!(outcome("((((a{1000000}){1000000}){1000000}){1000000})\\1", 4 << 10), Ok(()));
    let long = format!("(a)\\1{}", "b".repeat(300));
    assert_eq!(outcome(&long, 16 << 10), Err(Refusal::Limit(Limit::PatternSize)));
    assert_eq!(outcome(&long, 64 << 10), Ok(()));
    // A class takes memory for its ranges, and a class that occurs twice is stored once.
    assert_eq!(outcome("(\\w)\\1", 8 << 10), Err(Refusal::Limit(Limit::PatternSize)));
    assert_eq!(outcome("(\\w)\\1", 16 << 10), Ok(()));
    assert_eq!(outcome("(\\w\\w)\\1", 16 << 10), Ok(()));
}

#[test]
fn cost_6_every_search_ends_when_its_steps_run_out() {
    let time = |expression: &str, text: &str| {
        let start = Instant::now();
        assert_eq!(outcome(expression, text, STEPS), (Err(Limit::AssertionBudget), STEPS), "{expression}");
        start.elapsed()
    };
    let (letters, pairs) = ("a".repeat(20_000), "ab".repeat(2_000));
    let start_of = |length| letters.get(..length).unwrap();
    for (expression, text) in [
        // Nested loops over the empty text, with a million iterations and more.
        ("()((\\1{1000}){1000}){10}", "a"),
        ("()((\\1{1000}){1000}){100}", "a"),
        ("((((){1000}){1000}){100})\\1", "a"),
        ("()(\\1{1000}){10000}", "a"),
        ("()\\1{4294967295}", ""),
        // Loops without a back-reference that are tried again at each start position.
        ("()\\1(a?){20000}c", start_of(200)),
        ("()\\1[ab]*a[ab]{500}c", &pairs),
        // Exponentially many alternatives, and texts that are read again for each of their characters.
        ("(a*)*\\1b", start_of(200)),
        ("(a|aa)+\\1b", start_of(200)),
        ("(a*)(a*)(a*)(a*)\\1\\2\\3\\4b", start_of(2_000)),
        ("(.*)\\1b", start_of(20_000)),
        ("(z?)(a(.*b)?\\1)*c", start_of(20_000)),
        ("(x)?(a.*b|a\\1)*c", start_of(20_000)),
    ] {
        // A step takes a bounded time, so as many steps take about as long for every expression as for the shortest loop. What
        // else the computer does can hold up a search, so a slow one has four more tries.
        let is_bounded = |_| time(expression, text) < 20 * time("()\\1{4294967295}", "");
        assert!((0..5).any(is_bounded), "{expression}");
    }
}

#[test]
fn cost_6_an_ordinary_search_takes_a_few_steps_for_each_character() {
    let sentence = "the quick brown fox jumps over a lazy dog. ";
    let steps = |expression: &str, length: usize| {
        let (is_match, steps) = outcome(expression, sentence.repeat(length.div_ceil(sentence.len())).get(..length).unwrap(), 100 * STEPS);
        assert_eq!(is_match, Ok(false), "{expression}");
        steps
    };
    for (expression, most) in [("(q)\\1", 3), ("(\\p{L})\\1", 5), ("(\\w+)\\s+\\1", 14)] {
        let (short, long) = (steps(expression, 12_500), steps(expression, 100_000));
        assert!(long <= most * 100_000, "{expression}: {long}");
        assert!((7 * short..=9 * short).contains(&long), "{expression}: {short} and {long}");
    }
}
