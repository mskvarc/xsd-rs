//! The searches of XPath, against the standard and a second implementation.

mod reference;

use crate::regular_expression::{
    dialect::{Flags, UnknownFlag},
    parser::MAX_NESTING,
    search::Search,
    tests::SIZE,
};
use std::{format, string::String, vec::Vec};

/// The steps that an assertion has for its back-references by default.
pub(super) const STEPS: u64 = 1_000_000;

/// Compiles an expression with the flags of these letters.
pub(super) fn search(expression: &str, letters: &str) -> Search {
    Search::new(expression, letters.parse().unwrap(), SIZE, MAX_NESTING).unwrap_or_else(|refusal| panic!("{expression:?}: {refusal:?}"))
}

/// All matches in a text, found by one search after the other.
fn matches<'t>(expression: &str, letters: &str, text: &'t str) -> Vec<&'t str> {
    let search = search(expression, letters);
    let haystack = search.haystack(text);
    let mut found = Vec::new();
    let mut from = 0;
    let mut steps = STEPS;
    while let Some(range) = search.find(&haystack, from, &mut steps).unwrap().filter(|_| from <= text.len()) {
        from = if range.is_empty() { range.end + 1 } else { range.end };
        found.push(text.get(range).unwrap());
    }
    assert_eq!(search.is_match(&haystack, &mut steps), Ok(!found.is_empty()), "{expression:?} and {text:?}");
    found
}

/// Asserts for each case whether the expression with the flags matches anywhere in the text.
///
/// An expression without groups is tried a second time in front of a back-reference to an empty group. The addition matches
/// the empty text and makes the backtracking matcher run the expression.
fn assert_matches(cases: &[(&str, &str, &str, bool)]) {
    for (expression, letters, text, expected) in cases {
        let with_reference = (!expression.contains('(')).then(|| format!("({expression})()\\2"));
        for expression in [String::from(*expression)].into_iter().chain(with_reference) {
            assert_eq!(
                !matches(&expression, letters, text).is_empty(),
                *expected,
                "{expression:?}, {letters:?} and {text:?}"
            );
        }
    }
}

#[test]
fn flags_can_stand_in_any_order_and_more_than_once() {
    let read = |letters: &str| letters.parse::<Flags>();
    assert_eq!(read(""), Ok(Flags::default()));
    assert_eq!(read("smix"), read("xximsm"));
    assert_ne!(read("s"), read("m"));
    for (letters, unknown) in [(" ", ' '), ("q", 'q'), ("S", 'S'), ("i,m", ','), ("\u{131}", '\u{131}')] {
        assert_eq!(read(letters), Err(UnknownFlag(unknown)));
    }
}

#[test]
fn the_flags_agree_with_the_examples_of_the_standard() {
    // The poem of section 7.6.2.1, as the string value of its element.
    let poem = "\nKaum hat dies der Hahn gesehen,\nF\u{e4}ngt er auch schon an zu kr\u{e4}hen:\n\u{ab}Kikeriki! Kikikerikih!!\u{bb}\nTak, tak, tak! - da kommen sie.\n";
    assert_matches(&[
        ("Kaum.*kr\u{e4}hen", "", poem, false),
        ("Kaum.*kr\u{e4}hen", "s", poem, true),
        ("^Kaum.*gesehen,$", "m", poem, true),
        ("^Kaum.*gesehen,$", "", poem, false),
        ("kiki", "i", poem, true),
        // The wildcard excludes only the line feed, and a negative group excludes nothing but its members.
        ("a.b", "", "a\rb", true),
        ("a.b", "", "a\nb", false),
        ("a.b", "s", "a\nb", true),
        ("a[^b]b", "", "a\nb", true),
    ]);
}

#[test]
fn a_line_starts_after_each_line_feed_that_does_not_end_the_text() {
    assert_matches(&[
        ("^b", "m", "a\nb", true),
        ("^b", "", "a\nb", false),
        ("a$", "m", "a\nb", true),
        ("a$", "", "a\nb", false),
        ("a$", "", "a\n", false),
        ("a$", "m", "a\n", true),
        // The text ends with a line feed, so no line starts or ends after it.
        ("\n^", "m", "a\n", false),
        ("\n$", "m", "a\n", false),
        ("\n^$", "m", "a\n\n", true),
        ("\n\n^", "m", "a\n\n", false),
        ("\n\n$", "m", "a\n\n", false),
        ("^$", "m", "a\nb\n", false),
        ("^$", "m", "\na", true),
        ("^$", "m", "", true),
        ("^$", "m", "\n", true),
        ("\n$", "m", "\n", false),
        ("a\n^b$", "m", "a\nb\n", true),
        // The character after the line feed is not a word character, or it is outside ASCII.
        ("\n^-", "m", "a\n-", true),
        ("\n^\u{e9}", "m", "a\n\u{e9}", true),
        ("\n^\r$", "m", "a\n\r", true),
        // Only a line feed ends a line.
        ("^b", "m", "a\rb", false),
        ("^b", "m", "a\u{85}b\u{2028}b", false),
        ("a$", "m", "a\r\n", false),
    ]);
    assert_eq!(matches("^.", "m", "ab\ncd\n\u{e9}\n"), ["a", "c", "\u{e9}"]);
    assert_eq!(matches(".$", "m", "ab\ncd\n\u{e9}\n"), ["b", "d", "\u{e9}"]);
}

#[test]
fn a_letter_matches_its_case_variants_and_an_escape_does_not() {
    assert_matches(&[
        ("z", "i", "Z", true),
        ("z", "", "Z", false),
        ("^[A-Z]+$", "i", "abcK\u{212a}", true),
        ("[A-Z]", "", "\u{212a}", false),
        ("^[A-Z-[IO]]$", "i", "b", true),
        ("^[A-Z-[IO]]$", "i", "i", false),
        ("^[A-Z-[IO]]$", "i", "O", false),
        ("[^Q]", "i", "qQ", false),
        ("[^Q]", "i", "r", true),
        // Both characters have the same `fn:upper-case`, although simple case folding keeps them apart.
        ("i", "i", "\u{131}", true),
        ("[a-i]", "i", "\u{131}", true),
        ("\u{131}", "i", "I", true),
        // The capital sharp s has the lower-case form `\u{df}`. `SS` does not match, because it has two characters.
        ("\u{df}", "i", "\u{1e9e}", true),
        ("\u{df}", "i", "SS", false),
        ("\u{130}", "i", "i", false),
        ("\\p{Lu}", "i", "a", false),
        ("\\P{Lu}", "i", "A", false),
        ("^\\p{IsBasicLatin}$", "i", "\u{212a}", false),
        ("[\\p{Lu}b]", "i", "a", false),
        ("[\\p{Lu}b]", "i", "B", true),
        // The examples of the standard for a back-reference.
        ("([md])[aeiou]\\1", "i", "Mum", true),
        ("([md])[aeiou]\\1", "i", "mom", true),
        ("([md])[aeiou]\\1", "i", "Dad", true),
        ("([md])[aeiou]\\1", "i", "DUD", true),
        ("([md])[aeiou]\\1", "i", "Mud", false),
        ("([md])[aeiou]\\1", "", "Mum", false),
        ("^(k+)\\1$", "i", "kKK\u{212a}", true),
        ("^(\u{df})\\1$", "i", "\u{df}\u{1e9e}", true),
        ("^(i)\\1$", "i", "I\u{131}", true),
        ("^(\u{fb05})\\1$", "i", "\u{fb05}\u{fb06}", true),
    ]);
}

#[test]
fn the_first_branch_that_matches_wins() {
    let groups = |expression: &str, letters: &str, text: &str, from: usize| {
        let search = search(expression, letters);
        let captures = search.captures(&search.haystack(text), from, &mut STEPS.clone()).unwrap();
        captures.map(|captures| {
            captures
                .into_iter()
                .map(|range| range.map(|range| (range.start, range.end)))
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(groups("(ab)|(a)", "", "abcd", 0).unwrap(), [Some((0, 2)), Some((0, 2)), None]);
    assert_eq!(groups("(ab)|(a)\\2", "", "aabcd", 0).unwrap(), [Some((0, 2)), None, Some((0, 1))]);
    assert_eq!(groups("(b)", "", "\u{e9}bb", 3).unwrap(), [Some((3, 4)), Some((3, 4))]);
    assert_eq!(groups("(b)\\1", "", "\u{e9}bbb", 3).unwrap(), [Some((3, 5)), Some((3, 4))]);
    assert_eq!(groups("^b", "", "bb", 1), None);
    assert_eq!(groups("^(b)\\1", "", "bbb", 1), None);
    assert_eq!(search("((a)|(b(c)))d", "").groups(), 4);
}
