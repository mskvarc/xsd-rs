//! A handle for any datatype, built in or defined by the caller.

use crate::{
    Datatype,
    Primitive,
    canonical_text::write_in_parts,
    datatype::iri::NAMESPACE,
    facet::Variety,
    name::{NcName, QName},
    uri::AnyUri,
};
use component::{Shared, Structure};
use core::fmt;

pub(crate) mod component;
mod construction;
mod declaration;
mod derivation;
pub(crate) mod description;
mod facets;
mod literal;
mod value;

/// Any datatype, a built-in one or one that the program defines (XSD 1.1 Part 2 section 4.1).
///
/// A [`Datatype`] is one of the 49 built-in ones alone, and it converts into a `SimpleType`. The Recommendation calls the
/// definition of a datatype a simple type definition, and this is a handle for one.
///
/// It names a built-in datatype, or a definition made from others by restriction, list or union. A definition never
/// changes, and cloning a handle allocates nothing. Two handles are equal when they name the same built-in datatype or
/// share one definition, so two definitions made alike are two datatypes.
///
/// An error and an assessment hold a handle too. Threads that refuse many values with one definition wait for each other at the
/// counter of its handles, and a definition for each thread avoids that.
///
/// - [`validate`](SimpleType::validate) checks a literal, and [`parse`](SimpleType::parse) reads one as a
///   [`Value`](crate::Value). [`parse_typed`](SimpleType::parse_typed) keeps the datatype with the value, and
///   [`assess`](SimpleType::assess) says which member type of a union gave it.
/// - [`canonicalize`](SimpleType::canonicalize) gives the one spelling to store for a literal, and
///   [`canonical_text`](SimpleType::canonical_text) the one for a value. [`is_canonical`](SimpleType::is_canonical) asks whether a literal
///   has it.
/// - [`contains`](SimpleType::contains) says whether it has a value, and [`TypedValue::new`](crate::TypedValue::new) also
///   says why not.
/// - [`base_type`](SimpleType::base_type), [`is_derived_from`](SimpleType::is_derived_from) and
///   [`facets`](SimpleType::facets) describe the datatype.
/// - [`restrict`](SimpleType::restrict) starts a restriction, and [`list_of`](SimpleType::list_of) and
///   [`union_of`](SimpleType::union_of) make the other two. [`named`](SimpleType::named) gives a definition a name.
///
/// Every operation takes a literal as given and changes no whitespace, except
/// [`normalize_white_space`](SimpleType::normalize_white_space).
///
/// ```
/// use xsd_rs::{Datatype, SimpleType};
///
/// let percentage = Datatype::Integer
///     .restrict()
///     .min_inclusive(0)
///     .max_inclusive(100)
///     .build()?;
/// let percentages = SimpleType::list_of(&percentage)?;
/// assert_eq!(percentages.parse("10 25 65")?.items().len(), 3);
/// assert!(percentages.parse("10 125").is_err());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SimpleType(Definition);

/// What a handle names.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) enum Definition {
    /// This built-in datatype.
    BuiltIn(Datatype),
    /// The list of this datatype that has no name and is the base type of `xs:NMTOKENS`, `xs:IDREFS` or `xs:ENTITIES`
    /// (XSD 1.1 Part 2 sections 3.4.5, 3.4.10 and 3.4.12).
    ListOf(Datatype),
    /// A definition of a caller.
    Made(Shared),
}

/// The handles of the datatypes that the built-in lists have as items, for a caller who gets one lent.
static HANDLES: [SimpleType; 3] = [
    SimpleType(Definition::BuiltIn(Datatype::NmToken)),
    SimpleType(Definition::BuiltIn(Datatype::IdRef)),
    SimpleType(Definition::BuiltIn(Datatype::Entity)),
];

impl SimpleType {
    /// The namespace name and the local name. `None` for a definition without a name.
    ///
    /// If the namespace name of a definition ends in `#` or `/`, its IRI is the two parts joined. The namespace of XML
    /// Schema has no `#` at its end, so take the IRI of a built-in datatype from
    /// [`Datatype::iri`](crate::Datatype::iri).
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let name = SimpleType::from(Datatype::Date).expanded_name();
    /// let name = name
    ///     .as_ref()
    ///     .map(|name| (name.namespace(), name.local_part()));
    /// assert_eq!(
    ///     name,
    ///     Some((Some("http://www.w3.org/2001/XMLSchema"), "date"))
    /// );
    /// ```
    #[must_use]
    pub fn expanded_name(&self) -> Option<QName> {
        if let Some(name) = self.name() {
            return Some(name.clone());
        }
        let datatype = self.built_in()?;
        let namespace = AnyUri::from_checked(NAMESPACE.into());
        Some(QName::from_parts(Some(namespace), NcName::from_checked(datatype.name().into())))
    }

    /// The primitive datatype whose values the datatype has. `None` for a list, a union, `xs:anySimpleType` and
    /// `xs:anyAtomicType`.
    #[must_use]
    pub fn primitive(&self) -> Option<Primitive> {
        match &self.0 {
            Definition::BuiltIn(datatype) => datatype.primitive(),
            Definition::ListOf(_) => None,
            Definition::Made(component) => match component.structure() {
                Structure::Atomic(datatype) => datatype.primitive(),
                Structure::List(_) | Structure::Union(_) => None,
            },
        }
    }

    /// Whether the values are atomic or lists, or whether the datatype is a union. `None` for `xs:anySimpleType`.
    #[must_use]
    pub fn variety(&self) -> Option<Variety> {
        match self.0 {
            Definition::BuiltIn(datatype) => datatype.variety(),
            Definition::ListOf(_) => Some(Variety::List),
            Definition::Made(ref component) => Some(match component.structure() {
                Structure::Atomic(_) => Variety::Atomic,
                Structure::List(_) => Variety::List,
                Structure::Union(_) => Variety::Union,
            }),
        }
    }

    /// The datatype of the items of a list. `None` for a datatype that is not a list.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let dates = SimpleType::list_of(Datatype::Date)?;
    /// assert_eq!(dates.item_type(), Some(SimpleType::from(Datatype::Date)));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn item_type(&self) -> Option<SimpleType> {
        self.item_handle().cloned()
    }

    /// The datatype of the items of a list, as [`item_type`](SimpleType::item_type) gives it.
    pub(crate) fn item_handle(&self) -> Option<&SimpleType> {
        let item_type = match self.0 {
            Definition::BuiltIn(datatype) => datatype.item_type()?,
            Definition::ListOf(item_type) => item_type,
            Definition::Made(ref component) => {
                return match component.structure() {
                    Structure::List(item_type) => Some(item_type),
                    Structure::Atomic(_) | Structure::Union(_) => None,
                };
            }
        };
        HANDLES.iter().find(|handle| **handle == item_type)
    }

    /// The member types of a union, in the order in which they are tried. Empty for a datatype that is not a union.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let date_or_year = SimpleType::union_of([Datatype::Date, Datatype::GYear])?;
    /// assert_eq!(date_or_year.member_types().len(), 2);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn member_types(&self) -> &[SimpleType] {
        if let Definition::Made(component) = &self.0
            && let Structure::Union(member_types) = component.structure()
        {
            return member_types;
        }
        &[]
    }

    /// The handle that names this.
    pub(crate) fn from_definition(definition: Definition) -> SimpleType {
        SimpleType(definition)
    }

    /// The levels of definitions from this one down to the built-in datatypes, by the longest way.
    pub(crate) fn depth(&self) -> u32 {
        match &self.0 {
            Definition::BuiltIn(_) | Definition::ListOf(_) => 0,
            Definition::Made(component) => component.depth(),
        }
    }

    /// The largest number of lists and unions one inside the other, this one included.
    pub(crate) fn constructions(&self) -> usize {
        match &self.0 {
            Definition::BuiltIn(_) | Definition::ListOf(_) => 0,
            Definition::Made(component) => component.constructions(),
        }
    }

    /// The largest number of levels that an assertion in this definition has on the stack, together with the lists and unions
    /// around it and in its base type. 0 without an assertion.
    pub(crate) fn assertion_height(&self) -> usize {
        match &self.0 {
            Definition::BuiltIn(_) | Definition::ListOf(_) => 0,
            Definition::Made(component) => component.assertion_height(),
        }
    }

    /// The member types of a union with those of the unions among them, and those of the item type for a list.
    pub(crate) fn member_count(&self) -> usize {
        match &self.0 {
            Definition::BuiltIn(_) | Definition::ListOf(_) => 0,
            Definition::Made(component) => component.member_count(),
        }
    }

    /// The name of a definition. `None` for an anonymous one and for a built-in datatype.
    pub(crate) fn name(&self) -> Option<&QName> {
        match &self.0 {
            Definition::BuiltIn(_) | Definition::ListOf(_) => None,
            Definition::Made(component) => component.name(),
        }
    }

    /// What the handle names.
    #[inline]
    pub(crate) fn definition(&self) -> &Definition {
        &self.0
    }

    /// The built-in datatype that the handle names. `None` for every other datatype.
    pub(crate) fn built_in(&self) -> Option<Datatype> {
        match self.0 {
            Definition::BuiltIn(datatype) => Some(datatype),
            Definition::ListOf(_) | Definition::Made(_) => None,
        }
    }
}

/// Writes `xs:date` for a built-in datatype, `{namespace}local` for a definition with a name, and a description such as
/// "restriction of xs:integer" for one without. A width and a fill apply, and a precision has no effect.
impl fmt::Display for SimpleType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_in_parts(f, |out| write!(out, "{}", self.0))
    }
}

/// Writes the text for the handle.
impl fmt::Display for Definition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Definition::BuiltIn(datatype) => fmt::Display::fmt(datatype, f),
            Definition::ListOf(item_type) => write!(f, "list of {item_type}"),
            Definition::Made(component) => fmt::Display::fmt(&**component, f),
        }
    }
}

/// Writes the text of `Display`, because one with all parts of a definition could double at each level.
impl fmt::Debug for Definition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// The handle of a built-in datatype, which allocates nothing.
impl From<Datatype> for SimpleType {
    #[inline]
    fn from(datatype: Datatype) -> SimpleType {
        SimpleType(Definition::BuiltIn(datatype))
    }
}

/// A second handle for the same datatype, so that `list_of(&item)` and `list_of(item)` both work.
impl From<&SimpleType> for SimpleType {
    fn from(simple_type: &SimpleType) -> SimpleType {
        simple_type.clone()
    }
}

/// Whether the handle names this built-in datatype.
impl PartialEq<Datatype> for SimpleType {
    fn eq(&self, other: &Datatype) -> bool {
        self.built_in() == Some(*other)
    }
}

/// Whether the handle names this built-in datatype.
impl PartialEq<SimpleType> for Datatype {
    fn eq(&self, other: &SimpleType) -> bool {
        other == self
    }
}
