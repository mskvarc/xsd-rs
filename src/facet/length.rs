//! `length`, `minLength` and `maxLength` (XSD 1.1 Part 2 sections 4.3.1 to 4.3.3).

use crate::{
    definition::constraint::{Constraint, Violation},
    facet::FacetKind,
    kernel::byte_count::byte_count,
};

/// The three facets, each where it is given.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lengths {
    /// `length`.
    pub(crate) length: Option<u64>,
    /// `minLength`.
    pub(crate) min_length: Option<u64>,
    /// `maxLength`.
    pub(crate) max_length: Option<u64>,
}

impl Lengths {
    /// None of the three.
    pub(crate) const NONE: Lengths = Lengths {
        length: None,
        min_length: None,
        max_length: None,
    };
}

/// The length of a text, which is its number of characters.
pub(super) fn of_text(text: &str) -> u64 {
    text.chars().count() as u64
}

/// The length of a list by its literal, which is the number of its items. The literal has one space between two items.
pub(super) fn of_list(literal: &str) -> u64 {
    if literal.is_empty() {
        0
    } else {
        byte_count(literal.as_bytes(), b' ') as u64 + 1
    }
}

impl Lengths {
    /// Whether one of the three is given.
    pub(super) fn is_given(&self) -> bool {
        self.length.is_some() || self.min_length.is_some() || self.max_length.is_some()
    }

    /// The facets of a step, and those of its base type that the step does not give.
    pub(super) fn over(self, base: Lengths) -> Lengths {
        Lengths {
            length: self.length.or(base.length),
            min_length: self.min_length.or(base.min_length),
            max_length: self.max_length.or(base.max_length),
        }
    }

    /// Checks a length against the three facets (sections 4.3.1.3, 4.3.2.3 and 4.3.3.3). The error is the first that refuses
    /// it.
    pub(super) fn check(&self, length: u64) -> Result<(), FacetKind> {
        let holds = |facet: Option<u64>, holds: fn(&u64, &u64) -> bool| facet.is_none_or(|facet| holds(&length, &facet));
        if !holds(self.length, u64::eq) {
            Err(FacetKind::Length)
        } else if !holds(self.min_length, u64::ge) {
            Err(FacetKind::MinLength)
        } else if !holds(self.max_length, u64::le) {
            Err(FacetKind::MaxLength)
        } else {
            Ok(())
        }
    }

    /// Checks the facets of a step against those of the base type, which has the facets that it inherits too.
    pub(super) fn check_step(self, base: Lengths) -> Result<(), Violation> {
        let violates = |facet: Option<u64>, base: Option<u64>, rule: fn(&u64, &u64) -> bool| facet.zip(base).is_some_and(|(facet, base)| rule(&facet, &base));
        let violation = |facet, constraint| Err(Violation { facet, constraint });
        if violates(self.length, base.length, u64::ne) {
            return violation(FacetKind::Length, Constraint::LengthRestriction);
        }
        if violates(self.min_length, base.min_length, u64::lt) {
            return violation(FacetKind::MinLength, Constraint::MinLengthRestriction);
        }
        if violates(self.max_length, base.max_length, u64::gt) {
            return violation(FacetKind::MaxLength, Constraint::MaxLengthRestriction);
        }
        let whole = self.over(base);
        if violates(whole.min_length, whole.max_length, u64::gt) {
            let facet = if self.min_length.is_some() {
                FacetKind::MinLength
            } else {
                FacetKind::MaxLength
            };
            return violation(facet, Constraint::MinLengthAboveMaxLength);
        }
        let Some(length) = whole.length else { return Ok(()) };
        // Section 4.3.1.4 asks for a type among the base types that has the same `minLength` or `maxLength` and no `length`. The
        // nearest base type then has it too, because a `minLength` only grows and a `maxLength` only shrinks. If that type also
        // has a `length`, its own definition was checked against this rule.
        let min_length_holds = whole
            .min_length
            .is_none_or(|min_length| min_length <= length && base.min_length == Some(min_length));
        let max_length_holds = whole
            .max_length
            .is_none_or(|max_length| length <= max_length && base.max_length == Some(max_length));
        if min_length_holds && max_length_holds {
            return Ok(());
        }
        let facet = match (self.length, self.min_length) {
            (Some(_), _) => FacetKind::Length,
            (None, Some(_)) if !min_length_holds => FacetKind::MinLength,
            (None, Some(_) | None) => FacetKind::MaxLength,
        };
        violation(facet, Constraint::LengthAndOtherLength)
    }
}
