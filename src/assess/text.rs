//! The text of a value, and what the text says about the value.

use crate::{
    Error,
    SimpleType,
    Value,
    assess::{
        call::Environment,
        literal::{Reading, ask_facets, assess_union},
    },
    error::ErrorKind,
    facet::Variety,
    value::{
        assessed::Assessed,
        text::{Text, joined},
    },
};
use alloc::{
    borrow::Cow,
    string::{String, ToString},
};

/// Whether the value with these items is a text or a list of texts, which has one literal alone.
pub(super) fn has_one_literal(items: &[Value]) -> bool {
    items.iter().all(|item| item.as_text().is_some())
}

/// Reads the one literal of a text, or of a list of texts, under a union. `None` for any other value, for a datatype that is not
/// a union, and when the literal has no value or another one.
///
/// An assertion sees the active basic member of the value, which is the first member type that accepts the literal (XSD 1.1 Part
/// 2 section 4.3.13.3). That member type can read another value, as `xs:integer` reads a number from the text `1`. No literal
/// says then which member type has the text. The text is still in the union, because it is in the value space of a member type
/// (section 2.4.1.3).
///
/// # Errors
///
/// Returns an error that is not a violation when a member type cannot decide whether it accepts the literal.
pub(super) fn read_text(simple_type: &SimpleType, items: &[Value], environment: Environment<'_>) -> Result<Option<Reading>, Error> {
    if simple_type.variety() != Some(Variety::Union) || !has_one_literal(items) {
        return Ok(None);
    }
    let literal = joined(items.iter().map(|item| Ok(item.to_string())))?;
    let below = assess_union(simple_type, simple_type.member_types(), &literal, environment);
    match ask_facets(simple_type, &literal, below) {
        // Two texts are identical when they are equal.
        Ok(reading) => Ok(Some(reading).filter(|reading| reading.value.items() == items)),
        Err(error) if error.is_violation() => Ok(None),
        Err(error) => Err(error),
    }
}

/// Checks the literals of a value against the facets that hold for a literal (XSD 1.1 Part 2 section 4.3.5.5).
///
/// A text has one literal alone, and so has a list of texts. A value of another kind can have several, so the answer stays open
/// when a facet refuses the canonical one.
pub(super) fn check_text(assessed: Assessed<'_>) -> Result<(), Error> {
    let facets = assessed.simple_type().facets();
    let is_text = has_one_literal(assessed.items());
    // Only a pattern looks at the literal of a list, of a union and of a value that is not a text.
    let is_value = is_text && assessed.simple_type().variety() == Some(Variety::Atomic);
    if !facets.has_given_pattern() && !is_value {
        return Ok(());
    }
    let only_text = if let [atomic] = assessed.items() { atomic.as_text() } else { None };
    let text = match only_text {
        Some(text) => Cow::Borrowed(text),
        None => Cow::Owned(text_of(assessed)?),
    };
    let kind = if is_text { ErrorKind::ValueSpace } else { ErrorKind::NoCanonicalForm };
    facets.check_literal(&text).map_err(|cause| Error::because(kind, assessed.simple_type(), cause))
}

/// The canonical representation of a value under the member types that have it, with one space between two items.
pub(super) fn text_of(assessed: Assessed<'_>) -> Result<String, Error> {
    let texts = assessed.items().iter().enumerate().map(|(index, item)| {
        let writing_type = assessed.writing_type(index);
        Text::new(writing_type.nearest_built_in(), item)
            .canonical_text()
            .map_err(|error| error.named(writing_type))
    });
    joined(texts)
}

#[cfg(test)]
mod tests;
