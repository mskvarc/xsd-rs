//! The message of an [`Error`].

use crate::{
    Error,
    SimpleType,
    error::{ErrorKind, cause::Cause},
    name::QName,
    simple_type::description::{InSentence, has_name},
};
use core::fmt;

impl Error {
    /// Writes the place in the literal, and nothing where no single place is at fault.
    pub(crate) fn write_place(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.position(), self.item_range()) {
            (Some(position), _) => write!(f, " at byte {position}"),
            (None, Some(item)) => write!(f, " in the item at byte {}", item.start),
            (None, None) => Ok(()),
        }
    }
}

/// Writes what is not possible, the place in the literal and the reason, as in "not an xs:date at byte 8, because February
/// 2002 has 28 days". A datatype without a name is described, as in "not allowed by a restriction of xs:integer, because the
/// largest value is 100".
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let is_about_two_values = self.place.cause().is_some_and(Cause::is_about_two_values);
        let leaves_value_open = self.place.cause().is_some_and(Cause::leaves_value_open);
        let has_name = has_name(&self.simple_type);
        let subject = match self.kind {
            ErrorKind::Lexical | ErrorKind::Facet | ErrorKind::ValueSpace | ErrorKind::Undeclared if has_name => "not",
            ErrorKind::Lexical | ErrorKind::Facet | ErrorKind::ValueSpace | ErrorKind::Undeclared => "not allowed by",
            ErrorKind::Unsupported if has_name => "unsupported",
            ErrorKind::Unsupported => "unsupported by",
            ErrorKind::NotationNotEnumerated => "no literal of",
            ErrorKind::NoCanonicalForm if !leaves_value_open => "no canonical representation under",
            ErrorKind::NeedsContext | ErrorKind::NoCanonicalForm if has_name => "undecided",
            ErrorKind::NeedsContext | ErrorKind::NoCanonicalForm => "undecided for",
            ErrorKind::NoSingleValue => "no single value of",
            ErrorKind::NoCounterpart if is_about_two_values => "no time between two values of",
            ErrorKind::NoCounterpart => "no exact counterpart of",
        };
        f.write_str(subject)?;
        if has_name && (self.is_violation() || self.kind == ErrorKind::NoCounterpart && !is_about_two_values) {
            write!(f, " {}", article(&self.simple_type))?;
        }
        write!(f, " {}", InSentence(&self.simple_type))?;
        self.write_place(f)?;
        write!(f, ", because {}", self.reason())
    }
}

/// The article before the name of a datatype.
///
/// The name starts with `xs:`, unless the datatype is a definition. A name in a namespace is read from its local part on, so no
/// letter there tells more than "a" does.
fn article(simple_type: &SimpleType) -> &'static str {
    let vowels = ['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U'];
    let starts_with_vowel = |name: &QName| name.namespace().is_none() && name.local_part().starts_with(vowels);
    if simple_type.name().is_none_or(starts_with_vowel) { "an" } else { "a" }
}
