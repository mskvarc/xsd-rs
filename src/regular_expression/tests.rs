//! The two languages, against the standards, a second implementation and the limits.

mod ascii_automaton;
mod language;
mod limits;
mod reference;
mod unicode;
mod vectors;
#[cfg(feature = "assertions")]
mod xpath;

use crate::regular_expression::{
    RegularExpression,
    dialect::UnknownBlocks,
    fault::{Refusal, SyntaxRule},
};
use std::{
    env,
    io::{Write, stderr},
    path::PathBuf,
    string::ToString,
};

/// The default limit for the size of a pattern, which `Limits::new` gives.
pub(super) const SIZE: u64 = 17 << 20;

/// The directory of a source of tests, or `None` with a message when `XSD_CORPUS` is not set.
pub(crate) fn source(name: &str) -> Option<PathBuf> {
    let corpus = env::var_os("XSD_CORPUS");
    if corpus.is_none() {
        writeln!(stderr(), "XSD_CORPUS is not set, so {name} is not read").unwrap();
    }
    Some(PathBuf::from(corpus?).join(name))
}

/// Compiles an expression of XSD that has to be valid.
pub(super) fn compiled(expression: &str) -> RegularExpression {
    RegularExpression::new([expression], UnknownBlocks::MatchEverything, SIZE)
        .unwrap_or_else(|refusal| panic!("{expression:?}: {refusal:?}"))
        .0
}

/// Whether an expression matches a text. Both forms of the expression are asked, and the automaton has to have the answer of the
/// crate `regex` whenever it has one.
fn matches(expression: &RegularExpression, text: &str) -> bool {
    let (of_ascii, of_every_text) = expression.compiled.answers(text);
    assert!(of_ascii.is_none_or(|answer| answer == of_every_text), "{expression:?} and {text:?}");
    assert_eq!(expression.matches(text), of_every_text);
    of_every_text
}

/// The position and the broken rule of the syntax error in a text that is not a regular expression of XSD.
fn fault(expression: &str) -> (usize, SyntaxRule) {
    match RegularExpression::new([expression], UnknownBlocks::MatchEverything, SIZE) {
        Err(Refusal::Fault { fault, .. }) => (fault.position, fault.rule),
        other => panic!("{expression:?}: {other:?}"),
    }
}

/// Asserts that an expression matches all texts of `matched` and none of `refused`.
fn assert_matches(expression: &str, matched: &[&str], refused: &[&str]) {
    let compiled = compiled(expression);
    for (texts, expected) in [(matched, true), (refused, false)] {
        for text in texts {
            assert_eq!(matches(&compiled, text), expected, "{expression:?} and {text:?}");
        }
    }
}

#[test]
fn every_rule_has_a_clause_of_its_own() {
    let rules = [
        SyntaxRule::Character(')'),
        SyntaxRule::Quantifier,
        SyntaxRule::Group,
        SyntaxRule::Quantity,
        SyntaxRule::QuantityOrder,
        SyntaxRule::Parenthesis,
        SyntaxRule::Metacharacter,
        SyntaxRule::Escape,
        SyntaxRule::Property,
        SyntaxRule::EmptyGroup,
        SyntaxRule::Range,
        SyntaxRule::RangeOrder,
        SyntaxRule::XmlCharacter,
        SyntaxRule::BackReference,
    ];
    let mut clauses = rules.map(|rule| rule.to_string()).to_vec();
    clauses.sort();
    clauses.dedup();
    assert_eq!(clauses.len(), rules.len());
    assert!(clauses.iter().all(|clause| !clause.is_empty()));
}
