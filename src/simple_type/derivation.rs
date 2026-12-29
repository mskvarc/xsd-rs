//! The place of a datatype in the hierarchy (XSD 1.1 Part 2 section 2.4.3).

use crate::{Datatype, SimpleType, simple_type::Definition};
use core::iter;

impl SimpleType {
    /// The base type. `None` for `xs:anySimpleType`, whose base is not a simple type.
    ///
    /// The base type of a list or a union is `xs:anySimpleType`, and that of a restriction is the datatype it
    /// restricts.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let percentage = Datatype::Integer
    ///     .restrict()
    ///     .min_inclusive(0)
    ///     .max_inclusive(100)
    ///     .build()?;
    /// assert_eq!(
    ///     percentage.base_type(),
    ///     Some(SimpleType::from(Datatype::Integer))
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn base_type(&self) -> Option<SimpleType> {
        match self.definition() {
            Definition::BuiltIn(datatype) => match datatype.item_type() {
                Some(item_type) => Some(SimpleType::from_definition(Definition::ListOf(item_type))),
                None => datatype.base_type().map(SimpleType::from),
            },
            Definition::ListOf(_) => Some(SimpleType::from(Datatype::AnySimpleType)),
            Definition::Made(component) => Some(component.base_type().clone()),
        }
    }

    /// The datatype itself when it is built in, and otherwise the nearest built-in one among its base types.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let percentage = Datatype::UnsignedByte
    ///     .restrict()
    ///     .max_inclusive(100)
    ///     .build()?;
    /// assert_eq!(percentage.nearest_built_in(), Datatype::UnsignedByte);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn nearest_built_in(&self) -> Datatype {
        match *self.definition() {
            Definition::BuiltIn(datatype) => datatype,
            Definition::ListOf(_) => Datatype::AnySimpleType,
            Definition::Made(ref component) => component.nearest_built_in(),
        }
    }

    /// Whether `other` is the base type of the datatype, or the base type of its base type, and so on (XSD 1.1 Part 2 section
    /// 2.4.3). No datatype is derived from itself.
    ///
    /// The base type of a list and of a union is `xs:anySimpleType`, so neither is derived from its item type or its member
    /// types. Two definitions made alike are two datatypes here as well.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let percentage = Datatype::UnsignedByte
    ///     .restrict()
    ///     .max_inclusive(100)
    ///     .build()?;
    /// let discount = percentage.restrict().max_inclusive(50).build()?;
    /// assert!(discount.is_derived_from(&percentage));
    /// assert!(discount.is_derived_from(Datatype::Integer));
    /// assert!(!percentage.is_derived_from(&discount));
    /// assert!(!percentage.is_derived_from(&percentage));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn is_derived_from(&self, other: impl Into<SimpleType>) -> bool {
        let other: SimpleType = other.into();
        iter::successors(self.base_type(), SimpleType::base_type).any(|ancestor| ancestor == other)
    }
}
