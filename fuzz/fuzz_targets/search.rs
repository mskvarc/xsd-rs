//! `fn:matches`, `fn:replace` and `fn:tokenize` with any expression, flags and text.
#![no_main]

use libfuzzer_sys::fuzz_target;
use xsd_rs::{
    Datatype,
    definition::{Assertion, Limits},
};

/// Whether the test is true for `value` as `$value`, or `None` when it is beyond a limit or not an expression of XPath.
fn is_true(test: &str, value: &str) -> Option<bool> {
    let limits = Limits::new()
        .assertion_steps(100_000)
        .assertion_backtracking_steps(100_000)
        .pattern_size(1 << 18);
    let datatype = Datatype::String.restrict().assertion(Assertion::new(test)).limits(limits).build().ok()?;
    match datatype.validate(value) {
        Ok(()) => Some(true),
        Err(error) => error.is_violation().then_some(false),
    }
}

/// The text as a string literal of XPath.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// Whether a digit stands behind a backslash, as in every reference to a group.
fn has_reference(expression: &str) -> bool {
    expression.as_bytes().windows(2).any(|pair| matches!(pair, [b'\\', b'0'..=b'9']))
}

fuzz_target!(|input: (&str, u8, &str, &str)| {
    let (expression, flags, replacement, text) = input;
    if [expression, text].iter().any(|text| Datatype::String.validate(text).is_err()) {
        return;
    }
    let flags = ["s", "m", "i", "x"].into_iter().enumerate().filter(|(bit, _)| flags & (1 << bit) != 0);
    let (flags, pattern) = (flags.map(|(_, flag)| flag).collect::<String>(), quoted(expression));
    // Any replacement ends in a value or an error.
    let _ = is_true(&format!("replace($value, {pattern}, {}, '{flags}') eq ''", quoted(replacement)), text);

    // The expression means the same in a string literal, which is read once, and in a value. A carriage return is the exception.
    // It becomes a line feed in an expression of XPath (XPath 2.0 section A.2.3.1), and it stays in a value.
    if ![expression, text].iter().any(|text| text.contains('\r')) {
        let of_literal = is_true(&format!("matches($value, {pattern}, '{flags}')"), text);
        let of_value = is_true(&format!("matches({}, $value, '{flags}')", quoted(text)), expression);
        assert!(
            of_literal.is_none() || of_value.is_none() || of_literal == of_value,
            "{expression:?} in {text:?}"
        );
    }

    // The functions refuse an expression that matches the empty text, and an error makes this test false too.
    if is_true(&format!("not(matches('', {pattern}, '{flags}'))"), text) != Some(true) {
        return;
    }
    let mut laws = vec![
        format!("replace($value, {pattern}, '$0', '{flags}') eq $value"),
        format!("string-join(tokenize($value, {pattern}, '{flags}'), '|') eq replace($value, {pattern}, '|', '{flags}')"),
        format!("matches($value, {pattern}, '{flags}') eq (count(tokenize($value, {pattern}, '{flags}')) gt 1)"),
    ];
    if !has_reference(expression) {
        // A reference to an empty group changes nothing, but another engine searches for the expression.
        let referring = quoted(&format!("()({expression})\\1"));
        laws.push(format!(
            "replace($value, {pattern}, '|', '{flags}') eq replace($value, {referring}, '|', '{flags}')"
        ));
    }
    for law in laws {
        assert_ne!(is_true(&law, text), Some(false), "{law} for {text:?}");
    }
});
