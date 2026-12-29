//! The search for the member type of a union that accepts a literal (XSD 1.1 Part 2 section 2.4.1.3).

use crate::{
    Error,
    SimpleType,
    error::ErrorKind,
    facet::{Variety, WhiteSpace},
    scan::fault::Expected,
};

/// The answer of the first member type that accepts a literal.
///
/// A member type that cannot decide ends the search, because the answer of a later one could be wrong. A member type can refuse
/// a literal only because a name in it is not declared. The literal is in its lexical space then. So the union gives that error
/// when no other member type accepts the literal.
pub(super) fn first_member<T>(
    union: &SimpleType,
    member_types: &[SimpleType],
    literal: &str,
    ask: impl Fn(&SimpleType, &str) -> Result<T, Error>,
) -> Result<T, Error> {
    let mut refusal = None;
    for member_type in member_types {
        match ask(member_type, literal) {
            Err(error) if error.is_violation() => keep_refusal(&mut refusal, member_type, error),
            answer => return answer,
        }
    }
    Err(refused_by_all(union, refusal, member_types, literal, ask))
}

/// The error for a literal that every member type refuses. `refusal` is the one of their errors that says more than that.
///
/// It is a function of its own, because unions can stand on each other in many levels, and each level takes from the stack what
/// the search needs.
#[cold]
#[inline(never)]
fn refused_by_all<T>(
    union: &SimpleType,
    refusal: Option<Error>,
    member_types: &[SimpleType],
    literal: &str,
    ask: impl Fn(&SimpleType, &str) -> Result<T, Error>,
) -> Error {
    if let Some(error) = refusal {
        error.named(union).without_place()
    } else if is_literal_within_white_space(member_types, literal, ask) {
        Error::because(ErrorKind::Lexical, union, Expected::WhiteSpace)
    } else {
        Error::new(ErrorKind::Lexical, union)
    }
}

/// Keeps the error of a member type when it says more than that no member type accepts the literal.
///
/// That is the first error for a name that is not declared, or else one for whitespace around the literal. A union among the
/// member types has asked its own ones about the whitespace.
#[cold]
#[inline(never)]
fn keep_refusal(kept: &mut Option<Error>, member_type: &SimpleType, error: Error) {
    let has_name = kept.as_ref().is_some_and(|kept| kept.kind() == ErrorKind::Undeclared);
    let is_of_union = || member_type.variety() == Some(Variety::Union) && error.reason().is_white_space_around();
    if !has_name && (error.kind() == ErrorKind::Undeclared || is_of_union()) {
        *kept = Some(error);
    }
}

/// Whether a text that every member type refuses is a literal of one of them with whitespace around it.
///
/// A union among the member types is left out, because it has answered this itself. So each member type is asked twice at most.
#[cold]
fn is_literal_within_white_space<T>(member_types: &[SimpleType], text: &str, ask: impl Fn(&SimpleType, &str) -> Result<T, Error>) -> bool {
    if !WhiteSpace::Collapse.trims(text) {
        return false;
    }
    let literal = WhiteSpace::Collapse.normalize(text);
    let mut collapsing = member_types
        .iter()
        .filter(|member_type| member_type.facets().white_space() == Some(WhiteSpace::Collapse));
    collapsing.any(|member_type| ask(member_type, &literal).map_or_else(|error| error.is_open(), |_| true))
}
