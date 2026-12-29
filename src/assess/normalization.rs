//! The whitespace of a literal, which a document can write in more ways than a datatype allows.

use crate::{
    SimpleType,
    assess::{call::Environment, literal::read},
    error::ErrorKind,
};
use alloc::borrow::Cow;

/// The text as the facet `whiteSpace` leaves it. For a union that is the facet of the active basic member (XSD 1.1 Part 1 section
/// 3.1.4). `None` when no member type accepts the result.
///
/// A member type that cannot decide ends the search too, so the literal gives its error afterwards. A member type can refuse the
/// result only because a name in it is not declared. Its text counts when no other member type accepts one.
pub(crate) fn normalize<'l>(simple_type: &SimpleType, text: &'l str, environment: Environment<'_>) -> Option<Cow<'l, str>> {
    if let Some(white_space) = simple_type.facets().white_space() {
        return Some(white_space.normalize(text));
    }
    let mut undeclared = None;
    for member_type in simple_type.member_types() {
        let Some(normalized) = normalize(member_type, text, environment) else {
            continue;
        };
        match read(member_type, &normalized, environment) {
            Err(error) if error.kind() == ErrorKind::Undeclared => {
                undeclared.get_or_insert(normalized);
            }
            Err(error) if error.is_violation() => {}
            Ok(_) | Err(_) => return Some(normalized),
        }
    }
    undeclared
}
