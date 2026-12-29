//! The classes of faults in a definition.

/// The class of a fault in a definition.
///
/// [`NeedsContext`](DefinitionErrorKind::NeedsContext), [`Unsupported`](DefinitionErrorKind::Unsupported) and a
/// [`FacetValue`](DefinitionErrorKind::FacetValue) whose source is not a violation itself leave open whether the definition
/// is valid. Every other fault breaks a constraint of the Recommendation. To tell the two apart, call
/// [`DefinitionError::is_violation`](crate::definition::DefinitionError::is_violation).
///
/// ```
/// use xsd_rs::{Datatype, definition::DefinitionErrorKind, facet::FacetKind};
///
/// let kind = |minimum: i32| {
///     let refused = Datatype::UnsignedByte
///         .restrict()
///         .min_inclusive(minimum)
///         .build();
///     refused.map_err(|error| (error.kind(), error.facet())).err()
/// };
/// assert_eq!(kind(10), None);
/// assert_eq!(
///     kind(-1),
///     Some((
///         DefinitionErrorKind::FacetTooWide,
///         Some(FacetKind::MinInclusive)
///     ))
/// );
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DefinitionErrorKind {
    /// `xs:anySimpleType` and `xs:anyAtomicType` can't be restricted.
    BaseType,
    /// The datatype cannot be the item type of a list.
    ItemType,
    /// The datatype cannot be a member type of a union.
    MemberType,
    /// The namespace name given to [`named`](crate::SimpleType::named) holds a character that XML forbids, or the local
    /// part is not an `xs:NCName`.
    Name,
    /// The base type does not allow the facet, as `xs:string` has no `minInclusive`.
    FacetNotApplicable,
    /// One step gives a facet twice. Only `pattern`, `enumeration` and `assertions` may be repeated.
    FacetRepeated,
    /// The base type fixes the facet, and the restriction gives it another value, whether the base type has that value or not.
    FacetFixed,
    /// [`Restriction::fix`](crate::definition::Restriction::fix) names a facet that the step does not give, or one that
    /// cannot be fixed.
    FacetNotFixable,
    /// The value of the facet is not a value of the base type, or a number that the facet does not allow. A bound beyond those of
    /// the base type has one of the next two kinds. An enumerated value that is not a text is refused as well
    /// if a pattern or an assertion keeps the crate from telling whether the base type has it. The source then has the kind
    /// [`NoCanonicalForm`](crate::error::ErrorKind::NoCanonicalForm), and a literal instead of the value helps.
    FacetValue,
    /// Two facets contradict each other, such as a `minLength` above the `maxLength`. One of them can be that of the base type.
    FacetConflict,
    /// The facet allows more than the base type does, and a restriction never can. That is the same facet of the base type, or
    /// the other one on the same side for a bound.
    FacetTooWide,
    /// The pattern is not a regular expression of XSD 1.1 Part 2 appendix G.
    Pattern,
    /// The test of an assertion is not a valid XPath 2.0 expression.
    Assertion,
    /// The value of a facet depends on a namespace binding or a notation that the [`Context`](crate::Context) does not
    /// know. [`restrict_in`](crate::SimpleType::restrict_in) takes a context.
    NeedsContext,
    /// The definition is beyond a limit of the crate, which says nothing about its validity.
    /// [`DefinitionError::limit`](crate::definition::DefinitionError::limit) names the limit.
    Unsupported,
}
