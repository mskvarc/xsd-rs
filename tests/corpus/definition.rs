//! User-defined datatypes as data, the way the vectors and the schema suite describe them.

use std::{collections::BTreeMap, fmt};

/// A datatype by its name or by the way it is made.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Definition {
    /// A built-in datatype, by its local name.
    BuiltIn(String),
    /// A restriction of a base type by facets, in the order in which the source gives them.
    Restriction {
        /// The base type.
        base: Box<Self>,
        /// The facets of this step alone.
        facets: Vec<Facet>,
    },
    /// A list of items of one type.
    List(Box<Self>),
    /// A union of member types.
    Union(Vec<Self>),
}

/// One facet of a restriction. A facet that can have several values, such as `enumeration`, comes once for each.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Facet {
    /// The name of the element that carries the facet in a schema document, so `assertion` and not `assertions`.
    pub(crate) name: String,
    /// The value as it is written.
    pub(crate) value: String,
    /// Whether a further restriction must keep the value.
    pub(crate) is_fixed: bool,
    /// What the names in the value refer to, for an `assertion` and for an `enumeration` below `QName` and `NOTATION`. It is
    /// absent for every other facet, and where the source of the definition declares nothing.
    pub(crate) scope: Option<Scope>,
}

/// The declarations at the place where the value of a facet is written.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Scope {
    /// The namespace names by prefix, with an empty prefix for the default namespace.
    pub(crate) namespaces: BTreeMap<String, String>,
    /// The namespace of a name without a prefix in an `assertion`, by XSD 1.1 Part 1 section 3.13.2.
    pub(crate) xpath_default_namespace: Option<String>,
}

/// A name with the namespace that its prefix stands for.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ExpandedName {
    /// The namespace name, or nothing for a name in no namespace.
    pub(crate) namespace: Option<String>,
    /// The local name.
    pub(crate) local: String,
}

impl fmt::Display for ExpandedName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.namespace {
            Some(namespace) => write!(formatter, "{{{namespace}}}{}", self.local),
            None => formatter.write_str(&self.local),
        }
    }
}

impl fmt::Display for Definition {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BuiltIn(name) => formatter.write_str(name),
            Self::Restriction { base, facets } => {
                write!(formatter, "{base}[")?;
                for (at, facet) in facets.iter().enumerate() {
                    let separator = if at == 0 { "" } else { ", " };
                    write!(formatter, "{separator}{} {:?}", facet.name, facet.value)?;
                }
                formatter.write_str("]")
            }
            Self::List(item) => write!(formatter, "list of {item}"),
            Self::Union(members) => {
                formatter.write_str("union of (")?;
                for (at, member) in members.iter().enumerate() {
                    let separator = if at == 0 { "" } else { ", " };
                    write!(formatter, "{separator}{member}")?;
                }
                formatter.write_str(")")
            }
        }
    }
}
