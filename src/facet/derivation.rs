//! The facets of a restriction, made from those that it gives and those of its base type.
//!
//! A facet that the restriction gives replaces the same facet of the base type, and every other facet is inherited (XSD 1.1 Part 1
//! section 3.16.6.4).

#[cfg(feature = "assertions")]
use crate::facet::assertions::Assertions;
use crate::{
    Error,
    SimpleType,
    Value,
    definition::{
        DefinitionError,
        constraint::{Constraint, Violation},
    },
    facet::{
        FacetKind,
        Facets,
        Pattern,
        bounds::{Bound, BoundValue},
        checks::Checks,
        fixable_facets::{FixableFacets, SingleValue},
        pattern::Patterns,
    },
};
use alloc::vec::Vec;

/// The facets that a restriction gives. Their values are read, and they are not checked against the base type yet.
#[derive(Debug)]
pub(crate) struct GivenFacets {
    /// The facets that have a single value.
    pub(crate) fixable: FixableFacets<BoundValue>,
    /// `pattern`.
    pub(crate) pattern: Option<Pattern>,
    /// `enumeration`, whose values are of the base type.
    pub(crate) enumeration: Option<Vec<Value>>,
    /// `assertions`, without those of the base type.
    #[cfg(feature = "assertions")]
    pub(crate) assertions: Assertions,
}

impl Facets {
    /// The facets of a restriction of `base_type`, which allows each facet that is given.
    ///
    /// # Errors
    ///
    /// Returns the first constraint that the facets break.
    pub(crate) fn of_restriction(base_type: &SimpleType, given: GivenFacets) -> Result<Facets, DefinitionError> {
        let base = base_type.facets();
        for (facet, value) in given.fixable.iter() {
            base.check_fixed(facet, &value)?;
        }
        base.check_step(&given.fixable)?;
        let mut facets = Facets {
            fixable: given.fixable.over(&base.fixable),
            // The scanner of a built-in datatype has the patterns of that datatype in it.
            patterns: match &given.pattern {
                Some(pattern) => Patterns::Shared(base.patterns().iter().chain([pattern]).cloned().collect()),
                None => base.patterns.clone(),
            },
            checks: Checks::NONE,
        };
        facets.checks = Checks::of_restriction(base_type, given, &facets);
        Ok(facets)
    }

    /// Checks the value that a step gives to a facet of its base type, which has the facets `self`. A fixed facet keeps its value.
    fn check_fixed(&self, facet: FacetKind, given: &SingleValue<'_>) -> Result<(), DefinitionError> {
        if self.is_fixed(facet) && self.single_value(facet).as_ref() != Some(given) {
            Err(DefinitionError::of_fixed(facet))
        } else {
            Ok(())
        }
    }

    /// Checks the constraints between the facets of a step and those of its base type, which has the facets `self`.
    fn check_step(&self, given: &FixableFacets<BoundValue>) -> Result<(), Violation> {
        let base = &self.fixable;
        if let Some((given, base)) = given.white_space.zip(base.white_space) {
            given.check_step(base)?;
        }
        given.lengths.check_step(base.lengths)?;
        given.bounds.check_step(&base.bounds)?;
        given.digits.check_step(base.digits)?;
        if let Some((given, base)) = given.explicit_timezone.zip(base.explicit_timezone) {
            given.check_step(base)?;
        }
        Ok(())
    }

    /// Checks a bound of a step whose value the base type does not have. The base type has the facets `self`. Such a value is
    /// allowed only when it repeats an exclusive bound of the base type.
    ///
    /// # Errors
    ///
    /// Returns the rule about the bounds of the base type that the value breaks. When it breaks none of them, `refusal` says why
    /// the base type does not have the value.
    pub(crate) fn check_foreign_bound(&self, bound: Bound, value: &BoundValue, refusal: Error) -> Result<(), DefinitionError> {
        self.check_fixed(bound.facet(), &SingleValue::Bound(value))?;
        let base = &self.fixable.bounds;
        match base.beyond(bound, value) {
            Some(base) => Err(DefinitionError::from(Violation {
                facet: bound.facet(),
                constraint: Constraint::BoundRestriction { bound, base },
            })),
            None if base.is_repeated(bound, value) => Ok(()),
            None => Err(DefinitionError::of_value(bound.facet(), refusal)),
        }
    }
}
