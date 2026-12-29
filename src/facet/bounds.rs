//! `maxInclusive`, `maxExclusive`, `minExclusive` and `minInclusive` (XSD 1.1 Part 2 sections 4.3.7 to 4.3.10).
//!
//! Two values can be incomparable. Such a value is not on the right side of a bound, so the bound refuses it. A constraint
//! says which relation two bounds must not have, so two incomparable bounds do not break it.

use crate::{
    Value,
    definition::constraint::{Constraint, Violation},
    facet::FacetKind,
};
use alloc::{sync::Arc, vec::Vec};
use core::cmp::Ordering;

pub(super) mod check;
mod ranges;

/// The four facets, each where it is given, in the order of the variants of [`Bound`].
#[derive(Clone, Debug)]
pub(crate) struct Bounds<V>([Option<V>; 4]);

impl<V> Bounds<V> {
    /// None of the four.
    pub(crate) const NONE: Bounds<V> = Bounds([None, None, None, None]);

    /// The two bounds that a built-in datatype can have.
    pub(super) const fn inclusive(max_inclusive: Option<V>, min_inclusive: Option<V>) -> Bounds<V> {
        Bounds([max_inclusive, None, None, min_inclusive])
    }

    /// The value of one facet.
    pub(crate) fn get(&self, bound: Bound) -> Option<&V> {
        self.0.get(bound as usize)?.as_ref()
    }

    /// Gives a facet its value, and returns the one that it had.
    pub(crate) fn replace(&mut self, bound: Bound, value: V) -> Option<V> {
        self.0.get_mut(bound as usize)?.replace(value)
    }

    /// Each facet that is given, with its value.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (Bound, &V)> {
        Bound::ALL.into_iter().filter_map(|bound| Some((bound, self.get(bound)?)))
    }
}

/// The value of a bound of a datatype.
#[derive(Clone, Debug)]
pub(crate) enum BoundValue {
    /// The bound of a built-in datatype, which is an integer of at most 128 bits.
    BuiltIn(Value),
    /// The bound that a restriction gives. The datatypes derived from it share the value.
    Restriction(Arc<Value>),
}

impl BoundValue {
    /// The value.
    pub(crate) fn get(&self) -> &Value {
        match self {
            BoundValue::BuiltIn(value) => value,
            BoundValue::Restriction(value) => value,
        }
    }
}

impl From<Value> for BoundValue {
    fn from(value: Value) -> BoundValue {
        BoundValue::Restriction(Arc::new(value))
    }
}

/// Whether two bounds have the same value, which is one that is equal or identical. NaN does not equal itself.
impl PartialEq for BoundValue {
    fn eq(&self, other: &BoundValue) -> bool {
        self.get() == other.get() || self.get().identical(other.get())
    }
}

/// One of the four facets, in the order of the Recommendation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bound {
    /// `maxInclusive`.
    MaxInclusive,
    /// `maxExclusive`.
    MaxExclusive,
    /// `minExclusive`.
    MinExclusive,
    /// `minInclusive`.
    MinInclusive,
}

impl Bound {
    /// The four facets.
    pub(crate) const ALL: [Bound; 4] = [Bound::MaxInclusive, Bound::MaxExclusive, Bound::MinExclusive, Bound::MinInclusive];

    /// The name of the facet.
    pub(crate) const fn facet(self) -> FacetKind {
        match self {
            Bound::MaxInclusive => FacetKind::MaxInclusive,
            Bound::MaxExclusive => FacetKind::MaxExclusive,
            Bound::MinExclusive => FacetKind::MinExclusive,
            Bound::MinInclusive => FacetKind::MinInclusive,
        }
    }

    /// Whether a value with this order to the bound is valid (sections 4.3.7.3, 4.3.8.3, 4.3.9.3 and 4.3.10.3).
    pub(super) const fn allows(self, order: Ordering) -> bool {
        match self {
            Bound::MaxInclusive => order.is_le(),
            Bound::MaxExclusive => order.is_lt(),
            Bound::MinExclusive => order.is_gt(),
            Bound::MinInclusive => order.is_ge(),
        }
    }

    /// Whether the facet is about the largest values.
    const fn is_upper(self) -> bool {
        match self {
            Bound::MaxInclusive | Bound::MaxExclusive => true,
            Bound::MinExclusive | Bound::MinInclusive => false,
        }
    }

    /// Whether the two facets are about the same end of the values.
    pub(crate) const fn is_on_the_side_of(self, other: Bound) -> bool {
        self.is_upper() == other.is_upper()
    }

    /// The order that the value of this facet in a restriction must not have to the value of the facet `base` in the base type
    /// (sections 4.3.7.4, 4.3.8.4, 4.3.9.4 and 4.3.10.4).
    fn forbidden_beside(self, base: Bound) -> fn(Ordering) -> bool {
        match (self, base) {
            (Bound::MaxInclusive | Bound::MaxExclusive | Bound::MinInclusive, Bound::MaxInclusive) | (Bound::MaxExclusive, Bound::MaxExclusive) => {
                Ordering::is_gt
            }
            (Bound::MaxInclusive | Bound::MinExclusive | Bound::MinInclusive, Bound::MaxExclusive) | (Bound::MinExclusive, Bound::MaxInclusive) => {
                Ordering::is_ge
            }
            (Bound::MinInclusive | Bound::MinExclusive | Bound::MaxInclusive, Bound::MinInclusive) | (Bound::MinExclusive, Bound::MinExclusive) => {
                Ordering::is_lt
            }
            (Bound::MinInclusive | Bound::MaxExclusive | Bound::MaxInclusive, Bound::MinExclusive) | (Bound::MaxExclusive, Bound::MinInclusive) => {
                Ordering::is_le
            }
        }
    }
}

impl Bounds<BoundValue> {
    /// The facets of a step, and those of its base type that the step does not give.
    pub(super) fn over(&self, base: &Bounds<BoundValue>) -> Bounds<BoundValue> {
        Bounds(Bound::ALL.map(|bound| self.get(bound).or(base.get(bound)).cloned()))
    }

    /// The bounds that restrictions gave, without those of the built-in datatype.
    pub(super) fn of_restrictions(&self) -> Vec<(Bound, Value)> {
        let given = self.iter().filter_map(|(bound, value)| match value {
            BoundValue::Restriction(value) => Some((bound, value.items().first()?.clone())),
            BoundValue::BuiltIn(_) => None,
        });
        given.collect()
    }

    /// The facet of the base type, which has the bounds `self`, that forbids `value` as the facet `bound` of a restriction. A
    /// facet at the same end of the values comes first.
    pub(super) fn beyond(&self, bound: Bound, value: &BoundValue) -> Option<Bound> {
        let is_beyond = |base: &Bound| {
            let order = self.get(*base).and_then(|limit| value.get().partial_cmp(limit.get()));
            order.is_some_and(bound.forbidden_beside(*base))
        };
        let on = |is_same_side: bool| Bound::ALL.into_iter().filter(move |base| bound.is_on_the_side_of(*base) == is_same_side);
        on(true).chain(on(false)).find(is_beyond)
    }

    /// Whether `value` repeats the exclusive facet `bound` of the base type, which has the bounds `self`. The base type does not
    /// have that value, and a restriction may give it all the same (sections 4.3.8 and 4.3.9).
    pub(super) fn is_repeated(&self, bound: Bound, value: &BoundValue) -> bool {
        matches!(bound, Bound::MaxExclusive | Bound::MinExclusive) && self.get(bound) == Some(value)
    }

    /// Checks the facets of a step against each other and against those of its base type.
    pub(super) fn check_step(&self, base: &Bounds<BoundValue>) -> Result<(), Violation> {
        let violation = |bound: Bound, constraint| {
            Err(Violation {
                facet: bound.facet(),
                constraint,
            })
        };
        let gives = |bound| self.get(bound).is_some();
        if gives(Bound::MaxInclusive) && gives(Bound::MaxExclusive) {
            return violation(Bound::MaxExclusive, Constraint::TwoUpperBounds);
        }
        if gives(Bound::MinInclusive) && gives(Bound::MinExclusive) {
            return violation(Bound::MinExclusive, Constraint::TwoLowerBounds);
        }
        for (bound, value) in self.iter() {
            if let Some(base) = base.beyond(bound, value) {
                return violation(bound, Constraint::BoundRestriction { bound, base });
            }
        }
        // The facet at fault is the one whose section has the constraint, or the other one when the step gives that alone.
        let whole = self.over(base);
        for (bound, other, relation, constraint) in [
            (
                Bound::MaxInclusive,
                Bound::MinInclusive,
                Ordering::is_lt as fn(Ordering) -> bool,
                Constraint::MinInclusiveAboveMaxInclusive,
            ),
            (
                Bound::MaxExclusive,
                Bound::MinExclusive,
                Ordering::is_lt,
                Constraint::MinExclusiveAboveMaxExclusive,
            ),
            (
                Bound::MinExclusive,
                Bound::MaxInclusive,
                Ordering::is_ge,
                Constraint::MinExclusiveNotBelowMaxInclusive,
            ),
            (
                Bound::MinInclusive,
                Bound::MaxExclusive,
                Ordering::is_ge,
                Constraint::MinInclusiveNotBelowMaxExclusive,
            ),
        ] {
            let both = whole.get(bound).zip(whole.get(other));
            if both.is_some_and(|(value, other)| value.get().partial_cmp(other.get()).is_some_and(relation)) {
                return violation(if gives(bound) { bound } else { other }, constraint);
            }
        }
        Ok(())
    }
}
