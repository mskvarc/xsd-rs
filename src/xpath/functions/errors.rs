//! `fn:error` and `fn:trace` (XQuery 1.0 and XPath 2.0 Functions and Operators sections 3 and 4).

use crate::{
    Datatype,
    Value,
    xpath::{
        error_code::ErrorCode,
        evaluator::{Evaluation, Outcome},
        failure::Failure,
        functions::{Function, ITEMS, OPTIONAL_NAME, STRING, one, three, two, zero},
        item::Item,
        sequence::Sequence,
        sequence_type::{ItemType, SequenceType},
    },
};
use alloc::boxed::Box;

/// `xs:QName`.
const NAME: SequenceType = SequenceType::one(ItemType::of(Datatype::QName));

/// The error of a call of `fn:error` without a name (XQuery 1.0 and XPath 2.0 Functions and Operators appendix C).
const UNIDENTIFIED: ErrorCode = ErrorCode::new(*b"FOER0000");

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    zero("error", |_| Err(UNIDENTIFIED.into())),
    one("error", [NAME], raise),
    two("error", [OPTIONAL_NAME, STRING], |evaluation, name, _| raise(evaluation, name)),
    three("error", [OPTIONAL_NAME, STRING, ITEMS], |evaluation, name, _, _| raise(evaluation, name)),
    // Nothing is traced, because a library must not write anywhere without being asked to.
    two("trace", [ITEMS, STRING], |_, value, _| Ok(value)),
];

/// `fn:error` (section 3). Raises the error with this name, or a general one for the empty sequence.
fn raise<'a>(evaluation: &mut Evaluation<'a>, name: Sequence<'a>) -> Outcome<'a> {
    let name = name.into_item(0);
    match name.as_ref().map(Item::value) {
        Some(Value::QName(name)) => {
            let length = name.namespace().map_or(0, str::len).saturating_add(name.local_part().len());
            evaluation.budget().build_text(length)?;
            Err(Failure::Raised(Box::new(name.clone())))
        }
        Some(_) | None => Err(UNIDENTIFIED.into()),
    }
}
