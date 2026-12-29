//! The rules for definitions that the Recommendation calls Schema Component Constraints.

use crate::{
    definition::DefinitionErrorKind,
    facet::{FacetKind, bounds::Bound},
};

/// A constraint that the facets of a definition break.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Violation {
    /// The facet at fault, which the last step gives.
    pub(crate) facet: FacetKind,
    /// The constraint.
    pub(crate) constraint: Constraint,
}

/// The constraints of XSD 1.1 Part 2 section 4.3 and of Part 1 section 3.16.6 that a caller can break.
///
/// Three others are not here. `cos-pattern-restriction` and `cos-assertions-restriction` cannot be broken, because a restriction
/// adds its patterns and its assertions to those of its base type. For `enumeration-valid-restriction` the error holds the reason
/// why the base type refuses the enumerated value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Constraint {
    /// Derivation Valid (Restriction, Simple). A special datatype can't be restricted.
    RestrictionBase,
    /// Derivation Valid (Restriction, Simple). An item type is atomic, or a union of atomic datatypes.
    ItemType,
    /// Derivation Valid (Restriction, Simple). A member type is not a special datatype.
    MemberType,
    /// enumeration facet value required for NOTATION, broken by an item type.
    EnumerationOfNotationItem,
    /// enumeration facet value required for NOTATION, broken by a member type.
    EnumerationOfNotationMember,
    /// Simple Type Definition Properties Correct. A step gives a facet once.
    OneFacetOfAKind,
    /// Applicable Facets.
    ApplicableFacets,
    /// length and minLength or maxLength.
    LengthAndOtherLength,
    /// length valid restriction.
    LengthRestriction,
    /// minLength <= maxLength.
    MinLengthAboveMaxLength,
    /// minLength valid restriction.
    MinLengthRestriction,
    /// maxLength valid restriction.
    MaxLengthRestriction,
    /// maxInclusive, maxExclusive, minExclusive and minInclusive valid restriction.
    BoundRestriction {
        /// The facet of the restriction.
        bound: Bound,
        /// The facet of the base type that forbids its value.
        base: Bound,
    },
    /// whiteSpace valid restriction.
    WhiteSpaceRestriction,
    /// minInclusive <= maxInclusive.
    MinInclusiveAboveMaxInclusive,
    /// maxInclusive and maxExclusive.
    TwoUpperBounds,
    /// minExclusive <= maxExclusive.
    MinExclusiveAboveMaxExclusive,
    /// minInclusive and minExclusive.
    TwoLowerBounds,
    /// minExclusive < maxInclusive.
    MinExclusiveNotBelowMaxInclusive,
    /// minInclusive < maxExclusive.
    MinInclusiveNotBelowMaxExclusive,
    /// totalDigits valid restriction.
    TotalDigitsRestriction,
    /// fractionDigits less than or equal to totalDigits.
    FractionDigitsAboveTotalDigits,
    /// fractionDigits valid restriction.
    FractionDigitsRestriction,
    /// timezone valid restriction.
    ExplicitTimezoneRestriction,
}

/// What an error says about a broken constraint, which is one row of the table in [`Constraint::row`].
pub(super) struct Row {
    /// The identifier that the Recommendation gives to the constraint.
    pub(super) identifier: &'static str,
    /// The class of the error.
    pub(super) kind: DefinitionErrorKind,
    /// The facet of the base type that the facet of the restriction is compared with. `None` for a constraint on one step, on two
    /// different facets or on a type.
    pub(super) base_facet: Option<FacetKind>,
    /// What is wrong, as a clause that follows "because".
    pub(super) clause: &'static str,
}

impl Row {
    /// A constraint that compares no facet with the same facet of the base type.
    const fn new(identifier: &'static str, kind: DefinitionErrorKind, clause: &'static str) -> Row {
        Row {
            identifier,
            kind,
            base_facet: None,
            clause,
        }
    }

    /// A constraint on two facets that contradict each other.
    const fn conflict(identifier: &'static str, clause: &'static str) -> Row {
        Row::new(identifier, DefinitionErrorKind::FacetConflict, clause)
    }

    /// A constraint on a facet that cannot allow more than the same facet of the base type.
    const fn too_wide(identifier: &'static str, facet: FacetKind) -> Row {
        Row {
            base_facet: Some(facet),
            ..Row::new(identifier, DefinitionErrorKind::FacetTooWide, "a restriction cannot allow more values")
        }
    }

    /// A constraint on a facet that has to repeat the value of the same facet in the base type.
    const fn changed(identifier: &'static str, facet: FacetKind) -> Row {
        Row {
            clause: "a restriction cannot change that",
            ..Row::too_wide(identifier, facet)
        }
    }
}

impl Constraint {
    /// The table of the constraints.
    pub(super) const fn row(self) -> Row {
        match self {
            Constraint::RestrictionBase => Row::new(
                "cos-st-restricts",
                DefinitionErrorKind::BaseType,
                "xs:anySimpleType and xs:anyAtomicType have no restriction",
            ),
            Constraint::ItemType => Row::new(
                "cos-st-restricts",
                DefinitionErrorKind::ItemType,
                "the items of a list are values of an atomic datatype or of a union of such",
            ),
            Constraint::MemberType => Row::new(
                "cos-st-restricts",
                DefinitionErrorKind::MemberType,
                "xs:anySimpleType and xs:anyAtomicType are no member types",
            ),
            Constraint::EnumerationOfNotationItem => Row::new(
                "enumeration-required-notation",
                DefinitionErrorKind::ItemType,
                "a datatype below xs:NOTATION has literals only when it enumerates the notations",
            ),
            Constraint::EnumerationOfNotationMember => Row {
                kind: DefinitionErrorKind::MemberType,
                ..Constraint::EnumerationOfNotationItem.row()
            },
            Constraint::OneFacetOfAKind => Row::new("st-props-correct", DefinitionErrorKind::FacetRepeated, "the restriction gives it twice"),
            Constraint::ApplicableFacets => Row::new(
                "cos-applicable-facets",
                DefinitionErrorKind::FacetNotApplicable,
                "the base type does not allow it",
            ),
            Constraint::LengthAndOtherLength => Row::conflict(
                "length-minLength-maxLength",
                "minLength and maxLength can stand beside a length only when an earlier restriction gave them and the length is between them",
            ),
            Constraint::LengthRestriction => Row::changed("length-valid-restriction", FacetKind::Length),
            Constraint::MinLengthAboveMaxLength => Row::conflict("minLength-less-than-equal-to-maxLength", "minLength is above maxLength"),
            Constraint::MinLengthRestriction => Row::too_wide("minLength-valid-restriction", FacetKind::MinLength),
            Constraint::MaxLengthRestriction => Row::too_wide("maxLength-valid-restriction", FacetKind::MaxLength),
            Constraint::BoundRestriction { bound, base } => {
                let identifier = match bound {
                    Bound::MaxInclusive => "maxInclusive-valid-restriction",
                    Bound::MaxExclusive => "maxExclusive-valid-restriction",
                    Bound::MinExclusive => "minExclusive-valid-restriction",
                    Bound::MinInclusive => "minInclusive-valid-restriction",
                };
                if bound.is_on_the_side_of(base) {
                    Row::too_wide(identifier, base.facet())
                } else {
                    // The base type has no value beyond its bound at the other end.
                    Row {
                        base_facet: Some(base.facet()),
                        ..Row::conflict(identifier, "no value would be left")
                    }
                }
            }
            Constraint::WhiteSpaceRestriction => Row::too_wide("whiteSpace-valid-restriction", FacetKind::WhiteSpace),
            Constraint::MinInclusiveAboveMaxInclusive => Row::conflict("minInclusive-less-than-equal-to-maxInclusive", "minInclusive is above maxInclusive"),
            Constraint::TwoUpperBounds => Row::conflict("maxInclusive-maxExclusive", "a restriction gives maxInclusive or maxExclusive and not both"),
            Constraint::MinExclusiveAboveMaxExclusive => Row::conflict("minExclusive-less-than-equal-to-maxExclusive", "minExclusive is above maxExclusive"),
            Constraint::TwoLowerBounds => Row::conflict("minInclusive-minExclusive", "a restriction gives minInclusive or minExclusive and not both"),
            Constraint::MinExclusiveNotBelowMaxInclusive => Row::conflict("minExclusive-less-than-maxInclusive", "minExclusive is not below maxInclusive"),
            Constraint::MinInclusiveNotBelowMaxExclusive => Row::conflict("minInclusive-less-than-maxExclusive", "minInclusive is not below maxExclusive"),
            Constraint::TotalDigitsRestriction => Row::too_wide("totalDigits-valid-restriction", FacetKind::TotalDigits),
            Constraint::FractionDigitsAboveTotalDigits => Row::conflict("fractionDigits-totalDigits", "fractionDigits is above totalDigits"),
            Constraint::FractionDigitsRestriction => Row::too_wide("fractionDigits-valid-restriction", FacetKind::FractionDigits),
            Constraint::ExplicitTimezoneRestriction => Row::changed("timezone-valid-restriction", FacetKind::ExplicitTimezone),
        }
    }
}
