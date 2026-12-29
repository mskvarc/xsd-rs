//! The step from the facets that a caller gives to a new datatype.

use crate::{
    Datatype,
    SimpleType,
    Value,
    assess::call::Call,
    definition::{
        DefinitionError,
        FacetValue,
        Restriction,
        constraint::{Constraint, Violation},
        fundamental::of_restriction,
    },
    error::Limit,
    facet::{
        FacetKind,
        Facets,
        applicability::applies_to,
        bounds::{Bound, BoundValue, Bounds},
        derivation::GivenFacets,
        enumeration::MOST_VALUES,
        fixable_facets::FixableFacets,
    },
    simple_type::component::Component,
};
use alloc::vec::Vec;
use core::mem;

impl Restriction<'_> {
    /// Checks the facets and returns the new datatype, which has no name.
    ///
    /// # Errors
    ///
    /// Returns one of the faults. Which one it is of several is not promised.
    pub fn build(self) -> Result<SimpleType, DefinitionError> {
        let base = self.base.clone();
        self.checked().map_err(|error| error.on(base))
    }

    /// The new datatype, or an error that does not name the base type yet.
    fn checked(mut self) -> Result<SimpleType, DefinitionError> {
        let Some(fundamental) = self.base.fundamental_facets() else {
            return Err(DefinitionError::of_type(Constraint::RestrictionBase));
        };
        self.base.check_depth()?;
        self.check_given()?;
        self.fix_facets()?;
        let given = self.read()?;
        let facets = Facets::of_restriction(&self.base, given)?;
        let fundamental = of_restriction(&self.base, fundamental, &facets);
        SimpleType::defined_by(Component::restriction(self.base, facets, fundamental))
    }

    /// Checks that the base type allows each facet that is given, that none is given twice, and that `totalDigits` is not 0.
    fn check_given(&self) -> Result<(), DefinitionError> {
        let violation = |facet, constraint| Err(DefinitionError::from(Violation { facet, constraint }));
        for facet in FacetKind::all() {
            if self.gives(facet) && !applies_to(facet, &self.base) {
                return violation(facet, Constraint::ApplicableFacets);
            }
        }
        if let Some(facet) = self.repeated {
            return violation(facet, Constraint::OneFacetOfAKind);
        }
        self.fixable.digits.check_given()
    }

    /// Whether the step gives the facet. The answer is always `false` for `pattern` and `assertions`, which every base type with a
    /// restriction allows.
    fn gives(&self, facet: FacetKind) -> bool {
        self.fixable.value(facet).is_some() || facet == FacetKind::Enumeration && self.enumeration.is_some()
    }

    /// Marks the facets that the step fixes. Each has to have the property `{fixed}`, and the step has to give it.
    fn fix_facets(&mut self) -> Result<(), DefinitionError> {
        for facet in mem::take(&mut self.fixed) {
            if matches!(facet, FacetKind::Pattern | FacetKind::Enumeration | FacetKind::Assertions) {
                return Err(DefinitionError::of_unfixable(facet));
            }
            if self.fixable.value(facet).is_none() {
                return Err(DefinitionError::of_absent(facet));
            }
            self.fixable.fixed = self.fixable.fixed.with(facet);
        }
        Ok(())
    }

    /// The facets, with the values that the base type gives to their literals.
    fn read(&mut self) -> Result<GivenFacets, DefinitionError> {
        let call = Call::new(self.context);
        #[cfg(feature = "patterns")]
        let pattern = self.expressions.pattern()?;
        #[cfg(not(feature = "patterns"))]
        let pattern = None;
        let enumeration = self.enumeration.take().map(|values| self.enumerated(values, &call)).transpose()?;
        let mut bounds = Bounds::NONE;
        for (bound, given) in self.fixable.bounds.iter() {
            bounds.replace(bound, self.read_bound(bound, given, &call)?);
        }
        Ok(GivenFacets {
            fixable: FixableFacets {
                white_space: self.fixable.white_space,
                lengths: self.fixable.lengths,
                digits: self.fixable.digits,
                bounds,
                explicit_timezone: self.fixable.explicit_timezone,
                fixed: self.fixable.fixed,
            },
            pattern,
            enumeration,
            #[cfg(feature = "assertions")]
            assertions: self.expressions.assertions()?,
        })
    }

    /// The enumerated values, each of which is a value of the base type (XSD 1.1 Part 2 section 4.3.5.5).
    fn enumerated(&self, values: Vec<FacetValue>, call: &Call<'_>) -> Result<Vec<Value>, DefinitionError> {
        let count = values.len();
        if count > MOST_VALUES {
            return Err(DefinitionError::of_limit(Some(FacetKind::Enumeration), Limit::EnumeratedValues));
        }
        let values = values.into_iter().enumerate().map(|(index, value)| {
            let value = value.read_in(&self.base, call);
            value.map_err(|error| DefinitionError::of_value(FacetKind::Enumeration, error).of_part(index, count))
        });
        values.collect()
    }

    /// The value of a bound, which is a value of the base type.
    ///
    /// An exclusive bound can also repeat the one of the base type, which is not a value of that type (XSD 1.1 Part 2 sections
    /// 4.3.8 and 4.3.9).
    fn read_bound(&self, bound: Bound, given: &FacetValue, call: &Call<'_>) -> Result<BoundValue, DefinitionError> {
        let refusal = match given.clone().read_bound_in(&self.base, call) {
            Ok(value) => return Ok(BoundValue::from(value)),
            Err(refusal) => refusal,
        };
        // A bound applies only to datatypes with a primitive one. The value in that datatype can be compared with the bounds of the
        // base type.
        let primitive = self.base.primitive().map(|primitive| SimpleType::from(Datatype::from(primitive)));
        match primitive.and_then(|primitive| given.clone().read_in(&primitive, call).ok()) {
            Some(value) => {
                let value = BoundValue::from(value);
                self.base.facets().check_foreign_bound(bound, &value, refusal)?;
                Ok(value)
            }
            None => Err(DefinitionError::of_value(bound.facet(), refusal)),
        }
    }
}
