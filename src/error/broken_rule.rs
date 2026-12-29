//! The rule of a facet that a literal or a value breaks, in words for somebody who does not know the facets.

use crate::{
    Primitive,
    SimpleType,
    error::excerpt::{Listed, Quoted, are_short},
    facet::{ExplicitTimezone, FacetKind, Variety, fixable_facets::SingleValue},
};
use core::fmt;

/// The rule that `facet` of a datatype has, and what broke it.
pub(super) struct BrokenRule<'a> {
    /// The facet that refused.
    pub(super) facet: FacetKind,
    /// The place of the pattern or the assertion that refused among those of the datatype. `None` for every other facet.
    pub(super) index: Option<usize>,
    /// The datatype with the facet.
    pub(super) simple_type: &'a SimpleType,
    /// What the facet looked at.
    pub(super) subject: Subject,
}

/// What a facet looked at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Subject {
    /// The literal as given.
    Literal,
    /// The value.
    Value,
    /// The text that would be the canonical representation of the value.
    CanonicalRepresentation,
}

impl BrokenRule<'_> {
    /// Writes how long a value has to be. The unit is that of the datatype (XSD 1.1 Part 2 section 4.3.1.1).
    fn write_length(&self, f: &mut fmt::Formatter<'_>, limit: &str, length: &SingleValue<'_>) -> fmt::Result {
        let unit = match (self.simple_type.variety(), self.simple_type.primitive()) {
            (Some(Variety::List), _) => "items",
            (_, Some(Primitive::HexBinary | Primitive::Base64Binary)) => "octets",
            (_, _) => "characters",
        };
        write!(f, "the number of {unit} has to be {limit}{length}")
    }

    /// Writes the pattern that the subject does not match.
    fn write_pattern(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.index.and_then(|index| self.simple_type.facets().patterns().get(index)) {
            Some(pattern) => write!(f, "{} does not match the pattern {}", self.subject, Quoted(pattern)),
            None => self.write_name(f),
        }
    }

    /// Writes which values are allowed.
    fn write_enumeration(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let subject = self.subject;
        let Some(values) = self.simple_type.facets().enumeration() else {
            return self.write_name(f);
        };
        // This text can be that of an enumerated value, and it is still another value that it is read as.
        if subject == Subject::CanonicalRepresentation {
            return write!(f, "{subject} stands for a value that the enumeration does not have");
        }
        match values {
            [] => f.write_str("no value is allowed"),
            [value] => write!(f, "{subject} is not {}", Quoted(value)),
            _ if !are_short(values.iter()) => write!(f, "{subject} is none of the {} values allowed", values.len()),
            [first, second] => write!(f, "{subject} is neither {} nor {}", Quoted(first), Quoted(second)),
            _ => write!(f, "{subject} is none of {}", Listed(values.iter())),
        }
    }

    /// Writes the test that is false.
    #[cfg(feature = "assertions")]
    fn write_assertion(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.index.and_then(|index| self.simple_type.facets().assertions().get(index)) {
            Some(assertion) => write!(f, "{} does not pass the test {}", self.subject, Quoted(assertion.test())),
            None => self.write_name(f),
        }
    }

    /// Writes the name of the facet alone, where nothing says which value of it refused.
    fn write_name(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the facet {} does not allow {}", self.facet, self.subject)
    }
}

/// Writes the rule, as in "the largest value is 100".
impl fmt::Display for BrokenRule<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = self.simple_type.facets().single_value(self.facet);
        match (self.facet, value) {
            (FacetKind::MaxInclusive, Some(bound)) => write!(f, "the largest value is {bound}"),
            (FacetKind::MinInclusive, Some(bound)) => write!(f, "the smallest value is {bound}"),
            (FacetKind::MaxExclusive, Some(bound)) => write!(f, "every value is below {bound}"),
            (FacetKind::MinExclusive, Some(bound)) => write!(f, "every value is above {bound}"),
            (FacetKind::Length, Some(length)) => self.write_length(f, "", &length),
            (FacetKind::MinLength, Some(length)) => self.write_length(f, "at least ", &length),
            (FacetKind::MaxLength, Some(length)) => self.write_length(f, "at most ", &length),
            (FacetKind::TotalDigits, Some(digits)) => write!(f, "the number of digits has to be at most {digits}"),
            (FacetKind::FractionDigits, Some(digits)) => write!(f, "the number of digits after the point has to be at most {digits}"),
            (FacetKind::ExplicitTimezone, Some(SingleValue::Timezone(ExplicitTimezone::Required))) => f.write_str("a time zone offset is required"),
            (FacetKind::ExplicitTimezone, Some(SingleValue::Timezone(ExplicitTimezone::Prohibited))) => f.write_str("a time zone offset is not allowed"),
            (FacetKind::WhiteSpace, _) => write!(f, "{} has whitespace that is not normalized", self.subject),
            (FacetKind::Pattern, _) => self.write_pattern(f),
            (FacetKind::Enumeration, _) => self.write_enumeration(f),
            #[cfg(feature = "assertions")]
            (FacetKind::Assertions, _) => self.write_assertion(f),
            #[cfg(not(feature = "assertions"))]
            (FacetKind::Assertions, _) => self.write_name(f),
            (FacetKind::ExplicitTimezone, Some(_))
            | (
                FacetKind::MaxInclusive
                | FacetKind::MinInclusive
                | FacetKind::MaxExclusive
                | FacetKind::MinExclusive
                | FacetKind::Length
                | FacetKind::MinLength
                | FacetKind::MaxLength
                | FacetKind::TotalDigits
                | FacetKind::FractionDigits
                | FacetKind::ExplicitTimezone,
                None,
            ) => self.write_name(f),
        }
    }
}

/// Writes the subject of a sentence.
impl fmt::Display for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Subject::Literal => "the literal",
            Subject::Value => "the value",
            Subject::CanonicalRepresentation => "the canonical representation",
        })
    }
}
