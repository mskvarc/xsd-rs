//! The constraining facets, as a definition gives them.

#[cfg(feature = "assertions")]
mod applicability;
#[cfg(feature = "assertions")]
mod bounds;
mod digits;
mod enumeration;
mod explicit_timezone;
mod length;
#[cfg(feature = "patterns")]
mod pattern;
mod usage;
mod white_space;

use std::error::Error as _;
use xsd_rs::{
    Context,
    Datatype,
    Error,
    SimpleType,
    definition::{DefinitionError, DefinitionErrorKind, Restriction},
    error::ErrorKind,
    facet::FacetKind,
    name::QName,
};

/// The datatype of a restriction that has to be accepted.
#[track_caller]
pub(crate) fn built(restriction: Restriction<'_>) -> SimpleType {
    restriction.build().unwrap_or_else(|error| panic!("{error}, by {:?}", error.source()))
}

/// The error of a restriction that has to be refused.
#[track_caller]
pub(crate) fn refusal(restriction: Restriction<'_>) -> DefinitionError {
    match restriction.build() {
        Ok(simple_type) => panic!("{simple_type:?} is accepted"),
        Err(error) => error,
    }
}

/// Why the base type refuses a value in the restriction that has this error.
pub(crate) fn source(error: &DefinitionError) -> &Error {
    let source = error.source().and_then(|source| source.downcast_ref());
    source.unwrap_or_else(|| panic!("{error} has no source"))
}

/// Asserts that a restriction breaks the Schema Component Constraint `code`, by the facet named.
#[track_caller]
pub(crate) fn assert_breaks(code: &str, kind: DefinitionErrorKind, facet: FacetKind, restriction: Restriction<'_>) {
    let error = refusal(restriction);
    assert_eq!((error.kind(), error.facet(), error.code()), (kind, Some(facet), Some(code)));
    assert!(error.is_violation());
    assert_eq!((error.index().is_some(), error.limit()), (facet == FacetKind::Enumeration, None));
}

/// Asserts that each text is a literal of the datatype and has a value in it.
#[track_caller]
pub(crate) fn assert_valid(simple_type: &SimpleType, literals: &[&str]) {
    for literal in literals {
        assert_eq!(simple_type.validate(literal), Ok(()), "{literal:?} as {simple_type}");
        let value = simple_type.parse(literal).unwrap_or_else(|error| panic!("{literal:?} is {error}"));
        assert_ne!(simple_type.contains(&value), Ok(false), "{literal:?} as {simple_type}");
    }
}

/// Asserts that the facet refuses each text, and that the error names the datatype itself.
#[track_caller]
pub(crate) fn assert_refused_by(simple_type: &SimpleType, facet: FacetKind, literals: &[&str]) {
    for literal in literals {
        let error = simple_type.validate(literal).expect_err(literal);
        assert_eq!((error.kind(), error.facet()), (ErrorKind::Facet, Some(facet)), "{literal:?} as {simple_type}");
        assert_eq!((error.simple_type(), error.position()), (simple_type, None), "{literal:?} as {simple_type}");
        assert_eq!(simple_type.parse(literal).as_ref(), Err(&error), "{literal:?} as {simple_type}");
    }
}

/// The notations and the prefix that the tests of names use.
pub(crate) fn names() -> Context<'static> {
    let name = |local_part| QName::new("http://example.org/", local_part).unwrap();
    let context = Context::new().namespace("p", "http://example.org/");
    context.notation(name("gif")).notation(name("png"))
}

/// The datatypes that are not special.
pub(crate) fn datatypes() -> impl Iterator<Item = Datatype> {
    Datatype::all().into_iter().filter(|datatype| !datatype.is_special())
}
