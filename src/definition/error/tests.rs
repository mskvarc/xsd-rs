use crate::{
    Datatype,
    Error,
    definition::{DefinitionError, DefinitionErrorKind, constraint::Constraint},
    error::{ErrorKind, Limit},
    facet::FacetKind,
};
use alloc::string::ToString;

/// The error for a value that the base type `xs:decimal` refuses with an error of this kind.
fn of_value(facet: FacetKind, kind: ErrorKind) -> DefinitionError {
    DefinitionError::of_value(facet, Error::new(kind, Datatype::Decimal))
}

#[test]
fn a_value_that_a_pattern_hides_breaks_no_rule() {
    let refused = |kind| of_value(FacetKind::Enumeration, kind);
    assert!(!refused(ErrorKind::NoCanonicalForm).is_violation());
    assert!(refused(ErrorKind::ValueSpace).is_violation());
    assert!(refused(ErrorKind::Undeclared).is_violation());
    assert!(DefinitionError::of_type(Constraint::RestrictionBase).is_violation());
    assert!(!refused(ErrorKind::NeedsContext).is_violation());
    assert!(!DefinitionError::of_limit(None, Limit::Nesting).is_violation());
}

#[test]
fn a_value_that_nobody_can_decide_about_has_a_kind_of_its_own() {
    assert_eq!(
        of_value(FacetKind::Enumeration, ErrorKind::NeedsContext).kind(),
        DefinitionErrorKind::NeedsContext
    );
    let beyond = Error::unsupported(Datatype::Date, Limit::Year);
    let error = DefinitionError::of_value(FacetKind::MaxInclusive, beyond);
    assert_eq!((error.kind(), error.limit()), (DefinitionErrorKind::Unsupported, Some(Limit::Year)));
    assert_eq!(
        error.to_string(),
        "the facet maxInclusive is unsupported, because the year does not fit 32 bits"
    );
}

#[test]
fn a_message_names_one_of_several_parts() {
    let refused = of_value(FacetKind::Enumeration, ErrorKind::Lexical);
    let third = refused.clone().of_part(2, 5);
    assert_eq!(third.index(), Some(2));
    assert_eq!(third.to_string(), "enumerated value 3 is refused, because the datatype has no such literal");
    let only = refused.of_part(0, 1);
    assert_eq!(only.index(), Some(0));
    assert_eq!(only.to_string(), "the facet enumeration is refused, because the datatype has no such literal");
}
