//! The reach of expressions, against a calculation by hand and against the bytes that the automaton of `regex` really reads.

use crate::regular_expression::{
    compiler::Translation,
    dialect::{Flags, UnknownBlocks},
    parser::{self, MAX_NESTING},
    parts::{Part, Parts},
    search::reach::Reach,
    tests::SIZE,
};
use regex_automata::{Input, MatchKind, hybrid::dfa::DFA};
use std::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

/// Parses an expression of XPath without flags.
fn parts(expression: &str) -> Vec<Part> {
    let mut parts = Parts::new(SIZE, MAX_NESTING);
    parser::parse(expression, Flags::default().into(), UnknownBlocks::MatchEverything, &mut parts).unwrap();
    parts.finish().unwrap().0
}

/// Asserts the reach of each expression.
fn assert_reach(cases: &[(&str, Reach)]) {
    for (expression, reach) in cases {
        assert_eq!(Reach::of(&parts(expression)), *reach, "{expression}");
    }
}

#[test]
fn without_an_unbounded_loop_a_thread_dies_within_the_length_of_the_longest_match() {
    assert_reach(&[
        ("a", Reach::Bytes(1)),
        ("\u{e9}[ab-[b]].", Reach::Bytes(10)),
        ("()^$", Reach::Bytes(0)),
        ("(ab|a){2,3}", Reach::Bytes(6)),
        ("a((a?){2000}b)?", Reach::Bytes(2_002)),
        ("(a{5}){0}b", Reach::Bytes(1)),
        ("((a{4294967295}){0,4294967295}){9}?", Reach::Bytes(usize::MAX)),
    ]);
}

#[test]
fn a_loop_that_every_match_goes_through_counts_with_one_iteration() {
    assert_reach(&[
        ("a.*b", Reach::Bytes(6)),
        ("a.*?b", Reach::Bytes(6)),
        ("a{3,}", Reach::Bytes(3)),
        ("\\s*,\\s*", Reach::Bytes(9)),
        ("(a)(b+)c*?", Reach::Bytes(3)),
        ("a(b*)c", Reach::Bytes(3)),
        ("(a*,){2}", Reach::Bytes(4)),
        // Every iteration is a single character, whatever branch it takes.
        ("(\\s|,)*;", Reach::Bytes(5)),
    ]);
}

#[test]
fn a_trailing_loop_never_reads_past_its_match() {
    assert_reach(&[
        ("(,|;)\\s*", Reach::Bytes(5)),
        ("\\s*(,|;)\\s*", Reach::Bytes(9)),
        ("(, )+", Reach::Bytes(2)),
        ("(a.*)+", Reach::Bytes(5)),
        ("a(b(cd)*e?)?", Reach::Bytes(5)),
        ("a.*|b+", Reach::Bytes(5)),
        // Whatever comes after the loop can match the empty text, and one nullable branch is enough for that.
        ("x(a*(b|c?))?", Reach::Bytes(3)),
        ("x((ab*)+)?", Reach::Bytes(3)),
    ]);
}

#[test]
fn a_thread_in_a_loop_that_a_match_can_bypass_reads_up_to_the_end_of_the_text() {
    for expression in [
        // The match takes another branch, before or after the one with the loop.
        "a.*b|a",
        "a|b.*c",
        "(a|b.*c)d",
        // The match leaves the loop out, or goes through it several times.
        "a(.*b)?",
        "a(.*$)?",
        "(a.*b)+",
        "(a.*b){2,3}",
        // A thread in the middle of an iteration misses what the match finds.
        "x(..)*?c",
        "(ab)+c",
        "(a|bc)*d",
        "((ab)*c)d",
        // Something has to follow the loop, either in the group that can be left out or in the next iteration.
        "y(x*(a?b))?",
        "x((ab*){2})?",
        "(a.*)*c",
        "((ab)*c){2}",
        "((ab)*){2}c",
    ] {
        assert_reach(&[(expression, Reach::RestOfText)]);
    }
}

/// Expressions with delimited loops that a match can bypass, each with the length of its longest match in bytes. An unbounded
/// loop counts with the iterations that it must have, and with at least one.
const DELIMITED: [(&str, usize); 15] = [
    (r#""[^"]*"|'[^']*'"#, 6),
    (r#""([^"]*)"|'([^']*)'"#, 6),
    (r#"("[^"]*"|'[^']*')"#, 6),
    ("&[a-z]+;|<[^<>]*>", 6),
    (r#""a*"|x"#, 3),
    (r#"a="[^"]*"|x='[^']*'"#, 8),
    (r#"(a|x)"[^"]*"|x"#, 7),
    (r#"^"[^"]{3,}"|x"#, 14),
    (r#""[^"]*?"|x"#, 6),
    (r#"x("[^"]*")?"#, 7),
    (r#""[^"]*"\s*|x"#, 10),
    (r#""[^"-[x]]*"|x"#, 6),
    (r#""\s*"|x"#, 6),
    ("\n.*\n|x", 6),
    (r#""[^"]*"|'[^']*'|\([^()]*\)|&[^&]*&"#, 6),
];

#[test]
fn a_match_may_bypass_a_loop_that_does_not_match_the_character_in_front_of_it() {
    assert_reach(&DELIMITED.map(|(expression, bytes)| (expression, Reach::Bytes(bytes))));
}

#[test]
fn a_bypassed_loop_without_a_delimiter_reads_up_to_the_end_of_the_text() {
    for expression in [
        // The loop matches the character in front of it.
        "<[^>]*>|&[a-z]+;",
        "aa*b|x",
        r#"".*"|x"#,
        // The character is only after the loop, or it can be left out, or it is one of several.
        r#"[^"]*"|x"#,
        r#""?[^"]*"|x"#,
        r#"["'][^"']*["']|x"#,
        // The number of characters in front of the delimiter differs from match to match.
        r#"a?"[^"]*"|a"#,
        r#"a*("[^"]*"|')"#,
        r#"(ab|b)"[^"]*"|a"#,
        r#"("[^"]*"|x)"[^"]*""#,
        r#"("[^"]*")+|'"#,
        r#"("[^"]*"){1,2}|'"#,
        r#""[^"]*",[^,]*,|'"#,
        // A match goes through one of two delimited loops, and then through a loop that is mandatory.
        r#"("[^"]*"|'[^']*')x*a"#,
        // The analysis knows neither the characters of a general category nor what is subtracted from a class.
        "&\\p{L}+;|x",
        r#""[^x-["]]*x|'"#,
        // There are five delimited loops, and only four are allowed.
        r#""[^"]*"|'[^']*'|\([^()]*\)|&[^&]*&|,[^,]*,"#,
    ] {
        assert_reach(&[(expression, Reach::RestOfText)]);
    }
}

/// An automaton that reads as many bytes as a search with the crate `regex`.
fn automaton(expression: &str) -> DFA {
    let config = DFA::config().match_kind(MatchKind::LeftmostFirst);
    let pattern = Translation::new(&parts(expression)).to_string();
    DFA::builder().configure(config).build(&pattern).unwrap()
}

/// The number of bytes that the searches for all matches in a text read together, and the number that they pay for with this
/// reach.
fn read_and_paid(automaton: &DFA, text: &str, reach: usize) -> (usize, usize) {
    let mut cache = automaton.create_cache();
    let (mut from, mut read, mut paid) = (0, 0, text.len());
    loop {
        paid += reach.min(text.len() - from);
        let mut state = automaton.start_state_forward(&mut cache, &Input::new(text).range(from..)).unwrap();
        let mut end = None;
        for (index, byte) in text.bytes().enumerate().skip(from) {
            state = automaton.next_state(&mut cache, state, byte).unwrap();
            read += 1;
            // The automaton reports a match one byte after its end.
            if state.is_match() {
                end = Some(index);
            } else if state.is_dead() {
                break;
            }
        }
        if !state.is_dead() && automaton.next_eoi_state(&mut cache, state).unwrap().is_match() {
            end = Some(text.len());
        }
        match end.filter(|end| *end > from) {
            Some(end) => from = end,
            None => return (read, paid),
        }
    }
}

#[test]
fn all_searches_together_read_at_most_twice_what_they_pay_for() {
    let letters = ["a", "b", "."];
    let forms = [
        "X*Y",
        "X*?YZ",
        "X{1,20}Y",
        "X{2,}?Y|Z",
        "Z|X*Y",
        "X(Y*Z)?",
        "(X*Y)?Z",
        "(XY)*Z",
        "Z(XY)*?X",
        "(XY)+",
        "(X|YZ)+",
        "(X*|Y)Z",
        "(X*Y){2}Z",
        "(XY*){1,3}Z",
        "X(Y{9}|Z)*",
        "X.*Y.*Z",
        "(X|Y)*Z",
    ];
    let texts = ["ab", "aac", "acbc", "aaaaaaaaac", "bbca", "abbbbbbbbbbbbbbb"].map(|unit| unit.repeat(300 / unit.len()));
    let mut most_without_reach = 0;
    for number in 0..27 {
        let [x, y, z] = [number / 9, number / 3 % 3, number % 3].map(|digit| letters[digit]);
        for form in forms {
            let expression = form.replace('X', x).replace('Y', y).replace('Z', z);
            let automaton = automaton(&expression);
            for text in &texts {
                match Reach::of(&parts(&expression)) {
                    Reach::Bytes(bytes) => {
                        let (read, paid) = read_and_paid(&automaton, text, bytes);
                        assert!(read <= 2 * paid + 10, "{expression} and {text}: {read} for {paid}");
                    }
                    Reach::RestOfText => {
                        let (read, paid) = read_and_paid(&automaton, text, 0);
                        most_without_reach = most_without_reach.max(read / paid);
                    }
                }
            }
        }
    }
    // The texts are hostile enough for the assertion above, because a search that pays nothing for its reach reads far too
    // much.
    assert!(most_without_reach > 50, "the worst text is read only {most_without_reach} times");
}

#[test]
fn all_searches_together_read_a_text_once_more_for_each_delimited_loop() {
    // Each text repeats a unit, or it is one unit and then characters among which a waiting thread finds no delimiter.
    let characters = ['"', '\'', 'x', '&', '(', 'a'];
    let mut units = vec![String::new()];
    let automata = DELIMITED.map(|(expression, bytes)| (expression, automaton(expression), bytes));
    for _ in 0..3 {
        units = units.iter().flat_map(|unit| characters.map(|character| format!("{unit}{character}"))).collect();
        for ((expression, automaton, bytes), unit) in automata.iter().flat_map(|case| units.iter().map(move |unit| (case, unit))) {
            for text in [unit.repeat(120 / unit.len()), format!("{unit}{}", "xa".repeat(60))] {
                let (read, paid) = read_and_paid(automaton, &text, *bytes);
                assert!(read <= 5 * paid + 10, "{expression} and {text}: {read} for {paid}");
            }
        }
    }
    // Each of the four delimiters starts a thread that waits up to the end of the text, while the searches go on to match
    // `x`.
    let four = automaton(r#"x|"[^"]*"|'[^']*'|\([^()]*\)|&[^&]*&"#);
    let text = format!("\"x'x(x&x{}", "a".repeat(1_000));
    let (read, paid) = read_and_paid(&four, &text, 0);
    assert!((5_000..5_100).contains(&read) && paid < 1_100, "{read} for {paid}");
}

#[test]
fn without_a_delimiter_every_search_reads_the_text_again() {
    for (expression, text, bytes) in [
        ("<[^>]*>|&[a-z]+;", "<&a;".repeat(200), 6),
        (r#""?[^"]*"|x"#, "x".repeat(800), 7),
        (r#"["'][^"]*"|x"#, "'x".repeat(400), 6),
        // Each search starts at another `a`, and its thread enters the loop at the same quotation mark.
        (r#"a{0,99}"[^"]*"|a"#, format!("{}\"{}", "a".repeat(99), "x".repeat(8_000)), 105),
    ] {
        assert_reach(&[(expression, Reach::RestOfText)]);
        // If the reach were only the length of the longest match, the searches would pay for a small part of what they read.
        let (read, paid) = read_and_paid(&automaton(expression), &text, bytes);
        assert!(read > 20 * paid, "{expression}: {read} for {paid}");
    }
}
