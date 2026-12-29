//! The functions on nodes (XQuery 1.0 and XPath 2.0 Functions and Operators sections 14 and 15.5.2 to 15.5.7).
//!
//! No node exists. So the only argument for a node parameter is the empty sequence, and a function that needs a node as the
//! context item ends with an error.

use crate::{
    Datatype,
    uri::AnyUri,
    xpath::{
        casts,
        error_code::ErrorCode,
        evaluator::{Evaluation, Outcome},
        failure::Failure,
        functions::{Function, OPTIONAL_NODE, OPTIONAL_STRING, OPTIONAL_VALUE, STRINGS, one, two, zero},
        item::{AtomicType, Item},
        sequence::Sequence,
        sequence_type::{ItemType, SequenceType},
    },
};
use alloc::string::String;
use iri_rs::IriRef;

/// `node()`.
const NODE: SequenceType = SequenceType::one(ItemType::Node);

/// A document cannot be retrieved (XQuery 1.0 and XPath 2.0 Functions and Operators appendix C).
const NO_DOCUMENT: ErrorCode = ErrorCode::new(*b"FODC0002");
/// No collection has this name.
const NO_COLLECTION: ErrorCode = ErrorCode::new(*b"FODC0004");
/// The argument of `fn:doc` or `fn:doc-available` is not a URI.
const INVALID_URI: ErrorCode = ErrorCode::new(*b"FODC0005");

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    zero("name", context_node),
    one("name", [OPTIONAL_NODE], |_, _| Ok(Item::text(String::new()).into())),
    zero("local-name", context_node),
    one("local-name", [OPTIONAL_NODE], |_, _| Ok(Item::text(String::new()).into())),
    zero("namespace-uri", context_node),
    one("namespace-uri", [OPTIONAL_NODE], |_, _| {
        Ok(Item::new(AnyUri::from_checked(String::new()), AtomicType::ANY_URI).into())
    }),
    zero("number", |evaluation| {
        let item = evaluation.context_item()?;
        number(evaluation, Some(item))
    }),
    one("number", [OPTIONAL_VALUE], |evaluation, argument| number(evaluation, argument.into_item(0))),
    one("lang", [OPTIONAL_STRING], |evaluation, _| context_node(evaluation)),
    two("lang", [OPTIONAL_STRING, NODE], |_, _, _| Err(ErrorCode::TYPE.into())),
    zero("root", context_node),
    one("root", [OPTIONAL_NODE], |_, _| Ok(Sequence::EMPTY)),
    one("id", [STRINGS], |evaluation, _| context_node(evaluation)),
    two("id", [STRINGS, NODE], |_, _, _| Err(ErrorCode::TYPE.into())),
    one("element-with-id", [STRINGS], |evaluation, _| context_node(evaluation)),
    two("element-with-id", [STRINGS, NODE], |_, _, _| Err(ErrorCode::TYPE.into())),
    one("idref", [STRINGS], |evaluation, _| context_node(evaluation)),
    two("idref", [STRINGS, NODE], |_, _, _| Err(ErrorCode::TYPE.into())),
    one("doc", [OPTIONAL_STRING], |evaluation, argument| {
        if argument.is_empty() {
            return Ok(Sequence::EMPTY);
        }
        check_uri(evaluation, &argument)?;
        Err(NO_DOCUMENT.into())
    }),
    one("doc-available", [OPTIONAL_STRING], |evaluation, argument| {
        check_uri(evaluation, &argument)?;
        Ok(false.into())
    }),
    zero("collection", |_| Ok(Sequence::EMPTY)),
    one("collection", [OPTIONAL_STRING], |_, argument| {
        // The default collection is empty, and no other one exists (XSD 1.1 Part 1 section 3.13.4.2).
        if argument.is_empty() {
            Ok(Sequence::EMPTY)
        } else {
            Err(NO_COLLECTION.into())
        }
    }),
];

/// The result of a function that needs a node as the context item, which is always an error.
pub(super) fn context_node<'a>(evaluation: &mut Evaluation<'a>) -> Outcome<'a> {
    evaluation.context_item()?;
    Err(ErrorCode::TYPE.into())
}

/// `fn:number` (section 14.4). The result is NaN when the item cannot be cast to `xs:double`, or when there is none.
fn number<'a>(evaluation: &mut Evaluation<'a>, item: Option<Item<'a>>) -> Outcome<'a> {
    let number = item.map(|item| casts::cast(item, AtomicType::BuiltIn(Datatype::Double), evaluation.budget()));
    match number {
        Some(Ok(number)) => Ok(number.into()),
        Some(Err(Failure::Error(_))) | None => Ok(Item::from(f64::NAN).into()),
        Some(Err(failure)) => Err(failure),
    }
}

/// Checks that the name of a document is a URI reference, as `fn:doc` and `fn:doc-available` require (sections 15.5.4 and
/// 15.5.5).
fn check_uri(evaluation: &mut Evaluation<'_>, argument: &Sequence<'_>) -> Result<(), Failure> {
    let name = argument.text();
    evaluation.budget().read(name.len())?;
    IriRef::parse(name).map(|_| ()).map_err(|_| INVALID_URI.into())
}
