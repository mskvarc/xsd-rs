//! One check of a value against the facets of a restriction.

use crate::{
    Value,
    error::cause::Cause,
    facet::{
        ExplicitTimezone,
        FacetKind,
        bounds::check::BoundsCheck,
        digits::Digits,
        enumeration::Enumeration,
        length::{self, Lengths},
    },
};
use alloc::sync::Arc;

/// The check of the facets that belong together, such as the four bounds.
///
/// A restriction holds a list of these for the facets that it has beyond those of its built-in datatype. So a facet that is not
/// there costs nothing.
#[derive(Clone)]
pub(super) enum ValueCheck {
    /// `explicitTimezone`.
    ExplicitTimezone(ExplicitTimezone),
    /// `length`, `minLength` and `maxLength`, for the number of items in a list.
    Items(Lengths),
    /// `length`, `minLength` and `maxLength`, for the number of octets in an `xs:hexBinary` or an `xs:base64Binary`.
    Octets(Lengths),
    /// `enumeration`.
    Enumeration(Arc<Enumeration>),
    /// The four bounds.
    Bounds(BoundsCheck),
    /// `totalDigits` and `fractionDigits`.
    Digits(Digits),
}

impl ValueCheck {
    /// Whether the form of a literal is enough for the check, so that the value need not be known.
    pub(super) fn is_about_form(&self) -> bool {
        match self {
            ValueCheck::ExplicitTimezone(_) | ValueCheck::Items(_) => true,
            ValueCheck::Octets(_) | ValueCheck::Enumeration(_) | ValueCheck::Bounds(_) | ValueCheck::Digits(_) => false,
        }
    }

    /// Checks a literal by its form. A check that needs the value accepts every literal here.
    pub(super) fn check_form(&self, literal: &str) -> Result<(), FacetKind> {
        match self {
            ValueCheck::ExplicitTimezone(explicit_timezone) => explicit_timezone.check_literal(literal),
            ValueCheck::Items(lengths) => lengths.check(length::of_list(literal)),
            ValueCheck::Octets(_) | ValueCheck::Enumeration(_) | ValueCheck::Bounds(_) | ValueCheck::Digits(_) => Ok(()),
        }
    }

    /// Checks the items of a value, where an atomic value is one item. The error has the facet that refuses it.
    #[inline]
    pub(super) fn check(&self, items: &[Value]) -> Result<(), Cause> {
        let answer = match (self, items) {
            (ValueCheck::Items(lengths), _) => lengths.check(items.len() as u64),
            (ValueCheck::Enumeration(enumeration), _) => {
                if enumeration.has_items(items) {
                    Ok(())
                } else {
                    Err(FacetKind::Enumeration)
                }
            }
            (ValueCheck::Bounds(bounds), [value]) => return bounds.check(value),
            (ValueCheck::Octets(lengths), [Value::HexBinary(octets)]) => lengths.check(octets.len() as u64),
            (ValueCheck::Octets(lengths), [Value::Base64Binary(octets)]) => lengths.check(octets.len() as u64),
            (ValueCheck::Digits(digits), [value]) => digits.check(value),
            (ValueCheck::ExplicitTimezone(explicit_timezone), [value]) => explicit_timezone.check(value),
            // These facets apply to atomic values alone.
            (ValueCheck::Octets(_) | ValueCheck::Bounds(_) | ValueCheck::Digits(_) | ValueCheck::ExplicitTimezone(_), _) => Ok(()),
        };
        answer.map_err(Cause::from)
    }
}
