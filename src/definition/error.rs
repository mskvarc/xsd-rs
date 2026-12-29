//! Why a definition is refused.

#[cfg(feature = "patterns")]
use crate::regular_expression::fault as pattern;
#[cfg(feature = "assertions")]
use crate::xpath::fault as xpath;
use crate::{
    Error,
    SimpleType,
    definition::{
        DefinitionErrorKind,
        constraint::{Constraint, Violation},
    },
    error::{ErrorKind, Limit},
    facet::FacetKind,
};
use alloc::boxed::Box;
use core::error;

pub(super) mod kind;
mod message;

/// Why a definition is refused, by which facet, and where.
///
/// ```
/// # #[cfg(feature = "patterns")] {
/// use xsd_rs::{Datatype, definition::DefinitionErrorKind, facet::FacetKind};
///
/// let error = Datatype::Token
///     .restrict()
///     .pattern("[0-9]{5")
///     .build()
///     .unwrap_err();
/// assert_eq!(error.kind(), DefinitionErrorKind::Pattern);
/// assert_eq!(error.facet(), Some(FacetKind::Pattern));
/// assert_eq!(error.position(), Some(7));
/// # }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionError {
    /// The class of the fault.
    kind: DefinitionErrorKind,
    /// The base type, or the item type or the member type at fault.
    below: Option<SimpleType>,
    /// The facet at fault.
    facet: Option<FacetKind>,
    /// The one at fault of several patterns, enumerated values, assertions or member types.
    part: Option<Part>,
    /// The byte offset in the pattern, in the test or in the literal.
    position: Option<usize>,
    /// What led to the refusal.
    reason: Reason,
}

/// The part of a step that is at fault.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Part {
    /// The number of parts before it.
    index: usize,
    /// The number of parts.
    count: usize,
}

/// What led to the refusal of a definition.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Reason {
    /// A rule of regular expressions.
    #[cfg(feature = "patterns")]
    Pattern(pattern::SyntaxRule),
    /// A rule of XPath.
    #[cfg(feature = "assertions")]
    Assertion(xpath::StaticRule),
    /// A Schema Component Constraint.
    Constraint(Constraint),
    /// The property `{fixed}` of the facet in the base type.
    Fixed,
    /// A step fixes only a facet that it gives.
    NotGiven,
    /// The facet has no property `{fixed}`.
    WithoutFixed,
    /// `totalDigits` is a positive integer.
    NoDigits,
    /// The limit that is exceeded, by the definition itself.
    Limit(Limit),
    /// The error of the base type for a bound or an enumerated value, or the error of the constructor for a name.
    Refused(Box<Error>),
}

impl DefinitionError {
    /// The error of `kind` for this reason, without anything more.
    fn new(kind: DefinitionErrorKind, reason: Reason) -> DefinitionError {
        DefinitionError {
            kind,
            below: None,
            facet: None,
            part: None,
            position: None,
            reason,
        }
    }

    /// The error for a facet at fault.
    fn of_facet(kind: DefinitionErrorKind, facet: FacetKind, reason: Reason) -> DefinitionError {
        DefinitionError {
            facet: Some(facet),
            ..DefinitionError::new(kind, reason)
        }
    }

    /// The error for a facet that the base type fixes to another value.
    pub(crate) fn of_fixed(facet: FacetKind) -> DefinitionError {
        DefinitionError::of_facet(DefinitionErrorKind::FacetFixed, facet, Reason::Fixed)
    }

    /// The error for a facet that is fixed and not given in the same step.
    pub(super) fn of_absent(facet: FacetKind) -> DefinitionError {
        DefinitionError::of_facet(DefinitionErrorKind::FacetNotFixable, facet, Reason::NotGiven)
    }

    /// The error for a facet that is fixed and has no such property.
    pub(super) fn of_unfixable(facet: FacetKind) -> DefinitionError {
        DefinitionError::of_facet(DefinitionErrorKind::FacetNotFixable, facet, Reason::WithoutFixed)
    }

    /// The error for a `totalDigits` of 0.
    pub(crate) fn of_no_digits() -> DefinitionError {
        DefinitionError::of_facet(DefinitionErrorKind::FacetValue, FacetKind::TotalDigits, Reason::NoDigits)
    }

    /// The error for a definition beyond `limit`.
    pub(super) fn of_limit(facet: Option<FacetKind>, limit: Limit) -> DefinitionError {
        DefinitionError {
            facet,
            ..DefinitionError::new(DefinitionErrorKind::Unsupported, Reason::Limit(limit))
        }
    }

    /// The same error for a definition on the datatype `below`, which the message names.
    pub(super) fn on(self, below: SimpleType) -> DefinitionError {
        DefinitionError { below: Some(below), ..self }
    }

    /// The error for a base type, an item type or a member type that breaks `constraint`.
    pub(super) fn of_type(constraint: Constraint) -> DefinitionError {
        DefinitionError::new(constraint.row().kind, Reason::Constraint(constraint))
    }

    /// The error for a value of `facet` that the base type refuses.
    pub(crate) fn of_value(facet: FacetKind, source: Error) -> DefinitionError {
        let kind = match source.kind() {
            ErrorKind::Unsupported => DefinitionErrorKind::Unsupported,
            ErrorKind::NeedsContext => DefinitionErrorKind::NeedsContext,
            ErrorKind::Lexical
            | ErrorKind::Facet
            | ErrorKind::ValueSpace
            | ErrorKind::Undeclared
            | ErrorKind::NotationNotEnumerated
            | ErrorKind::NoCanonicalForm
            | ErrorKind::NoSingleValue
            | ErrorKind::NoCounterpart => DefinitionErrorKind::FacetValue,
        };
        DefinitionError {
            facet: Some(facet),
            position: source.position(),
            ..DefinitionError::new(kind, Reason::Refused(Box::new(source)))
        }
    }

    /// The error for a name that `source` refuses.
    pub(super) fn of_name(source: Error) -> DefinitionError {
        DefinitionError::new(DefinitionErrorKind::Name, Reason::Refused(Box::new(source)))
    }

    /// The same error for the part with `index` others before it and `count` of them in all.
    pub(super) fn of_part(self, index: usize, count: usize) -> DefinitionError {
        DefinitionError {
            part: Some(Part { index, count }),
            ..self
        }
    }

    /// The error for the patterns of a step, `count` of them, that are not compiled.
    #[cfg(feature = "patterns")]
    pub(super) fn of_patterns(refusal: pattern::Refusal, count: usize) -> DefinitionError {
        match refusal {
            pattern::Refusal::Fault { branch, fault } => DefinitionError {
                position: Some(fault.position),
                ..DefinitionError::of_facet(DefinitionErrorKind::Pattern, FacetKind::Pattern, Reason::Pattern(fault.rule)).of_part(branch, count)
            },
            pattern::Refusal::Limit(limit) => DefinitionError::of_limit(Some(FacetKind::Pattern), limit),
        }
    }

    /// The error for the assertion of a step with `index` others before it and `count` of them in all.
    #[cfg(feature = "assertions")]
    pub(super) fn of_assertion(refusal: xpath::Refusal, index: usize, count: usize) -> DefinitionError {
        let error = match refusal {
            xpath::Refusal::Fault(fault) => DefinitionError {
                position: Some(fault.position),
                ..DefinitionError::of_facet(DefinitionErrorKind::Assertion, FacetKind::Assertions, Reason::Assertion(fault.rule))
            },
            xpath::Refusal::Limit(limit) => DefinitionError::of_limit(Some(FacetKind::Assertions), limit),
        };
        error.of_part(index, count)
    }

    /// The error for a bound, an enumerated value or a name.
    fn refusal(&self) -> Option<&Error> {
        if let Reason::Refused(source) = &self.reason { Some(source) } else { None }
    }

    /// The class of the fault.
    #[must_use]
    pub fn kind(&self) -> DefinitionErrorKind {
        self.kind
    }

    /// Whether a rule is broken, so that the definition is not valid.
    ///
    /// `false` never blames the definition. A limit or a missing fact kept the crate from deciding, or a pattern hides
    /// whether an enumerated value belongs to the base type. The answer for a kind of error that a later
    /// version adds follows the same rule.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// // Without a context nobody knows what the prefix stands for.
    /// let unknown = Datatype::QName.restrict().enumeration(["ex:red"]).build();
    /// assert!(unknown.is_err_and(|error| !error.is_violation()));
    ///
    /// let refused = Datatype::String.restrict().max_inclusive("z").build();
    /// assert!(refused.is_err_and(|error| error.is_violation()));
    /// ```
    #[must_use]
    pub fn is_violation(&self) -> bool {
        match self.kind {
            DefinitionErrorKind::NeedsContext | DefinitionErrorKind::Unsupported => false,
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
            | DefinitionErrorKind::Pattern
            | DefinitionErrorKind::Assertion => self.refusal().is_none_or(Error::is_violation),
        }
    }

    /// The facet at fault. `None` when the base type, the item type, a member type or the name is.
    #[must_use]
    pub fn facet(&self) -> Option<FacetKind> {
        self.facet
    }

    /// The place of the fault among several parts of one step, from 0 on.
    ///
    /// For a [`Pattern`](DefinitionErrorKind::Pattern) it is the place among the patterns, and for an
    /// [`Assertion`](DefinitionErrorKind::Assertion) the place among the assertions. For a
    /// [`MemberType`](DefinitionErrorKind::MemberType) it is the place among the member types that are given. When an
    /// enumerated value is refused, with any kind of error, it is the place among the enumerated values. It is `None` for
    /// every other fault, such as a refused bound or two facets that contradict each other.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let sizes = ["38", "40", "4O", "42"];
    /// let error = Datatype::Integer
    ///     .restrict()
    ///     .enumeration(sizes)
    ///     .build()
    ///     .unwrap_err();
    /// assert_eq!(
    ///     error.index().and_then(|index| sizes.get(index)),
    ///     Some(&"4O")
    /// );
    /// ```
    #[must_use]
    pub fn index(&self) -> Option<usize> {
        self.part.map(|part| part.index)
    }

    /// The byte offset in the pattern, in the test of the assertion, or in the literal of a facet. `None` when no single
    /// place is at fault.
    #[must_use]
    pub fn position(&self) -> Option<usize> {
        self.position
    }

    /// The name that the standard gives to the broken rule. It is the identifier of a Schema Component Constraint, such
    /// as `maxInclusive-valid-restriction`, or the code of an XPath static error, such as `XPST0003`.
    ///
    /// ```
    /// # #[cfg(feature = "assertions")] {
    /// use xsd_rs::Datatype;
    ///
    /// let code = |test: &str| {
    ///     let error = Datatype::Integer
    ///         .restrict()
    ///         .assertion(test)
    ///         .build()
    ///         .unwrap_err();
    ///     error.code().map(String::from)
    /// };
    /// assert_eq!(code("$value >"), Some(String::from("XPST0003")));
    /// assert_eq!(code("$other > 1"), Some(String::from("XPST0008")));
    /// # }
    /// ```
    #[must_use]
    pub fn code(&self) -> Option<&str> {
        match &self.reason {
            Reason::Constraint(constraint) => Some(constraint.row().identifier),
            // An enumerated value has to be a value of the base type (XSD 1.1 Part 2 section 4.3.5.5). No constraint asks for the
            // same of a bound.
            Reason::Refused(source) => (self.facet == Some(FacetKind::Enumeration) && source.is_violation()).then_some("enumeration-valid-restriction"),
            #[cfg(feature = "assertions")]
            Reason::Assertion(rule) => Some(rule.code()),
            #[cfg(feature = "patterns")]
            Reason::Pattern(_) => None,
            Reason::Fixed | Reason::NotGiven | Reason::WithoutFixed | Reason::NoDigits | Reason::Limit(_) => None,
        }
    }

    /// The limit of the crate that is exceeded, when the kind is [`DefinitionErrorKind::Unsupported`].
    #[must_use]
    pub fn limit(&self) -> Option<Limit> {
        if let Reason::Limit(limit) = self.reason {
            Some(limit)
        } else {
            self.refusal().and_then(Error::limit)
        }
    }
}

impl From<Violation> for DefinitionError {
    fn from(violation: Violation) -> DefinitionError {
        let Violation { facet, constraint } = violation;
        DefinitionError::of_facet(constraint.row().kind, facet, Reason::Constraint(constraint))
    }
}

/// The source is the [`Error`] of a bound or of an enumerated value that the base type refuses, or of a refused
/// name.
impl error::Error for DefinitionError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        self.refusal().map(|error| error as &(dyn error::Error + 'static))
    }
}

#[cfg(test)]
mod tests;
