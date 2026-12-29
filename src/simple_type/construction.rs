//! The three ways to define a datatype, which are restriction, list and union, and the name of a definition.

use crate::{
    Context,
    SimpleType,
    context::PARTIAL,
    definition::{DefinitionError, Restriction, construct},
};

impl SimpleType {
    /// Starts a restriction of the datatype.
    ///
    /// ```
    /// # #[cfg(feature = "assertions")] {
    /// use xsd_rs::Datatype;
    ///
    /// let percentage = Datatype::Integer
    ///     .restrict()
    ///     .min_inclusive(0)
    ///     .max_inclusive(100)
    ///     .build()?;
    /// let odd = percentage
    ///     .restrict()
    ///     .assertion("$value mod 2 != 0")
    ///     .build()?;
    /// assert!(odd.validate("51").is_ok());
    /// assert!(odd.validate("50").is_err());
    /// assert!(odd.validate("101").is_err());
    /// # }
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    pub fn restrict(&self) -> Restriction<'static> {
        self.restrict_in(&PARTIAL)
    }

    /// Starts a restriction of the datatype whose literals are read in `context`. A restriction of `xs:QName` or
    /// `xs:NOTATION` with an enumeration needs one. An assertion has namespaces of its own.
    ///
    /// ```
    /// use xsd_rs::{Context, Datatype, name::QName};
    ///
    /// let context = Context::new()
    ///     .namespace("img", "http://example.org/images")
    ///     .notation(QName::new("http://example.org/images", "gif")?)
    ///     .notation(QName::new("http://example.org/images", "png")?);
    /// let format = Datatype::Notation
    ///     .restrict_in(&context)
    ///     .enumeration(["img:gif", "img:png"])
    ///     .build()?;
    /// assert!(format.validate_in("img:gif", &context).is_ok());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn restrict_in<'c>(&self, context: &'c Context<'c>) -> Restriction<'c> {
        Restriction::new(self.clone(), context)
    }

    /// The list of any number of items of a datatype, none included, written with single spaces between them (XSD 1.1 Part 2 section
    /// 2.4.1.2).
    ///
    /// The item type can be a [`Datatype`](crate::Datatype), a `SimpleType` or a reference to one. Restrict the list to
    /// limit its length.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let coordinates = SimpleType::list_of(Datatype::Double)?
    ///     .restrict()
    ///     .length(2)
    ///     .build()?;
    /// assert_eq!(coordinates.parse("48.137 11.575")?.items().len(), 2);
    /// assert!(coordinates.validate("48.137").is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ItemType`](crate::definition::DefinitionErrorKind::ItemType) for a list, a union with a list among its members,
    /// `xs:anySimpleType`, `xs:anyAtomicType`, and `xs:NOTATION` without an enumeration.
    pub fn list_of(item_type: impl Into<SimpleType>) -> Result<SimpleType, DefinitionError> {
        construct::list_of(item_type.into())
    }

    /// The union of the member types, which are tried in order (XSD 1.1 Part 2 section 2.4.1.3).
    ///
    /// The members can be [`Datatype`](crate::Datatype)s, `SimpleType`s or references to them. A union without a member type
    /// is allowed, and it accepts no literal.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let date_or_year = SimpleType::union_of([Datatype::Date, Datatype::GYear])?;
    /// assert!(date_or_year.validate("2002-10-10").is_ok());
    /// assert!(date_or_year.validate("2002").is_ok());
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`MemberType`](crate::definition::DefinitionErrorKind::MemberType) for `xs:anySimpleType`, `xs:anyAtomicType`, and
    /// `xs:NOTATION` without an enumeration.
    pub fn union_of<T: Into<SimpleType>>(member_types: impl IntoIterator<Item = T>) -> Result<SimpleType, DefinitionError> {
        construct::union_of(member_types.into_iter().map(Into::into))
    }

    /// The datatype under a name, which its error messages show. It is a new definition, and the one without the name
    /// stays as it is.
    ///
    /// An empty namespace name gives a name in no namespace, as in [`QName::new`](crate::name::QName::new). The names of
    /// the built-in datatypes are fixed. Such a datatype under another name is a restriction of it without facets.
    ///
    /// A datatype with an IRI gets its two parts. `http://example.org/types#percentage` is the namespace name
    /// `http://example.org/types#` with the local part `percentage`. The last part of an IRI such as
    /// `http://example.org/types/2024` is not an `xs:NCName` and can't be a local part. Keep such an IRI beside the datatype.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType, definition::DefinitionError};
    ///
    /// /// A whole number from 0 to 100.
    /// fn percentage() -> Result<SimpleType, DefinitionError> {
    ///     Datatype::Integer
    ///         .restrict()
    ///         .min_inclusive(0)
    ///         .max_inclusive(100)
    ///         .build()?
    ///         .named("http://example.org/", "percentage")
    /// }
    ///
    /// assert_eq!(percentage()?.to_string(), "{http://example.org/}percentage");
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Name`](crate::definition::DefinitionErrorKind::Name) for a namespace name with a character that XML forbids and for a
    /// local part that is not an `xs:NCName`. Returns [`BaseType`](crate::definition::DefinitionErrorKind::BaseType) for
    /// `xs:anySimpleType` and `xs:anyAtomicType`, which can't be restricted.
    pub fn named(&self, namespace: impl AsRef<str>, local_part: &str) -> Result<SimpleType, DefinitionError> {
        construct::named(self, namespace.as_ref(), local_part)
    }
}
