//! The regular expressions of the facet `pattern`.

use crate::cost::assert_linear;
use xsd_rs::{
    Datatype,
    definition::{DefinitionErrorKind, Limits},
};

/// Builds a restriction by a pattern, which is a regular expression within the limits.
fn build(pattern: &str) {
    let restriction = Datatype::String.restrict().pattern(pattern).limits(Limits::new().pattern_size(100 << 20));
    if let Some(error) = restriction.build().err() {
        assert!(
            !matches!(error.kind(), DefinitionErrorKind::Pattern | DefinitionErrorKind::Unsupported),
            "{error:?}"
        );
    }
}

/// So many characters in rising order, of which no two are neighbours.
fn characters(count: usize) -> String {
    ('\u{4e00}'..='\u{d7ff}').chain('\u{10000}'..='\u{10ffff}').step_by(2).take(count).collect()
}

/// A character group of about `length` bytes, half of them characters and half of them sets.
fn group(sets: &str, length: usize) -> String {
    format!("{}{}", characters(length / 7), sets.repeat(length / 2 / sets.len()))
}

#[test]
fn compiling_a_class_is_linear() {
    // Joining each set with all characters before it would take the product of the two numbers.
    for sets in [r"\p{IsThai}\p{IsLao}", r"\p{L}\P{Lu}\w\D", r"\S\I\P{IsThai}"] {
        assert_linear(sets, |pattern: &String| build(pattern), |length| format!("[{}]", group(sets, length)));
        assert_linear(
            sets,
            |pattern: &String| build(pattern),
            |length| format!("[^{0}-[^{0}]]", group(sets, length / 2)),
        );
    }
}

#[test]
fn compiling_a_class_in_falling_order_is_linear() {
    // Putting each character before all others would move them every time. Only a build with optimization shows it at this
    // length, because the linear part takes longer in others.
    assert_linear(
        "a class in falling order",
        |pattern: &String| build(pattern),
        |length| format!("[{}]", characters(length).chars().rev().collect::<String>()),
    );
}
