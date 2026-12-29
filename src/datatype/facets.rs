//! The fundamental and the constraining facets of the built-in datatypes.

use crate::{
    Datatype,
    datatype::registry::{constraining_facets, entry},
    facet::{Cardinality, FacetKind, Facets, Ordered, fundamental::FundamentalFacets},
};
use iri_rs::Iri;

impl Datatype {
    /// Whether the values have an order. `None` for `xs:anySimpleType` and `xs:anyAtomicType`, which have no
    /// fundamental facets.
    #[must_use]
    pub const fn ordered(self) -> Option<Ordered> {
        match entry(self).fundamental {
            Some(FundamentalFacets { ordered, .. }) => Some(ordered),
            None => None,
        }
    }

    /// Whether there's a smallest and a largest value. `None` for `xs:anySimpleType` and `xs:anyAtomicType`, which
    /// have no fundamental facets.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// assert_eq!(Datatype::Byte.bounded(), Some(true));
    /// assert_eq!(Datatype::Integer.bounded(), Some(false));
    /// assert_eq!(Datatype::AnyAtomicType.bounded(), None);
    /// ```
    #[must_use]
    pub const fn bounded(self) -> Option<bool> {
        match entry(self).fundamental {
            Some(FundamentalFacets { bounded, .. }) => Some(bounded),
            None => None,
        }
    }

    /// Whether the number of values is finite. `None` for `xs:anySimpleType` and `xs:anyAtomicType`, which have no
    /// fundamental facets.
    #[must_use]
    pub const fn cardinality(self) -> Option<Cardinality> {
        match entry(self).fundamental {
            Some(FundamentalFacets { cardinality, .. }) => Some(cardinality),
            None => None,
        }
    }

    /// Whether the values are numbers. `None` for `xs:anySimpleType` and `xs:anyAtomicType`, which have no
    /// fundamental facets.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// assert_eq!(Datatype::Float.numeric(), Some(true));
    /// assert_eq!(Datatype::Duration.numeric(), Some(false));
    /// ```
    #[must_use]
    pub const fn numeric(self) -> Option<bool> {
        match entry(self).fundamental {
            Some(FundamentalFacets { numeric, .. }) => Some(numeric),
            None => None,
        }
    }

    /// The constraining facets of the datatype, those that it inherits included.
    ///
    /// ```
    /// use xsd_rs::{Datatype, Value};
    ///
    /// assert_eq!(
    ///     Datatype::Byte.facets().max_inclusive(),
    ///     Some(&Value::from(127_i8))
    /// );
    /// assert_eq!(Datatype::Integer.facets().max_inclusive(), None);
    /// ```
    #[must_use]
    pub fn facets(self) -> &'static Facets {
        &constraining_facets(self).facets
    }

    /// The IRI of the use of `facet` in the definition of the datatype (XSD 1.1 Part 2 section 3). `None` when the
    /// datatype does not have the facet.
    ///
    /// ```
    /// use xsd_rs::{Datatype, facet::FacetKind};
    ///
    /// let iri = Datatype::Int.facet_usage_iri(FacetKind::MaxInclusive);
    /// assert!(iri.is_some_and(|iri| iri == "http://www.w3.org/2001/XMLSchema#int.maxInclusive"));
    /// assert_eq!(
    ///     Datatype::Integer.facet_usage_iri(FacetKind::MaxInclusive),
    ///     None
    /// );
    /// ```
    #[must_use]
    pub fn facet_usage_iri(self, facet: FacetKind) -> Option<Iri<&'static str>> {
        let mut usages = constraining_facets(self).usages.iter();
        usages.find(|(used, _)| *used == facet).map(|(_, iri)| *iri)
    }
}
