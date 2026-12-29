//! The reason that an [`Error`](crate::Error) gives, apart from the rest of its message.

#[cfg(feature = "assertions")]
use crate::error::failed_test::FailedTest;
use crate::{
    SimpleType,
    Value,
    error::{
        ErrorKind,
        broken_rule::{BrokenRule, Subject},
        cause::Cause,
        excerpt::Excerpt,
    },
    facet::{FacetKind, Variety, fixable_facets::SingleValue},
    scan::fault::Expected,
};
use core::fmt;

/// Why a literal or a value is refused, from [`Error::reason`](crate::Error::reason).
///
/// `Display` writes the clause that follows "because" in the message of the error. It names neither the datatype that refused
/// nor the place in the literal, so it fits into a sentence that names both in another way. It borrows nothing from the error,
/// so a program can keep it and drop the error.
///
/// ```
/// use xsd_rs::{Datatype, Error};
///
/// /// The message for a literal of an RDF graph, which names the datatype by its IRI.
/// fn message(error: &Error) -> String {
///     let iri = error.simple_type().nearest_built_in().iri();
///     format!("<{iri}> does not have this literal: {}", error.reason())
/// }
///
/// let error = Datatype::Date.validate("2002-02-30").unwrap_err();
/// assert_eq!(
///     message(&error),
///     "<http://www.w3.org/2001/XMLSchema#date> does not have this literal: February 2002 has 28 days"
/// );
/// ```
#[derive(Clone, Debug)]
pub struct Reason {
    /// The class of the fault.
    kind: ErrorKind,
    /// The datatype that refused, whose range or whose facet can be the reason.
    simple_type: SimpleType,
    /// The one thing that led to the refusal, where the error knows it.
    cause: Option<Cause>,
}

impl Reason {
    /// The reason of an error with these parts.
    pub(super) fn new(kind: ErrorKind, simple_type: SimpleType, cause: Option<Cause>) -> Reason {
        Reason { kind, simple_type, cause }
    }

    /// The bounds of the built-in datatype that a number is outside of. `None` when no range is the reason.
    fn range(&self) -> Option<Range<'static>> {
        if !matches!(self.kind, ErrorKind::Lexical | ErrorKind::ValueSpace) {
            return None;
        }
        let facets = self.simple_type.nearest_built_in().facets();
        match (facets.min_inclusive(), facets.max_inclusive()) {
            (Some(smallest), Some(largest)) => Some(Range::Between(smallest, largest)),
            (Some(smallest), None) => Some(Range::From(smallest)),
            (None, Some(largest)) => Some(Range::UpTo(largest)),
            (None, None) => None,
        }
    }

    /// Whether the whitespace around the literal is the reason.
    pub(crate) fn is_white_space_around(&self) -> bool {
        self.cause == Some(Cause::Grammar(Expected::WhiteSpace))
    }

    /// The rule of `facet` that is broken.
    fn broken_rule(&self, facet: FacetKind) -> BrokenRule<'_> {
        let subject = match self.kind {
            ErrorKind::NoCanonicalForm => Subject::CanonicalRepresentation,
            // These two facets are about the literal (XSD 1.1 Part 2 sections 4.3.4 and 4.3.6), and a value has none.
            ErrorKind::Facet if matches!(facet, FacetKind::Pattern | FacetKind::WhiteSpace) => Subject::Literal,
            ErrorKind::Lexical
            | ErrorKind::Facet
            | ErrorKind::ValueSpace
            | ErrorKind::Unsupported
            | ErrorKind::NeedsContext
            | ErrorKind::Undeclared
            | ErrorKind::NotationNotEnumerated
            | ErrorKind::NoSingleValue
            | ErrorKind::NoCounterpart => Subject::Value,
        };
        BrokenRule {
            facet,
            index: self.cause.and_then(Cause::index),
            simple_type: &self.simple_type,
            subject,
        }
    }

    /// The clause for an error that holds nothing more than its kind.
    fn usual(&self) -> &'static str {
        let is_union = self.simple_type.variety() == Some(Variety::Union);
        match self.kind {
            ErrorKind::Lexical if is_union => "no member type of the union accepts the literal",
            ErrorKind::Lexical => "the datatype has no such literal",
            ErrorKind::ValueSpace if is_union => "no member type of the union has the value",
            ErrorKind::ValueSpace => "the datatype has no such value",
            // An error of these kinds holds its facet, its limit or what is not declared.
            ErrorKind::Facet | ErrorKind::Unsupported | ErrorKind::NeedsContext | ErrorKind::Undeclared => "the crate knows no reason",
            ErrorKind::NotationNotEnumerated => "only a restriction with an enumeration has literals",
            ErrorKind::NoCanonicalForm if is_union => "an earlier member type reads the canonical representation as another value",
            ErrorKind::NoCanonicalForm => "XML Schema defines no canonical representation for the datatype",
            ErrorKind::NoSingleValue => "the literal stands for several values",
            ErrorKind::NoCounterpart => "the other type cannot hold the value",
        }
    }
}

/// Writes the value for a message. A bound has its canonical representation under the primitive datatype, which is cut when it is
/// long. Every other value is written as in a schema document.
impl fmt::Display for SingleValue<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SingleValue::Number(number) => fmt::Display::fmt(number, f),
            SingleValue::Bound(bound) => fmt::Display::fmt(&Excerpt(bound.get()), f),
            SingleValue::Timezone(explicit_timezone) => f.write_str(explicit_timezone.name()),
            SingleValue::WhiteSpace(white_space) => f.write_str(white_space.name()),
        }
    }
}

/// The numbers of a built-in datatype that has a bound.
enum Range<'a> {
    /// Those from the first one to the second one.
    Between(&'a Value, &'a Value),
    /// Those from this one on.
    From(&'a Value),
    /// Those up to this one.
    UpTo(&'a Value),
}

/// Writes the range behind the word "integer".
impl fmt::Display for Range<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Range::Between(smallest, largest) => write!(f, "from {smallest} to {largest}"),
            Range::From(smallest) => write!(f, "of at least {smallest}"),
            Range::UpTo(largest) => write!(f, "of at most {largest}"),
        }
    }
}

/// Writes the clause, as in "February 2002 has 28 days".
impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.cause {
            Some(Cause::Grammar(reason)) => fmt::Display::fmt(&reason, f),
            Some(Cause::Value(requirement)) => fmt::Display::fmt(&requirement, f),
            Some(Cause::Declaration(declaration)) if self.kind == ErrorKind::NeedsContext => {
                write!(f, "no context says whether {declaration} is declared")
            }
            Some(Cause::Declaration(declaration)) => write!(f, "{declaration} is not declared"),
            Some(Cause::Facet(facet, _)) => fmt::Display::fmt(&self.broken_rule(facet), f),
            Some(Cause::Incomparable(facet)) => {
                write!(f, "{}, which cannot be compared with the value", self.broken_rule(facet))
            }
            Some(Cause::Limit(limit)) => f.write_str(limit.clause()),
            Some(Cause::OtherMemberType(_)) => {
                f.write_str("an assertion refuses the value under one member type of an item, and another member type can have the item")
            }
            #[cfg(feature = "assertions")]
            Some(cause @ Cause::RaisedError(code, _)) => {
                let assertions = self.simple_type.facets().assertions();
                let assertion = cause.index().and_then(|index| assertions.get(index));
                fmt::Display::fmt(&FailedTest { assertion, code }, f)
            }
            #[cfg(feature = "assertions")]
            Some(Cause::NoCurrentTime) => f.write_str("an assertion asks for the current time, which neither the context nor a clock tells"),
            None => match self.range() {
                Some(range) => write!(f, "the number is not an integer {range}"),
                None => f.write_str(self.usual()),
            },
        }
    }
}
