//! Terms of an RDF graph.

use crate::Outcome;
use iri_rs::Iri;
use std::{fmt, ptr};
use xsd_rs::{Datatype, Error, TypedValue, XsdType, literal::Lexical, text::XmlString};

/// A literal of a graph.
#[derive(Clone, Debug)]
enum Literal {
    /// A literal of a datatype that this program understands.
    Known(TypedValue),
    /// A text with a datatype that it does not understand.
    Other(String, Iri),
}

impl Literal {
    /// Reads a text with the IRI of its datatype.
    fn read(text: &str, datatype: Iri) -> Result<Literal, Error> {
        match Datatype::from_iri(&datatype) {
            Some(known) => known.parse_typed(text).map(Literal::Known),
            None => Ok(Literal::Other(text.to_owned(), datatype)),
        }
    }
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Literal::Known(typed) => write!(f, "\"{typed}\"^^<{}>", typed.nearest_built_in().iri()),
            Literal::Other(text, datatype) => write!(f, "\"{text}\"^^<{datatype}>"),
        }
    }
}

/// A literal keeps its value and its datatype, prints both, and reads back.
pub(crate) fn a_literal_keeps_its_datatype() -> Outcome {
    let datatype: Iri = "http://www.w3.org/2001/XMLSchema#yearMonthDuration".parse()?;
    let literal = Literal::read("P0Y", datatype.clone())?;
    assert_eq!(literal.to_string(), "\"P0M\"^^<http://www.w3.org/2001/XMLSchema#yearMonthDuration>");
    let Literal::Known(typed) = Literal::read("P0M", datatype)? else {
        return Err("the datatype is known".into());
    };
    assert_eq!(typed.nearest_built_in(), Datatype::YearMonthDuration);

    let other = Literal::read("red", "http://example.org/colour".parse()?)?;
    assert_eq!(other.to_string(), "\"red\"^^<http://example.org/colour>");
    Ok(())
}

/// The IRI of the datatype of a Rust type, and a text in that datatype.
fn literal_of<T: XsdType>(value: T) -> (Iri<&'static str>, String) {
    let typed: TypedValue = value.into();
    (T::DATATYPE.iri(), typed.to_string())
}

/// A field of a struct becomes a literal and comes back.
pub(crate) fn a_rust_value_becomes_a_literal() -> Outcome {
    let (datatype, text) = literal_of(200_u8);
    assert_eq!(datatype, "http://www.w3.org/2001/XMLSchema#unsignedByte");
    assert_eq!(text, "200");
    assert_eq!(xsd_rs::parse::<u8>(&text)?, 200);
    Ok(())
}

/// A string is checked and used without a copy.
pub(crate) fn a_string_is_borrowed() -> Outcome {
    let document = String::from("a long text");
    let literal = Lexical::<XmlString>::new(&document)?;
    assert!(ptr::eq(literal.as_str(), document.as_str()));
    Ok(())
}
