//! Reads the vectors about expressions, and the rulings on those whose source is wrong.
//!
//! This file is included by more than one crate, so it names only `std`, `serde_json` and `toml`.

use serde_json::Value;
use std::{borrow::ToOwned, collections::BTreeMap, format, string::String, vec::Vec};
use toml::Table;

/// An expression with everything that its value depends on.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Subject {
    /// The expression.
    pub(crate) expression: String,
    /// The variables that it uses, each with an expression for its value.
    pub(crate) variables: BTreeMap<String, String>,
    /// The implicit time zone as it stands in a literal, or `None` for UTC.
    pub(crate) timezone: Option<String>,
    /// The base URI.
    pub(crate) base_uri: Option<String>,
}

/// The outcome of evaluating an expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// These items, each as the name of a datatype and a literal. The name `number` stands for any numeric datatype, and
    /// `text` for any datatype of texts.
    Items(Vec<(String, String)>),
    /// An error with one of these codes, or with any code of the standard if there is none. A ruling can also name a limit.
    Error(Vec<String>),
}

/// An expression with its outcome by some tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ExpressionVector {
    /// The expression.
    pub(crate) subject: Subject,
    /// The outcome of its evaluation.
    pub(crate) outcome: Outcome,
    /// The tests that say so, each with its source.
    pub(crate) tests: Vec<String>,
}

/// The texts of an array.
fn texts(value: &Value) -> Option<Vec<String>> {
    value.as_array()?.iter().map(text).collect()
}

/// A JSON string as an owned text.
fn text(value: &Value) -> Option<String> {
    Some(value.as_str()?.to_owned())
}

/// The datatype and the literal of an item.
fn item(value: &Value) -> Option<(String, String)> {
    <[String; 2]>::try_from(texts(value)?).ok().map(<(String, String)>::from)
}

impl Subject {
    /// Reads the keys about the expression and what is around it.
    fn from_json(value: &Value) -> Option<Self> {
        let optional = |key| value.get(key).map_or(Some(None), |value| text(value).map(Some));
        let variables = match value.get("variables") {
            Some(given) => {
                let variables = given.as_object()?.iter();
                variables.map(|(name, value)| Some((name.clone(), text(value)?))).collect::<Option<_>>()?
            }
            None => BTreeMap::new(),
        };
        Some(Self {
            expression: text(value.get("expression")?)?,
            variables,
            timezone: optional("timezone")?,
            base_uri: optional("base_uri")?,
        })
    }
}

impl Outcome {
    /// Reads the keys `result` or `error`, of which there is one.
    fn from_json(value: &Value) -> Option<Self> {
        match (value.get("result"), value.get("error")) {
            (Some(result), None) => Some(Self::Items(result.as_array()?.iter().map(item).collect::<Option<_>>()?)),
            (None, Some(codes)) => Some(Self::Error(texts(codes)?)),
            (Some(_), Some(_)) | (None, None) => None,
        }
    }
}

/// Reads an expression and its outcome, with no key beside those and `others`.
fn pair(value: &Value, others: &[&str]) -> Option<(Subject, Outcome)> {
    let known = ["expression", "variables", "timezone", "base_uri", "result", "error"];
    let mut keys = value.as_object()?.keys().map(String::as_str);
    keys.all(|key| known.contains(&key) || others.contains(&key))
        .then(|| Some((Subject::from_json(value)?, Outcome::from_json(value)?)))?
}

impl ExpressionVector {
    /// Reads a line of a file, whose keys `tests/corpus/import/vectors.py` describes.
    pub(crate) fn from_line(line: &str) -> Result<Self, String> {
        let value = serde_json::from_str(line).map_err(|fault| format!("{fault} in {line}"))?;
        Self::from_json(&value).ok_or_else(|| format!("a key is missing, unknown or of another type in {line}"))
    }

    /// Reads the keys of a vector.
    fn from_json(value: &Value) -> Option<Self> {
        let (subject, outcome) = pair(value, &["tests"])?;
        let mut tests = Vec::new();
        for (source, names) in value.get("tests")?.as_object()? {
            tests.extend(texts(names)?.iter().map(|name| format!("{source}: {name}")));
        }
        Some(Self { subject, outcome, tests })
    }
}

/// The answers about expressions in a table of `rulings.toml`, each written as a vector without its tests.
pub(crate) fn answers(ruling: &Table) -> Option<Vec<(Subject, Outcome)>> {
    let Some(given) = ruling.get("expressions") else {
        return Some(Vec::new());
    };
    let read = |answer: &toml::Value| pair(&serde_json::from_str(answer.as_str()?).ok()?, &[]);
    given.as_array()?.iter().map(read).collect()
}
