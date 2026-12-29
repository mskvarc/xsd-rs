//! One line of a file of vectors.

use crate::definition::{Definition, ExpandedName, Facet};
use serde_json::{Map, Value};
use std::{collections::BTreeMap, fmt};

/// What a vector says, and which tests say it.
#[derive(Clone, Debug)]
pub(crate) struct Vector {
    /// The datatype and what is declared around the literal.
    pub(crate) subject: Subject,
    /// The literal. Without one the vector says whether the datatype can be defined.
    pub(crate) literal: Option<String>,
    /// Whether the literal is valid, or the definition.
    pub(crate) is_valid: bool,
    /// The canonical representation of the value.
    pub(crate) canonical: Option<String>,
    /// How the value relates to those of other literals.
    pub(crate) relations: Vec<(Relation, TypedLiteral)>,
    /// The tests that say so, each as the source, a colon and the test's own name.
    pub(crate) tests: Vec<String>,
}

/// The datatype that a literal is read under, and what is declared where the literal stands.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Subject {
    /// The datatype.
    pub(crate) datatype: Definition,
    /// The declarations. With any of them a literal is valid only when it has a value there.
    pub(crate) context: Context,
}

/// What is declared around a literal. An absent part is unknown, and an empty one says that nothing is declared.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Context {
    /// The namespace names by prefix.
    pub(crate) namespaces: Option<BTreeMap<String, String>>,
    /// The unparsed entities.
    pub(crate) entities: Option<Vec<String>>,
    /// The notations.
    pub(crate) notations: Option<Vec<ExpandedName>>,
}

/// A literal of a built-in datatype.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct TypedLiteral {
    /// The local name of the datatype.
    pub(crate) datatype: String,
    /// The literal.
    pub(crate) text: String,
}

/// A relation between two values, as XSD 1.1 Part 2 section 2.2 defines them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Relation {
    /// Equal, which two values with the same time on the timeline are.
    Equal,
    /// Not equal.
    Unequal,
    /// Identical, which `NaN` is with itself.
    Identical,
    /// Not identical.
    Distinct,
    /// The first is less than the second.
    Less,
    /// The first is greater than the second.
    Greater,
    /// Neither equal nor ordered.
    Incomparable,
}

impl Relation {
    /// Every relation, in the order in which a vector writes them.
    pub(crate) const ALL: [Self; 7] = [
        Self::Equal,
        Self::Unequal,
        Self::Identical,
        Self::Distinct,
        Self::Less,
        Self::Greater,
        Self::Incomparable,
    ];

    /// The key of the relation in a vector.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Equal => "equal",
            Self::Unequal => "unequal",
            Self::Identical => "identical",
            Self::Distinct => "distinct",
            Self::Less => "less",
            Self::Greater => "greater",
            Self::Incomparable => "incomparable",
        }
    }

    /// The relation of the second value to the first one.
    pub(crate) const fn reversed(self) -> Self {
        match self {
            Self::Less => Self::Greater,
            Self::Greater => Self::Less,
            Self::Equal | Self::Unequal | Self::Identical | Self::Distinct | Self::Incomparable => self,
        }
    }

    /// Whether no two values can have both relations. `NaN` is identical to itself and incomparable with itself.
    pub(crate) fn excludes(self, other: Self) -> bool {
        let is_order = |relation| matches!(relation, Self::Equal | Self::Less | Self::Greater | Self::Incomparable);
        let is_strict = |relation| matches!(relation, Self::Less | Self::Greater);
        let pair = |first, second| (self, other) == (first, second) || (other, self) == (first, second);
        (is_order(self) && is_order(other) && self != other)
            || pair(Self::Equal, Self::Unequal)
            || pair(Self::Identical, Self::Distinct)
            || (is_strict(self) && other == Self::Identical)
            || (is_strict(other) && self == Self::Identical)
    }
}

impl fmt::Display for Subject {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.datatype)?;
        if let Some(namespaces) = &self.context.namespaces {
            write!(formatter, " with the namespaces {namespaces:?}")?;
        }
        if let Some(entities) = &self.context.entities {
            write!(formatter, " with the entities {entities:?}")?;
        }
        if let Some(notations) = &self.context.notations {
            let names: Vec<_> = notations.iter().map(ToString::to_string).collect();
            write!(formatter, " with the notations {names:?}")?;
        }
        Ok(())
    }
}

impl fmt::Display for TypedLiteral {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?}^^{}", self.text, self.datatype)
    }
}

impl Vector {
    /// Reads one line. The error says what is wrong with it.
    pub(crate) fn from_line(line: &str) -> Result<Self, String> {
        let value: Value = serde_json::from_str(line).map_err(|fault| format!("{fault} in {line}"))?;
        let object = value.as_object().ok_or_else(|| format!("no object: {line}"))?;
        Self::from_object(object).ok_or_else(|| format!("a key is missing, unknown or of another type: {line}"))
    }

    /// Reads the object of a line, or nothing when it does not have the form of a vector.
    fn from_object(object: &Map<String, Value>) -> Option<Self> {
        let known = ["datatype", "definition", "context", "literal", "valid", "canonical", "tests"];
        let is_known = |key: &String| known.contains(&key.as_str()) || Relation::ALL.iter().any(|relation| relation.name() == key);
        if !object.keys().all(is_known) {
            return None;
        }
        let datatype = match (object.get("datatype"), object.get("definition")) {
            (Some(name), None) => Definition::BuiltIn(name.as_str()?.to_owned()),
            (None, Some(definition)) => definition_from(definition)?,
            (None, None) | (Some(_), Some(_)) => return None,
        };
        let mut relations = Vec::new();
        for relation in Relation::ALL {
            for (datatype, literals) in object.get(relation.name()).and_then(Value::as_object).into_iter().flatten() {
                for text in texts(literals)? {
                    let datatype = datatype.clone();
                    relations.push((relation, TypedLiteral { datatype, text }));
                }
            }
        }
        let mut tests = Vec::new();
        for (source, names) in object.get("tests")?.as_object()? {
            tests.extend(texts(names)?.into_iter().map(|name| format!("{source}: {name}")));
        }
        Some(Self {
            subject: Subject {
                datatype,
                context: object.get("context").map_or_else(|| Some(Context::default()), context_from)?,
            },
            literal: optional_text(object, "literal").ok()?,
            is_valid: object.get("valid")?.as_bool()?,
            canonical: optional_text(object, "canonical").ok()?,
            relations,
            tests,
        })
    }
}

/// A key holds something else than a text.
struct NoText;

/// The text of a key that may be missing.
fn optional_text(object: &Map<String, Value>, key: &str) -> Result<Option<String>, NoText> {
    let text = |value: &Value| value.as_str().map(str::to_owned).ok_or(NoText);
    object.get(key).map(text).transpose()
}

/// The texts of an array that holds nothing else.
fn texts(value: &Value) -> Option<Vec<String>> {
    value.as_array()?.iter().map(|text| Some(text.as_str()?.to_owned())).collect()
}

/// The declarations of a vector.
fn context_from(value: &Value) -> Option<Context> {
    let object = value.as_object()?;
    let namespaces = match object.get("namespaces") {
        Some(bindings) => {
            let bindings = bindings.as_object()?.iter();
            Some(
                bindings
                    .map(|(prefix, name)| Some((prefix.clone(), name.as_str()?.to_owned())))
                    .collect::<Option<_>>()?,
            )
        }
        None => None,
    };
    let entities = match object.get("entities") {
        Some(names) => Some(texts(names)?),
        None => None,
    };
    let notations = match object.get("notations") {
        Some(names) => Some(names.as_array()?.iter().map(notation_from).collect::<Option<_>>()?),
        None => None,
    };
    let parts = [namespaces.is_some(), entities.is_some(), notations.is_some()];
    (object.len() == parts.into_iter().filter(|is_there| *is_there).count()).then_some(Context {
        namespaces,
        entities,
        notations,
    })
}

/// A notation, which is an array with a namespace name or `null` and a local name.
fn notation_from(value: &Value) -> Option<ExpandedName> {
    match value.as_array()?.as_slice() {
        [namespace @ (Value::Null | Value::String(_)), local] => Some(ExpandedName {
            namespace: namespace.as_str().map(str::to_owned),
            local: local.as_str()?.to_owned(),
        }),
        _other => None,
    }
}

/// A definition, which is a name, or an object with a base and facets, with an item or with members.
pub(crate) fn definition_from(value: &Value) -> Option<Definition> {
    if let Some(name) = value.as_str() {
        return Some(Definition::BuiltIn(name.to_owned()));
    }
    let object = value.as_object()?;
    if let Some(item) = object.get("item") {
        return Some(Definition::List(Box::new(definition_from(item)?)));
    }
    if let Some(members) = object.get("members") {
        return Some(Definition::Union(members.as_array()?.iter().map(definition_from).collect::<Option<_>>()?));
    }
    let facets = object.get("facets")?.as_array()?.iter().map(|facet| {
        let parts = texts(facet)?;
        let (name, value, is_fixed) = match parts.as_slice() {
            [name, value] => (name, value, false),
            [name, value, fixed] if fixed == "fixed" => (name, value, true),
            _other => return None,
        };
        Some(Facet {
            name: name.clone(),
            value: value.clone(),
            is_fixed,
            scope: None,
        })
    });
    Some(Definition::Restriction {
        base: Box::new(definition_from(object.get("base")?)?),
        facets: facets.collect::<Option<_>>()?,
    })
}
