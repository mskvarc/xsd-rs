//! That no text, no value and no number makes an operation panic.
//!
//! A test fails when an operation panics, and the whole run ends when one overflows the stack.

#[cfg(feature = "assertions")]
mod definition;
mod nearly_literals;
mod numbers;

use crate::generator::sequences;
use std::{hint::black_box, thread};
use xsd_rs::{Context, Datatype, TypedValue, Value, facet::FacetKind};

/// Parts of literals of every datatype, the characters that need care, and numbers at and beyond each limit.
const FRAGMENTS: [&str; 48] = [
    "",
    " ",
    "\t",
    "\r\n",
    "\0",
    "\u{1}",
    "\u{fffe}",
    "\u{10ffff}",
    "\u{301}",
    "é",
    "\u{2028}",
    "'",
    "\"",
    "\\",
    "%",
    "%f",
    ":",
    "://",
    "[::1]",
    "#",
    "p:",
    "a",
    "Z",
    "+14:00",
    "-14:01",
    "+",
    "-",
    "--",
    ".",
    "T",
    "P",
    "PT",
    "Y",
    "M",
    "S",
    "E",
    "INF",
    "NaN",
    "0",
    "00",
    "29",
    "24:00:00",
    "2147483648",
    "-2147483649",
    "18446744073709551616",
    "340282366920938463463374607431768211456",
    "99999999999999999999999999999999999999999",
    "=",
];

/// Asks a datatype about a text in every way.
fn ask(datatype: Datatype, text: &str, context: &Context<'_>) -> Option<Value> {
    let answers = [
        datatype.validate(text).err(),
        datatype.parse(text).err(),
        datatype.parse_typed_in(text, context).err(),
        datatype.canonicalize(text).err(),
    ];
    for error in answers.into_iter().flatten() {
        assert!(error.position().is_none_or(|position| text.is_char_boundary(position)), "{text:?} is {error}");
        black_box((
            error.to_string(),
            format!("{error:?} {} {:?}", error.reason(), error.reason()),
            error.is_violation(),
        ));
    }
    black_box(datatype.normalize_white_space(text));
    datatype.parse_in(text, context).ok()
}

/// Asks about a value and about a pair in every way.
fn relate(datatype: Datatype, value: &Value, other: &Value, context: &Context<'_>) {
    black_box((value == other, value.partial_cmp(other), value.identical(other)));
    black_box((value.identity_key().to_string(), value.equality_key().map(|key| key.to_string())));
    black_box((value.to_string(), format!("{value:?}"), format!("{value:>50.3}")));
    black_box((datatype.canonical_text(value).is_ok(), datatype.contains_in(value, context).is_ok()));
    black_box((
        TypedValue::new(datatype, value.clone()).is_ok(),
        TypedValue::new_in(datatype, value.clone(), context).is_ok(),
    ));
}

#[test]
fn cost_8_no_text_makes_an_operation_on_a_literal_panic() {
    let context = Context::new().namespace("p", "http://example.org/").default_namespace("").unparsed_entity("a");
    let mut values = vec![Value::from(0)];
    for text in sequences(&FRAGMENTS, 1, 3_000, 8) {
        black_box((
            Datatype::from_name(&text),
            Datatype::from_iri(&text),
            Datatype::from_expanded_name(&text, &text),
        ));
        for datatype in Datatype::all() {
            let Some(value) = ask(datatype, &text, &context) else { continue };
            // The value before it is often one of another datatype.
            let other = values.last().unwrap();
            relate(datatype, &value, other, &context);
            relate(datatype, other, &value, &context);
            values.push(value);
        }
    }
    assert!(values.len() > 5_000, "only {} values", values.len());
    for datatype in Datatype::all() {
        black_box(FacetKind::all().map(|facet| datatype.facet_usage_iri(facet)));
    }
}

#[test]
fn cost_8_a_long_text_needs_no_deep_stack() {
    let run = || {
        for fragment in FRAGMENTS {
            let text = fragment.repeat(20_000);
            for datatype in Datatype::all() {
                if let Some(value) = ask(datatype, &text, &Context::partial()) {
                    relate(datatype, &value, &value.clone(), &Context::partial());
                }
            }
        }
    };
    thread::Builder::new().stack_size(1 << 20).spawn(run).unwrap().join().unwrap();
}
