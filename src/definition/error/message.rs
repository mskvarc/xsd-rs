//! What the error of a definition says.

use crate::{
    Error,
    definition::{
        DefinitionError,
        DefinitionErrorKind,
        constraint::{Constraint, Row},
        error::{Part, Reason},
    },
    error::{ErrorKind, Limit},
    facet::{FacetKind, fixable_facets::SingleValue},
    simple_type::description::{InSentence, RestrictionOf},
};
use core::fmt;

/// Writes what is refused, by which base type, the place and the reason, as in "the facet maxInclusive of a restriction of
/// xs:integer is refused at byte 1, because an integer is written with digits alone, after an optional sign".
impl fmt::Display for DefinitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_subject(f)?;
        f.write_str(", because ")?;
        self.write_reason(f)
    }
}

impl DefinitionError {
    /// Writes what is refused.
    fn write_subject(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // A single part needs no number.
        let number = self.part.filter(|part| part.count > 1).map(|Part { index, .. }| index + 1);
        let language = match self.kind {
            DefinitionErrorKind::Pattern => Some(("pattern", "not a regular expression")),
            DefinitionErrorKind::Assertion => Some(("assertion", "not a valid XPath expression")),
            DefinitionErrorKind::BaseType
            | DefinitionErrorKind::ItemType
            | DefinitionErrorKind::MemberType
            | DefinitionErrorKind::Name
            | DefinitionErrorKind::FacetNotApplicable
            | DefinitionErrorKind::FacetRepeated
            | DefinitionErrorKind::FacetFixed
            | DefinitionErrorKind::FacetNotFixable
            | DefinitionErrorKind::FacetValue
            | DefinitionErrorKind::FacetConflict
            | DefinitionErrorKind::FacetTooWide
            | DefinitionErrorKind::NeedsContext
            | DefinitionErrorKind::Unsupported => None,
        };
        if let Some((part, refusal)) = language {
            if let Some(number) = number {
                write!(f, "{part} {number} is ")?;
            }
            f.write_str(refusal)?;
            return self.position.map_or(Ok(()), |position| write!(f, " at byte {position}"));
        }
        match (self.facet, self.kind, number) {
            (Some(FacetKind::Enumeration), _, Some(number)) => write!(f, "enumerated value {number}")?,
            (Some(facet), _, _) => write!(f, "the facet {facet}")?,
            (None, DefinitionErrorKind::BaseType, _) => f.write_str("the base type")?,
            (None, DefinitionErrorKind::ItemType, _) => f.write_str("the item type")?,
            (None, DefinitionErrorKind::MemberType, Some(number)) => write!(f, "member type {number}")?,
            (None, DefinitionErrorKind::MemberType, None) => f.write_str("the member type")?,
            (None, DefinitionErrorKind::Name, _) => f.write_str("the name")?,
            (None, _, _) => f.write_str("the definition")?,
        }
        match (&self.below, self.facet) {
            (Some(base_type), Some(_)) => write!(f, " of a {}", RestrictionOf(base_type))?,
            (Some(refused), None) if self.kind != DefinitionErrorKind::Unsupported => write!(f, ", {},", InSentence(refused))?,
            (Some(_), None) | (None, _) => {}
        }
        f.write_str(match self.kind {
            DefinitionErrorKind::FacetNotFixable => " cannot be fixed",
            DefinitionErrorKind::NeedsContext => " is undecided",
            DefinitionErrorKind::Unsupported => " is unsupported",
            DefinitionErrorKind::BaseType
            | DefinitionErrorKind::ItemType
            | DefinitionErrorKind::MemberType
            | DefinitionErrorKind::Name
            | DefinitionErrorKind::FacetNotApplicable
            | DefinitionErrorKind::FacetRepeated
            | DefinitionErrorKind::FacetFixed
            | DefinitionErrorKind::FacetValue
            | DefinitionErrorKind::FacetConflict
            | DefinitionErrorKind::FacetTooWide
            | DefinitionErrorKind::Pattern
            | DefinitionErrorKind::Assertion => " is refused",
        })?;
        self.refusal().map_or(Ok(()), |source| source.write_place(f))
    }

    /// Writes the clause after "because".
    fn write_reason(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.reason {
            #[cfg(feature = "patterns")]
            Reason::Pattern(rule) => fmt::Display::fmt(rule, f),
            #[cfg(feature = "assertions")]
            Reason::Assertion(rule) => fmt::Display::fmt(rule, f),
            Reason::Constraint(constraint) => self.write_constraint(*constraint, f),
            Reason::Fixed => {
                f.write_str("the base type fixes the value")?;
                let value = self.facet.and_then(|facet| self.base_value(facet));
                value.map_or(Ok(()), |value| write!(f, " {value}"))
            }
            Reason::NotGiven => f.write_str("the restriction does not give it"),
            Reason::WithoutFixed => f.write_str("every restriction may add to it or narrow it"),
            Reason::NoDigits => f.write_str("every number has a digit"),
            Reason::Limit(limit) => f.write_str(self.clause_of_limit(*limit)),
            Reason::Refused(source) => self.write_reason_of(source, f),
        }
    }

    /// The clause for a limit of the crate. There are three limits of nesting, and the facet says which one is exceeded. A list
    /// or a union has no facet and can exceed two of them, so its clause names both.
    fn clause_of_limit(&self, limit: Limit) -> &'static str {
        match (limit, self.facet) {
            (Limit::Nesting, Some(FacetKind::Pattern)) => "a regular expression nests at most 24 levels",
            (Limit::Nesting, Some(FacetKind::Assertions)) => {
                "a test has at most 64 levels, and the lists and unions around the assertion and in its base type count as well"
            }
            (Limit::Nesting, None) => {
                "a definition can stand on at most 256 others, and an assertion has at most 64 levels with the lists and unions around it"
            }
            (limit, _) => limit.clause(),
        }
    }

    /// Writes why the base type or a constructor refused a value or a name.
    fn write_reason_of(&self, source: &Error, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.kind == DefinitionErrorKind::Name {
            return f.write_str("a namespace name holds characters of XML alone, and a local part is an xs:NCName");
        }
        if source.kind() == ErrorKind::NoCanonicalForm {
            let facet = if source.facet() == Some(FacetKind::Assertions) {
                "an assertion"
            } else {
                "a pattern"
            };
            return write!(
                f,
                "{facet} of the base type keeps the crate from telling whether the value belongs to it, which a literal in place of the value can tell"
            );
        }
        // Without this the clause would seem to be about the facet that the restriction gives.
        if source.facet().is_some() && self.below.as_ref() == Some(source.simple_type()) {
            f.write_str("in the base type ")?;
        }
        fmt::Display::fmt(&source.reason(), f)
    }

    /// Writes the rule that a facet breaks, with the value of the base type where the rule compares with that.
    fn write_constraint(&self, constraint: Constraint, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Row { base_facet, clause, .. } = constraint.row();
        if let Some(facet) = base_facet
            && let Some(value) = self.base_value(facet)
        {
            write!(f, "{facet} is {value} in the base type, and ")?;
        }
        f.write_str(clause)
    }

    /// The value of a facet of the base type. `None` for a facet with several values.
    fn base_value(&self, facet: FacetKind) -> Option<SingleValue<'_>> {
        self.below.as_ref()?.facets().single_value(facet)
    }
}
