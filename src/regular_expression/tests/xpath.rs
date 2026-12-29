//! The additions of XPath to the language, by XQuery 1.0 and XPath 2.0 Functions and Operators (Second Edition) section
//! 7.6.1.

use crate::regular_expression::{
    dialect::{Flags, Whitespace},
    fault::{Refusal, SyntaxRule},
    parser::MAX_NESTING,
    search::Search,
    tests::{SIZE, fault},
};
use std::{format, string::String, vec::Vec};

/// Compiles an expression. The error is the position and the broken rule of a syntax error.
fn compile(expression: &str, whitespace: Whitespace) -> Result<Search, (usize, SyntaxRule)> {
    let flags = Flags {
        whitespace,
        ..Flags::default()
    };
    Search::new(expression, flags, SIZE, MAX_NESTING).map_err(|refusal| match refusal {
        Refusal::Fault { fault, .. } => (fault.position, fault.rule),
        Refusal::Limit(limit) => panic!("{expression:?}: {limit:?}"),
    })
}

/// The first match in a text, followed by the text that each group has captured.
fn captures(expression: &str, whitespace: Whitespace, text: &str) -> Option<Vec<Option<String>>> {
    let search = compile(expression, whitespace).unwrap_or_else(|fault| panic!("{expression:?}: {fault:?}"));
    let captures = search.captures(&search.haystack(text), 0, &mut 1_000).unwrap()?;
    Some(
        captures
            .into_iter()
            .map(|range| range.map(|range| String::from(text.get(range).unwrap())))
            .collect(),
    )
}

/// Asserts what the first match in a text is.
fn assert_first(expression: &str, text: &str, expected: Option<&str>) {
    let found = captures(expression, Whitespace::Significant, text).map(|groups| groups[0].clone().unwrap());
    assert_eq!(found.as_deref(), expected, "{expression:?} and {text:?}");
}

/// Asserts the position and the broken rule of the syntax error in each text.
fn assert_faults(faults: &[(&str, usize, SyntaxRule)]) {
    for (expression, position, rule) in faults {
        assert_eq!(compile(expression, Whitespace::Significant).unwrap_err(), (*position, *rule), "{expression:?}");
    }
}

#[test]
fn anchors_match_at_the_ends_of_the_text() {
    assert_first("bra", "abracadabra", Some("bra"));
    assert_first("^a.*a$", "abracadabra", Some("abracadabra"));
    assert_first("^bra", "abracadabra", None);
    assert_first("bra$", "abracadabra\n", None);
    assert_first("a^b", "a^b", None);
    assert_first("^*a$+", "ba", Some("a"));
    assert_first(r"\^\$[$^]", "a^$^", Some("^$^"));
    assert_first("Kaum.*krähen", "Kaum hat dies\nder Hahn an zu krähen", None);
    // Without the flag `s` the wildcard excludes only the line feed. In XSD it excludes the carriage return as well.
    assert_first("a.b", "a\rb", Some("a\rb"));
}

#[test]
fn a_lazy_quantifier_takes_the_fewest_repetitions() {
    assert_first("a.*?a", "abracadabra", Some("abra"));
    assert_first("a.*a", "abracadabra", Some("abracadabra"));
    assert_first("A+?", "AAAA", Some("A"));
    assert_first("A??", "AAAA", Some(""));
    assert_first("A{2}?", "AAAA", Some("AA"));
    assert_first("A{2,}?", "AAAA", Some("AA"));
    assert_first("A{1,3}?", "AAAA", Some("A"));
    assert_first("A{1,3}", "AAAA", Some("AAA"));
    assert_faults(&[
        ("a???", 3, SyntaxRule::Quantifier),
        ("a?*", 2, SyntaxRule::Quantifier),
        ("?", 0, SyntaxRule::Quantifier),
    ]);
}

#[test]
fn groups_are_numbered_by_their_opening_parentheses() {
    let groups = |expression, text| captures(expression, Whitespace::Significant, text).unwrap();
    let some = |text: &str| Some(String::from(text));
    assert_eq!(groups("((a)|(b))(c)", "bc"), [some("bc"), some("b"), None, some("b"), some("c")]);
    assert_eq!(groups("^(.*?)d(.*)$", "darted"), [some("darted"), some(""), some("arted")]);
    // A repeated group keeps what its last iteration has captured. Of two branches the first one that matches wins.
    assert_eq!(groups("(a|b)*", "ab"), [some("ab"), some("b")]);
    assert_eq!(groups("(ab)|(a)", "abcd"), [some("ab"), some("ab"), None]);
    assert_faults(&[("(?:a)", 1, SyntaxRule::Group), ("(a", 2, SyntaxRule::Character(')'))]);
}

#[test]
fn a_back_reference_matches_what_its_group_has_captured() {
    assert_first("('|\").*\\1", "say 'it\" is' so", Some("'it\" is'"));
    assert_first(r"(a)|b\1", "b", Some("b"));
    assert_first(r"(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\10", "abcdefghijj", Some("abcdefghijj"));
    // The second digit belongs to the number only when that many groups have been opened.
    assert_first(r"(a)\10", "aa0", Some("aa0"));
    assert_first(r"(a)(b)\2{2}", "abbb", Some("abbb"));
    assert_faults(&[
        (r"\1", 1, SyntaxRule::BackReference),
        (r"(a)\2", 4, SyntaxRule::BackReference),
        (r"(a\1)", 3, SyntaxRule::BackReference),
        (r"((a)\1)", 5, SyntaxRule::BackReference),
        (r"(a)(b)(c)(d)(e)(f)(g)(h)(i)(j\10)", 31, SyntaxRule::BackReference),
        (r"(a)\0", 4, SyntaxRule::Escape),
        (r"(a)[\1]", 5, SyntaxRule::Escape),
    ]);
    // At the largest depth a group can be referred to as well, once it is closed.
    let others = MAX_NESTING - 1;
    assert_first(&format!("{}(a)\\{MAX_NESTING}{}", "(".repeat(others), ")".repeat(others)), "aa", Some("aa"));
}

#[test]
fn whitespace_outside_a_class_can_be_ignored() {
    let is_match = |expression, text| captures(expression, Whitespace::Ignored, text).is_some();
    // The first four are the examples of section 7.6.1.1.
    assert!(is_match("hello world", "helloworld"));
    assert!(!is_match("hello[ ]world", "helloworld"));
    assert!(is_match(r"hello\ sworld", "hello world"));
    assert!(!is_match("hello world", "hello world"));
    assert!(is_match("^ a { 1 0 , 1 1 } \t\n\r $", "aaaaaaaaaa"));
    assert!(is_match(r"^\p{ Is Basic Latin } \ p { L u }$", "aB"));
    assert!(is_match("^[a -]+$", "a -"));
    // After the class it is ignored again.
    assert!(is_match("^[a] b$", "ab"));
    assert!(is_match("^[a-[b]] b$", "ab"));
    assert!(is_match("^(a) \\ 1 $", "aa"));
    assert_eq!(captures("a * ?", Whitespace::Ignored, "aa").unwrap(), [Some(String::new())]);
    let fault = |expression| compile(expression, Whitespace::Ignored).unwrap_err();
    assert_eq!(fault("a ( b"), (5, SyntaxRule::Character(')')));
    assert_eq!(fault("a  * *"), (5, SyntaxRule::Quantifier));
    assert_eq!(fault(r"[\ s]"), (2, SyntaxRule::Escape));
    assert_eq!(fault("a { 2 , 1 } "), (10, SyntaxRule::QuantityOrder));
    assert_eq!(fault("a { 1 2 , 1 1 }"), (14, SyntaxRule::QuantityOrder));
}

#[test]
fn only_xpath_has_an_escape_for_the_dollar_sign() {
    assert_first(r"\$[\$]", "$$", Some("$$"));
    assert_eq!(fault(r"a\$"), (2, SyntaxRule::Escape));
}
