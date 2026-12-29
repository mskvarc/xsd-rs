//! The rulings on tests that disagree with each other or with a rule.

use crate::{
    collection::Collection,
    definition::Definition,
    expressions::{Outcome, Subject as Expression, answers},
    vector::{Context, Relation, Subject, TypedLiteral, definition_from},
};
use std::{collections::BTreeMap, fs, path::Path};
use toml::{Table, Value};

/// The right answers to questions that some test answers wrongly.
#[derive(Debug, Default)]
pub(crate) struct Rulings {
    /// The rulings in the order of the file.
    pub(crate) list: Vec<Ruling>,
}

/// One reason, and all answers that follow from it.
#[derive(Debug)]
pub(crate) struct Ruling {
    /// A short name.
    pub(crate) id: String,
    /// The identifier of the rule that decides.
    pub(crate) rule: String,
    /// The file name of the standard that the rule comes from, without its extension.
    pub(crate) standard: String,
    /// The text of the standard, word for word.
    pub(crate) text: String,
    /// Whether the other answer is right by XSD 1.0.
    pub(crate) is_difference_of_editions: bool,
    /// Whether a literal is valid, or a definition where there is no literal.
    validity: BTreeMap<(Definition, Option<String>), bool>,
    /// The canonical representations.
    canonical: BTreeMap<(Definition, String), String>,
    /// The relations between two values.
    relations: BTreeMap<(TypedLiteral, TypedLiteral), Relation>,
    /// What expressions of XPath give. The unit test of the evaluator uses them, and fails for one that no test needs.
    expressions: Vec<(Expression, Outcome)>,
}

/// A text of a table.
fn text(table: &Table, key: &str) -> Option<String> {
    Some(table.get(key)?.as_str()?.to_owned())
}

/// A definition written as in a vector, or the name of a built-in datatype.
fn definition(text: &str) -> Option<Definition> {
    if text.starts_with('{') {
        definition_from(&serde_json::from_str(text).ok()?)
    } else {
        Some(Definition::BuiltIn(text.to_owned()))
    }
}

/// The two texts of an array.
fn pair(value: &Value) -> Option<(String, String)> {
    match value.as_array()?.as_slice() {
        [first, second] => Some((first.as_str()?.to_owned(), second.as_str()?.to_owned())),
        _other => None,
    }
}

impl Ruling {
    /// Reads one table of the file.
    fn from_table(table: &Table) -> Option<Self> {
        let mut ruling = Self {
            id: text(table, "id")?,
            rule: text(table, "rule")?,
            standard: text(table, "standard")?,
            text: text(table, "text")?,
            is_difference_of_editions: table.get("differs_from").is_some_and(|edition| edition.as_str() == Some("XSD 1.0")),
            validity: BTreeMap::new(),
            canonical: BTreeMap::new(),
            relations: BTreeMap::new(),
            expressions: answers(table)?,
        };
        for (key, is_valid) in [("valid", true), ("invalid", false)] {
            for (datatype, literals) in table.get(key).and_then(Value::as_table).into_iter().flatten() {
                for literal in literals.as_array()? {
                    ruling.validity.insert((definition(datatype)?, Some(literal.as_str()?.to_owned())), is_valid);
                }
            }
        }
        for (key, is_valid) in [("valid_definitions", true), ("invalid_definitions", false)] {
            for value in table.get(key).and_then(Value::as_array).into_iter().flatten() {
                ruling.validity.insert((definition(value.as_str()?)?, None), is_valid);
            }
        }
        for (datatype, pairs) in table.get("canonical").and_then(Value::as_table).into_iter().flatten() {
            for value in pairs.as_array()? {
                let (literal, canonical) = pair(value)?;
                ruling.canonical.insert((definition(datatype)?, literal), canonical);
            }
        }
        for relation in Relation::ALL {
            for (datatype, pairs) in table.get(relation.name()).and_then(Value::as_table).into_iter().flatten() {
                for value in pairs.as_array()? {
                    let (left, right) = pair(value)?;
                    let typed = |text| TypedLiteral {
                        datatype: datatype.clone(),
                        text,
                    };
                    ruling.relations.insert((typed(left), typed(right)), relation);
                }
            }
        }
        Some(ruling)
    }

    /// How many answers the ruling gives.
    pub(crate) fn len(&self) -> usize {
        self.validity.len() + self.canonical.len() + self.relations.len() + self.expressions.len()
    }

    /// The tests that each answer about literals goes against. An answer with none is superfluous.
    pub(crate) fn contradicted(&self, collection: &Collection) -> Vec<(String, Vec<String>)> {
        let entries = |datatype: &Definition, literal: Option<&String>| {
            let (datatype, literal) = (datatype.clone(), literal.cloned());
            collection
                .entries
                .iter()
                .filter(move |((subject, text), _)| subject.datatype == datatype && *text == literal && subject.context == Context::default())
                .map(|(_, entry)| entry)
        };
        let mut answers = Vec::new();
        for ((datatype, literal), is_valid) in &self.validity {
            let against = entries(datatype, literal.as_ref()).filter_map(|entry| entry.validity.get(&!is_valid)).flatten();
            answers.push((format!("{literal:?} of {datatype}"), against.cloned().collect()));
        }
        for ((datatype, literal), canonical) in &self.canonical {
            let others = entries(datatype, Some(literal))
                .flat_map(|entry| &entry.canonical)
                .filter(|(other, _)| *other != canonical);
            answers.push((
                format!("the canonical form of {literal:?} of {datatype}"),
                others.flat_map(|(_, tests)| tests).cloned().collect(),
            ));
        }
        for ((left, right), relation) in &self.relations {
            let mut against = Vec::new();
            for (from, to, relation) in [(left, right, *relation), (right, left, relation.reversed())] {
                for entry in entries(&Definition::BuiltIn(from.datatype.clone()), Some(&from.text)) {
                    let others = entry.relations.iter().filter(|((other, target), _)| target == to && other.excludes(relation));
                    against.extend(others.flat_map(|(_, tests)| tests).cloned());
                }
            }
            answers.push((format!("{left} and {right}"), against));
        }
        answers
    }
}

impl Rulings {
    /// Reads `rulings.toml`.
    pub(crate) fn load() -> Result<Self, String> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/rulings.toml");
        let text = fs::read_to_string(path).map_err(|fault| fault.to_string())?;
        Self::from_text(&text)
    }

    /// Reads the text of such a file.
    pub(crate) fn from_text(text: &str) -> Result<Self, String> {
        let table: Table = toml::from_str(text).map_err(|fault| fault.to_string())?;
        let mut list = Vec::new();
        for value in table.get("ruling").and_then(Value::as_array).into_iter().flatten() {
            let ruling = value.as_table().and_then(Ruling::from_table);
            list.push(ruling.ok_or_else(|| format!("a key is missing or of another type in {value}"))?);
        }
        Ok(Self { list })
    }

    /// The ruling on whether a literal is valid. A literal with declarations around it is never ruled on.
    pub(crate) fn validity(&self, subject: &Subject, literal: Option<&str>) -> Option<bool> {
        let key = (subject.datatype.clone(), literal.map(str::to_owned));
        let mut found = self.list.iter().filter_map(|ruling| ruling.validity.get(&key).copied());
        found.next().filter(|_| subject.context == Context::default())
    }

    /// The ruling on the canonical representation of a literal.
    pub(crate) fn canonical(&self, subject: &Subject, literal: Option<&str>) -> Option<&str> {
        let key = (subject.datatype.clone(), literal?.to_owned());
        self.list.iter().find_map(|ruling| ruling.canonical.get(&key).map(String::as_str))
    }

    /// The ruling on the relation of two values.
    pub(crate) fn relation(&self, left: &TypedLiteral, right: &TypedLiteral) -> Option<Relation> {
        let find = |first: &TypedLiteral, second: &TypedLiteral| {
            let key = (first.clone(), second.clone());
            self.list.iter().find_map(|ruling| ruling.relations.get(&key).copied())
        };
        find(left, right).or_else(|| find(right, left).map(Relation::reversed))
    }
}
