//! A pattern against the crate `regex`, which searches for the same expression.

use crate::{
    draw::Draw,
    failure::Failure,
    literals::{literals, number::digits},
    row::Row,
    section::{Column, Section},
};
use regex::Regex;
use std::error::Error;
use xsd_rs::Datatype;

/// The search with `regex`.
const BARE: &str = "`regex`";
/// The check of the base type.
const BASE: &str = "`string`, `validate`";
/// The check of the definition.
const PATTERN: &str = "`validate`";

/// The capital letters of ASCII.
const CAPITALS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// The small letters of ASCII and the digits.
const SMALL: &str = "abcdefghijklmnopqrstuvwxyz0123456789";

/// A pattern, and what makes a literal that it matches.
type Matched = (&'static str, fn(&mut Draw) -> String);

/// Patterns that mean the same in XSD and in `regex`, each with its literals.
const PATTERNS: [Matched; 3] = [
    ("[A-Z]{2}[0-9]{3}[A-Z]{2}", |draw| {
        draw.text(CAPITALS, 2) + &digits(draw, 3) + &draw.text(CAPITALS, 2)
    }),
    (r"\d{4}-\d{2}-\d{2}", |draw| {
        format!("{}-{}-{}", digits(draw, 4), digits(draw, 2), digits(draw, 2))
    }),
    ("[a-z0-9]+(-[a-z0-9]+)*", |draw| {
        format!("{}-{}-{}", draw.text(SMALL, 6), draw.text(SMALL, 4), draw.text(SMALL, 8))
    }),
];

/// The table of the patterns.
pub(crate) fn section() -> Result<Section, Box<dyn Error>> {
    let mut rows = Vec::new();
    for (pattern, literal) in PATTERNS {
        let input = format!("`{pattern}`");
        let texts = move || literals(pattern, literal);
        // A pattern of XSD matches the whole literal, and `regex` finds a match anywhere without the two anchors.
        let bare = Regex::new(&format!(r"\A(?:{pattern})\z"))?;
        let defined = Datatype::String.restrict().pattern(pattern).build()?;
        rows.push(Row::new(BARE, input.clone(), texts, move |text| {
            bare.is_match(text).then_some(()).ok_or(Failure::Refused(String::new()))
        }));
        rows.push(Row::new(BASE, input.clone(), texts, |text| Datatype::String.validate(text)));
        rows.push(Row::new(PATTERN, input, texts, move |text| defined.validate(text)));
    }
    Ok(Section {
        title: "Patterns",
        input: "Pattern",
        columns: vec![Column::Cost(BARE), Column::Cost(BASE), Column::Cost(PATTERN), Column::Ratio(PATTERN, BARE)],
        rows,
    })
}
