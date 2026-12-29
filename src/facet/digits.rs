//! `totalDigits` and `fractionDigits` (XSD 1.1 Part 2 sections 4.3.11 and 4.3.12).

use crate::{
    Value,
    definition::{
        DefinitionError,
        constraint::{Constraint, Violation},
    },
    facet::FacetKind,
};

/// The two facets, each where it is given.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Digits {
    /// `totalDigits`.
    pub(crate) total: Option<u64>,
    /// `fractionDigits`.
    pub(crate) fraction: Option<u64>,
}

impl Digits {
    /// Neither of the two.
    pub(crate) const NONE: Digits = Digits { total: None, fraction: None };

    /// Checks that `totalDigits` is a positive integer (section 4.3.11.1).
    pub(crate) fn check_given(&self) -> Result<(), DefinitionError> {
        if self.total == Some(0) {
            Err(DefinitionError::of_no_digits())
        } else {
            Ok(())
        }
    }

    /// Whether one of the two is given.
    pub(super) fn is_given(&self) -> bool {
        self.total.is_some() || self.fraction.is_some()
    }

    /// The facets of a step, and those of its base type that the step does not give.
    pub(super) fn over(self, base: Digits) -> Digits {
        Digits {
            total: self.total.or(base.total),
            fraction: self.fraction.or(base.fraction),
        }
    }

    /// Checks a value against the two facets (sections 4.3.11.3 and 4.3.12.3). The error is the first that refuses it.
    ///
    /// Zeros that do not change the value are not counted, so neither facet restricts the literals of a value.
    pub(super) fn check(&self, value: &Value) -> Result<(), FacetKind> {
        let Value::Decimal(number) = value else { return Ok(()) };
        if self.total.is_some_and(|total| number.total_digits() > total) {
            Err(FacetKind::TotalDigits)
        } else if self.fraction.is_some_and(|fraction| number.fraction_digits() > fraction) {
            Err(FacetKind::FractionDigits)
        } else {
            Ok(())
        }
    }

    /// Checks the facets of a step against each other and against those of the base type.
    pub(super) fn check_step(self, base: Digits) -> Result<(), Violation> {
        let is_above = |facet: Option<u64>, other: Option<u64>| facet.zip(other).is_some_and(|(facet, other)| facet > other);
        let violation = |facet, constraint| Err(Violation { facet, constraint });
        if is_above(self.total, base.total) {
            return violation(FacetKind::TotalDigits, Constraint::TotalDigitsRestriction);
        }
        if is_above(self.fraction, base.fraction) {
            return violation(FacetKind::FractionDigits, Constraint::FractionDigitsRestriction);
        }
        let whole = self.over(base);
        if is_above(whole.fraction, whole.total) {
            let facet = if self.fraction.is_some() {
                FacetKind::FractionDigits
            } else {
                FacetKind::TotalDigits
            };
            return violation(facet, Constraint::FractionDigitsAboveTotalDigits);
        }
        Ok(())
    }
}
