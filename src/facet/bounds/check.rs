//! The check of a value against the bounds that definitions gave.

use crate::{
    Value,
    error::cause::Cause,
    facet::bounds::{Bound, ranges::Ranges},
};
use alloc::vec::Vec;

/// The bounds of a definition, in the order in which an error names them.
#[derive(Clone)]
pub(in crate::facet) struct BoundsCheck {
    /// The values that all of the bounds surely allow.
    ranges: Ranges,
    /// Each bound with its value.
    bounds: Vec<(Bound, Value)>,
}

impl BoundsCheck {
    /// The check against these bounds.
    pub(in crate::facet) fn new(bounds: Vec<(Bound, Value)>) -> BoundsCheck {
        BoundsCheck {
            ranges: Ranges::between(&bounds),
            bounds,
        }
    }

    /// Checks a value (XSD 1.1 Part 2 sections 4.3.7.3, 4.3.8.3, 4.3.9.3 and 4.3.10.3). The error has the first bound that
    /// refuses it.
    ///
    /// However many bounds there are, two comparisons accept nearly every value within them.
    #[inline]
    pub(in crate::facet) fn check(&self, value: &Value) -> Result<(), Cause> {
        if self.ranges.have(value) { Ok(()) } else { self.check_each(value) }
    }

    /// Checks a value against one bound after the other.
    #[inline(never)]
    fn check_each(&self, value: &Value) -> Result<(), Cause> {
        match self.bounds.iter().find(|(bound, limit)| !bound.is_kept(value, limit)) {
            None => Ok(()),
            Some((bound, limit)) => Err(bound.refusal(value, limit)),
        }
    }
}

impl Bound {
    /// Whether the value is on the right side of this bound. One that cannot be compared with it is on neither side.
    #[inline]
    fn is_kept(self, value: &Value, limit: &Value) -> bool {
        value.partial_cmp(limit).is_some_and(|order| self.allows(order))
    }

    /// Why this bound refuses the value.
    #[cold]
    fn refusal(self, value: &Value, limit: &Value) -> Cause {
        if value.partial_cmp(limit).is_some() {
            Cause::from(self.facet())
        } else {
            Cause::Incomparable(self.facet())
        }
    }
}
