//! The eleven facets that have a single value. They are also the facets with the property `{fixed}`.

use crate::facet::{
    ExplicitTimezone,
    FacetKind,
    WhiteSpace,
    bounds::{Bound, BoundValue, Bounds},
    digits::Digits,
    facet_set::FacetSet,
    length::Lengths,
};

/// The facets with the property `{fixed}`, each where it is given.
///
/// `pattern`, `enumeration` and `assertions` are the other three facets. They have several values and cannot be fixed (XSD 1.1
/// Part 2 sections 4.3.4.1, 4.3.5.1 and 4.3.13.1).
///
/// `V` is the type of a bound. It is a [`BoundValue`] in a datatype, and in a restriction it is what the caller gave.
#[derive(Clone, Debug)]
pub(crate) struct FixableFacets<V> {
    /// `whiteSpace`.
    pub(crate) white_space: Option<WhiteSpace>,
    /// `length`, `minLength` and `maxLength`.
    pub(crate) lengths: Lengths,
    /// `totalDigits` and `fractionDigits`.
    pub(crate) digits: Digits,
    /// `maxInclusive`, `maxExclusive`, `minExclusive` and `minInclusive`.
    pub(crate) bounds: Bounds<V>,
    /// `explicitTimezone`.
    pub(crate) explicit_timezone: Option<ExplicitTimezone>,
    /// The facets whose property `{fixed}` is true. A further restriction cannot give them another value (section 4.3.1.1).
    pub(crate) fixed: FacetSet,
}

/// The value of one of these facets. Two bounds are equal here when their values are equal or identical.
#[derive(Debug, PartialEq)]
pub(crate) enum SingleValue<'a, V = BoundValue> {
    /// A length or a number of digits.
    Number(u64),
    /// A bound.
    Bound(&'a V),
    /// The value of `explicitTimezone`.
    Timezone(ExplicitTimezone),
    /// The value of `whiteSpace`.
    WhiteSpace(WhiteSpace),
}

impl<V> FixableFacets<V> {
    /// None of the eleven.
    pub(crate) const NONE: FixableFacets<V> = FixableFacets {
        white_space: None,
        lengths: Lengths::NONE,
        digits: Digits::NONE,
        bounds: Bounds::NONE,
        explicit_timezone: None,
        fixed: FacetSet::NONE,
    };

    /// Each facet that is given, with its value. An error names the first facet that breaks a rule, so the order decides which one
    /// of several a caller sees.
    pub(super) fn iter(&self) -> impl Iterator<Item = (FacetKind, SingleValue<'_, V>)> {
        let bound = |bound| self.bounds.get(bound).map(SingleValue::Bound);
        let facets = [
            (FacetKind::WhiteSpace, self.white_space.map(SingleValue::WhiteSpace)),
            (FacetKind::Length, self.lengths.length.map(SingleValue::Number)),
            (FacetKind::MinLength, self.lengths.min_length.map(SingleValue::Number)),
            (FacetKind::MaxLength, self.lengths.max_length.map(SingleValue::Number)),
            (FacetKind::TotalDigits, self.digits.total.map(SingleValue::Number)),
            (FacetKind::FractionDigits, self.digits.fraction.map(SingleValue::Number)),
            (FacetKind::MaxInclusive, bound(Bound::MaxInclusive)),
            (FacetKind::MaxExclusive, bound(Bound::MaxExclusive)),
            (FacetKind::MinExclusive, bound(Bound::MinExclusive)),
            (FacetKind::MinInclusive, bound(Bound::MinInclusive)),
            (FacetKind::ExplicitTimezone, self.explicit_timezone.map(SingleValue::Timezone)),
        ];
        facets.into_iter().filter_map(|(facet, value)| Some((facet, value?)))
    }

    /// The value of a facet. `None` for one that is not given and for the three facets with several values.
    pub(crate) fn value(&self, facet: FacetKind) -> Option<SingleValue<'_, V>> {
        self.iter().find_map(|(given, value)| (given == facet).then_some(value))
    }
}

impl FixableFacets<BoundValue> {
    /// The facets of a step, and those of its base type that the step does not give.
    pub(super) fn over(&self, base: &FixableFacets<BoundValue>) -> FixableFacets<BoundValue> {
        // A facet that the step gives is fixed only when the step fixes it (XSD 1.1 Part 2 section 4.3.1.2).
        let fixed = self.iter().fold(base.fixed, |fixed, (facet, _)| {
            if self.fixed.contains(facet) {
                fixed.with(facet)
            } else {
                fixed.without(facet)
            }
        });
        FixableFacets {
            white_space: self.white_space.or(base.white_space),
            lengths: self.lengths.over(base.lengths),
            digits: self.digits.over(base.digits),
            bounds: self.bounds.over(&base.bounds),
            explicit_timezone: self.explicit_timezone.or(base.explicit_timezone),
            fixed,
        }
    }
}
