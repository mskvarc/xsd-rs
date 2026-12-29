//! Literals from a form, a request and an XML document.

use crate::Outcome;
use std::{error, fmt};
use xsd_rs::{Datatype, Error, error::ErrorKind};

/// What to tell a person whose date is refused.
fn explain(literal: &str) -> Option<String> {
    let error = Datatype::Date.validate(literal).err()?;
    let rest = error.position().and_then(|position| literal.get(position..));
    Some(match rest {
        Some(rest) if !rest.is_empty() => format!("{error}. The fault starts at `{rest}`."),
        Some(_) | None => format!("{error}."),
    })
}

/// A date is checked, and the message has the reason and the place.
pub(crate) fn a_date_is_checked_with_a_helpful_message() -> Outcome {
    Datatype::Date.validate("2002-10-10")?;
    assert_eq!(
        explain("2002-02-30").as_deref(),
        Some("not an xs:date at byte 8, because February 2002 has 28 days. The fault starts at `30`.")
    );
    Ok(())
}

/// Why a request is refused.
#[derive(Debug)]
enum Refusal {
    /// No datatype has the IRI.
    UnknownDatatype,
    /// The text is no literal of the datatype.
    Literal(Error),
}

impl From<Error> for Refusal {
    fn from(error: Error) -> Refusal {
        Refusal::Literal(error)
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::UnknownDatatype => f.write_str("no such datatype"),
            Refusal::Literal(error) => error.fmt(f),
        }
    }
}

impl error::Error for Refusal {}

/// The canonical spelling of a text under the datatype with this IRI.
fn canonical(datatype: &str, text: &str) -> Result<String, Refusal> {
    let datatype = Datatype::from_iri(datatype).ok_or(Refusal::UnknownDatatype)?;
    Ok(datatype.canonicalize(text)?.into_owned())
}

/// A request names a datatype by its IRI, and the answer is the canonical spelling.
pub(crate) fn a_request_is_answered_with_the_canonical_spelling() -> Outcome {
    assert_eq!(canonical("http://www.w3.org/2001/XMLSchema#decimal", "+1.50")?, "1.5");
    let refused = canonical("http://www.w3.org/2001/XMLSchema#boolean", "yes");
    assert!(matches!(refused, Err(Refusal::Literal(_))));
    let unknown = canonical("http://example.org/colour", "red");
    assert!(matches!(unknown, Err(Refusal::UnknownDatatype)));
    Ok(())
}

/// The text of an attribute may have whitespace that the literal does not allow.
pub(crate) fn an_attribute_is_read_with_its_whitespace() -> Outcome {
    let attribute = "\n    2002-10-10\n  ";
    assert!(Datatype::Date.parse(attribute).is_err());
    let literal = Datatype::Date.normalize_white_space(attribute);
    assert_eq!(Datatype::Date.parse(&literal)?.to_string(), "2002-10-10");
    Ok(())
}

/// Two spellings that surprise. `-0` is an `xs:unsignedByte`, and `5` is an `xs:double` in another spelling than the
/// canonical one.
pub(crate) fn a_spelling_is_explained() -> Outcome {
    assert_eq!(Datatype::UnsignedByte.canonicalize("-0")?, "0");
    assert_eq!(xsd_rs::parse::<u8>("-0")?, 0);
    let refused = Datatype::UnsignedByte.validate("-1").map_err(|error| error.kind());
    assert_eq!(refused, Err(ErrorKind::Lexical));

    assert!(Datatype::Double.validate("5").is_ok());
    assert_eq!(Datatype::Double.canonicalize("5")?, "5.0E0");
    Ok(())
}
