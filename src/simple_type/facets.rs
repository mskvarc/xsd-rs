//! The fundamental and the constraining facets of a datatype.

use crate::{
    SimpleType,
    datatype::registry::{self, entry},
    facet::{Cardinality, Facets, Ordered, facets::LIST, fundamental::FundamentalFacets},
    simple_type::Definition,
};

impl SimpleType {
    /// Whether the values have an order. `None` for `xs:anySimpleType` and `xs:anyAtomicType`, which have no
    /// fundamental facets.
    #[must_use]
    pub fn ordered(&self) -> Option<Ordered> {
        self.fundamental_facets().map(|facets| facets.ordered)
    }

    /// Whether there's a smallest and a largest value. `None` for `xs:anySimpleType` and `xs:anyAtomicType`, which
    /// have no fundamental facets.
    #[must_use]
    pub fn bounded(&self) -> Option<bool> {
        self.fundamental_facets().map(|facets| facets.bounded)
    }

    /// Whether the number of values is finite, as far as the facets tell. `None` for `xs:anySimpleType` and
    /// `xs:anyAtomicType`, which have no fundamental facets.
    ///
    /// ```
    /// use xsd_rs::{Datatype, facet::Cardinality};
    ///
    /// let percentage = Datatype::Integer
    ///     .restrict()
    ///     .min_inclusive(0)
    ///     .max_inclusive(100)
    ///     .build()?;
    /// assert_eq!(percentage.cardinality(), Some(Cardinality::Finite));
    /// assert_eq!(
    ///     (percentage.bounded(), percentage.numeric()),
    ///     (Some(true), Some(true))
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn cardinality(&self) -> Option<Cardinality> {
        self.fundamental_facets().map(|facets| facets.cardinality)
    }

    /// Whether the values are numbers. `None` for `xs:anySimpleType` and `xs:anyAtomicType`, which have no
    /// fundamental facets.
    #[must_use]
    pub fn numeric(&self) -> Option<bool> {
        self.fundamental_facets().map(|facets| facets.numeric)
    }

    /// The four fundamental facets. `None` for the two special datatypes.
    pub(crate) fn fundamental_facets(&self) -> Option<FundamentalFacets> {
        match self.0 {
            Definition::BuiltIn(datatype) => entry(datatype).fundamental,
            Definition::ListOf(_) => Some(registry::LIST),
            Definition::Made(ref component) => Some(component.fundamental()),
        }
    }

    /// The constraining facets of the datatype, those that it inherits included.
    #[must_use]
    pub fn facets(&self) -> &Facets {
        match self.definition() {
            Definition::BuiltIn(datatype) => datatype.facets(),
            Definition::ListOf(_) => &LIST,
            Definition::Made(component) => component.facets(),
        }
    }
}
