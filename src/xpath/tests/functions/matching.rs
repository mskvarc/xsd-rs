//! The functions that match regular expressions (XQuery 1.0 and XPath 2.0 Functions and Operators section 7.6).

use crate::{
    regular_expression::dialect::Flags,
    xpath::{
        functions::TABLES,
        tests::{assert_results, read, result},
    },
};
use std::format;

#[test]
fn xp_35_a_regular_expression_matches_anywhere_in_a_text() {
    assert_results(&[
        ("matches('abracadabra', 'bra')", "(true)"),
        ("matches('abracadabra', '^a.*a$')", "(true)"),
        ("matches('abracadabra', '^bra')", "(false)"),
        ("matches((), ''), matches((), 'a')", "(true, false)"),
        ("matches('helloworld', 'hello world', 'x')", "(true)"),
        ("matches('helloworld', 'hello[ ]world', 'x')", "(false)"),
        ("matches('hello world', 'hello\\ sworld', 'x')", "(true)"),
        ("matches('hello world', 'hello world', 'x')", "(false)"),
        ("matches('Mum', '([md])[aeiou]\\1', 'i')", "(true)"),
        // Both characters are case-variants of a third one, but not of each other.
        ("matches('\u{3d1}\u{3f4}', '^(.)\\1$', 'i')", "(false)"),
        ("matches('\u{1e9e}\u{1df95}', '^(.)\\1$', 'i')", "(false)"),
        ("replace('\u{3d1}\u{3f4}\u{3b8}', '(.)\\1', '-', 'i')", "(\"\u{3d1}-\")"),
        ("matches('a', 'a', 'p')", "FORX0001"),
        ("matches('a', '(')", "FORX0002"),
        ("matches('a', '\\1')", "FORX0002"),
        ("matches('a', 'a{1000000000}')", "PatternSize"),
        ("matches('a', ())", "XPTY0004"),
        ("matches(1, 'a')", "XPTY0004"),
        // A call that is not evaluated raises no error.
        ("if (true()) then 1 else matches('a', '(')", "(1)"),
    ]);
}

#[test]
fn xp_35_every_match_is_replaced() {
    assert_results(&[
        ("replace('abracadabra', 'bra', '*')", "(\"a*cada*\")"),
        ("replace('abracadabra', 'a.*a', '*')", "(\"*\")"),
        ("replace('abracadabra', 'a.*?a', '*')", "(\"*c*bra\")"),
        ("replace('abracadabra', 'a', '')", "(\"brcdbr\")"),
        ("replace('abracadabra', 'a(.)', 'a$1$1')", "(\"abbraccaddabbra\")"),
        ("replace('abracadabra', '.*?', '$1')", "FORX0003"),
        ("replace('AAAA', 'A+', 'b'), replace('AAAA', 'A+?', 'b')", "(\"b\", \"bbbb\")"),
        ("replace('darted', '^(.*?)d(.*)$', '$1c$2')", "(\"carted\")"),
        ("replace('abcd', '(ab)|(a)', '[1=$1][2=$2]')", "(\"[1=ab][2=]cd\")"),
        ("replace('abc', 'x', 'y'), replace((), 'x', 'y')", "(\"abc\", \"\")"),
        ("replace('\u{e9}\u{10000}b\u{e9}', 'b', '\u{e8}')", "(\"\u{e9}\u{10000}\u{e8}\u{e9}\")"),
        ("replace('aabbcd', '(.)\\1', '<$1>')", "(\"<a><b>cd\")"),
        ("replace('a B', 'b', 'c', 'i')", "(\"a c\")"),
        // The last iteration only matches the empty text when the expression has a back-reference.
        ("replace('ba', '(b*)*a', '[$1]')", "(\"[b]\")"),
        ("replace('ba', '(b*)*a()\\2', '[$1]')", "(\"[]\")"),
        // The line feed at the end does not start another line, so nothing is found there.
        (
            "replace(codepoints-to-string((97, 10)), concat(codepoints-to-string(10), '^'), 'x', 'm') eq codepoints-to-string((97, 10))",
            "(true)",
        ),
    ]);
}

#[test]
fn xp_35_a_variable_of_a_replacement_takes_as_many_digits_as_there_are_groups() {
    let groups = |count: usize| "(a)".repeat(count);
    let replaced = |count: usize, replacement: &str| result(&format!("replace('{}', '{}', '{replacement}')", "a".repeat(count), groups(count)));
    // The example of section 7.6.3 has five groups.
    assert_eq!(replaced(5, "$23"), "(\"a3\")");
    assert_eq!(replaced(12, "$12"), "(\"a\")");
    assert_eq!(replaced(12, "$123"), "(\"a3\")");
    assert_eq!(replaced(1, "$0-$9-$10-$01"), "(\"a--a0-a\")");
    // A number up to 9 without a group stands for the empty text, even after a zero.
    assert_eq!(replaced(1, "-$09-$010-"), "(\"--a0-\")");
    assert_eq!(replaced(1, "$00000000000000000000000000000000000000001"), "(\"a\")");
    assert_eq!(replaced(1, "$19999999999999999999999999"), "(\"a9999999999999999999999999\")");
    assert_eq!(replaced(1, "\\$1\\\\"), "(\"$1\\\\\")");
    for replacement in ["$", "$a", "a$ 1", "\\", "\\a", "\\\\\\", "\\1", "$$1", "$\u{661}"] {
        assert_eq!(replaced(1, replacement), "FORX0004", "{replacement}");
    }
    // This is an error even when nothing is replaced.
    assert_eq!(result("replace('b', 'a', '$')"), "FORX0004");
}

#[test]
fn xp_35_a_text_is_split_at_every_match() {
    assert_results(&[
        (
            "tokenize('The cat sat on the mat', '\\s+')",
            "(\"The\", \"cat\", \"sat\", \"on\", \"the\", \"mat\")",
        ),
        ("tokenize('1, 15, 24, 50', ',\\s*')", "(\"1\", \"15\", \"24\", \"50\")"),
        ("tokenize('1,15,,24,50,', ',')", "(\"1\", \"15\", \"\", \"24\", \"50\", \"\")"),
        ("tokenize('abba', '.?')", "FORX0003"),
        (
            "tokenize('Some unparsed <br> HTML <BR> text', '\\s*<br>\\s*', 'i')",
            "(\"Some unparsed\", \"HTML\", \"text\")",
        ),
        ("tokenize('abracadabra', '(ab)|(a)')", "(\"\", \"r\", \"c\", \"d\", \"r\", \"\")"),
        ("tokenize('', 'a'), tokenize((), 'a')", "()"),
        ("tokenize('', '')", "FORX0003"),
        ("tokenize('abcd', 'x')", "(\"abcd\")"),
        ("tokenize('abbcdde', '(.)\\1')", "(\"a\", \"c\", \"e\")"),
    ]);
}

#[test]
fn every_function_with_a_regular_expression_names_the_positions_of_its_arguments() {
    for call in [
        "matches('b', 'a+')",
        "matches('b', 'a+', 'i')",
        "tokenize('b', 'a+')",
        "tokenize('b', 'a+', 'i')",
        "replace('b', 'a+', 'c')",
        "replace('b', 'a+', 'c', 'i')",
    ] {
        let flags = if call.contains("'i'") { "i" } else { "" }.parse::<Flags>().unwrap();
        assert!(read(call).unwrap().patterns.find("a+", flags).is_some(), "{call}");
    }
    assert_eq!(TABLES.iter().copied().flatten().filter(|function| function.pattern.is_some()).count(), 6);
}

#[test]
fn a_regular_expression_in_a_string_literal_is_compiled_with_the_expression() {
    let prepared = |expression: &str| read(expression).unwrap().patterns.len();
    assert_eq!(prepared("matches($value, 'a') or matches($value, 'b', 'i')"), 2);
    assert_eq!(prepared("matches($value, 'a') or matches($value, 'a')"), 1);
    assert_eq!(prepared("matches($value, 'a') or matches($value, 'a', 'i')"), 2);
    assert_eq!(prepared("replace($value, 'a', 'b'), tokenize($value, 'c'), replace($value, 'd', 'e', 'f')"), 2);
    // These are only compiled during the evaluation, or they have a syntax error.
    assert_eq!(
        prepared("matches($value, concat('a', 'b')), matches('a', $value), matches('a', 'b', string(1))"),
        0
    );
    assert_eq!(prepared("matches($value, '('), matches($value, 'a', 'p')"), 0);
    // After one that is too large no other one is compiled in advance.
    assert_eq!(prepared("matches($value, 'a{1000000000}') or matches($value, 'a')"), 0);
    assert_eq!(result("matches('a', 'a') or matches('a', 'a{1000000000}')"), "(true)");
}
