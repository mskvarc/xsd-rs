//! The facet `assertions` (XSD 1.1 Part 2 section 4.3.13).

mod definition;
mod environment;
mod limits;
mod outcome;
mod representation;

use crate::facet::built;
use xsd_rs::{SimpleType, definition::Assertion, error::ErrorKind, facet::FacetKind};

/// The namespace of the datatypes.
const XS: &str = "http://www.w3.org/2001/XMLSchema";

/// The assertion of a test in which `xs` stands for the namespace of the datatypes.
fn test(expression: &str) -> Assertion {
    Assertion::new(expression).namespace("xs", XS)
}

/// The restriction of a base type by one test.
#[track_caller]
fn asserted(base: impl Into<SimpleType>, expression: &str) -> SimpleType {
    built(base.into().restrict().assertion(test(expression)))
}

/// Whether the assertions of a datatype hold for a literal that nothing else refuses, or the kind of the error when nobody can
/// tell. Checking and reading the literal give the same answer.
#[track_caller]
fn answer(simple_type: &SimpleType, literal: &str) -> Result<bool, ErrorKind> {
    let read = simple_type.parse(literal).map(|_| ());
    assert_eq!(simple_type.validate(literal), read, "{literal:?} as {simple_type}");
    let Err(error) = read else { return Ok(true) };
    assert_eq!((error.simple_type(), error.position()), (simple_type, None), "{literal:?} as {simple_type}");
    if error.is_violation() {
        assert_eq!((error.kind(), error.facet()), (ErrorKind::Facet, Some(FacetKind::Assertions)), "{literal:?}");
        return Ok(false);
    }
    assert_eq!(error.facet(), None, "{literal:?} as {simple_type}");
    Err(error.kind())
}
