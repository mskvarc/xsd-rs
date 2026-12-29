//! The functions on names (XQuery 1.0 and XPath 2.0 Functions and Operators section 11).

use crate::{
    Datatype,
    Value,
    facet::WhiteSpace,
    name::{NcName, QName},
    uri::AnyUri,
    xml_chars::names,
    xpath::{
        error_code::ErrorCode,
        evaluator::{Evaluation, Outcome},
        functions::{Function, OPTIONAL_NAME, OPTIONAL_STRING, STRING, one, two},
        item::{AtomicType, Item},
        sequence::Sequence,
        sequence_type::{ItemType, SequenceType},
    },
};
use alloc::string::String;

/// `element()`. No item is an element, so a call with such a parameter ends with an error before the function is called.
const ELEMENT: SequenceType = SequenceType::one(ItemType::Node);

/// A text is not an `xs:QName`, or it has a prefix although the namespace is empty (XQuery 1.0 and XPath 2.0 Functions and
/// Operators appendix C).
const INVALID_NAME: ErrorCode = ErrorCode::new(*b"FOCA0002");

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    two("resolve-QName", [OPTIONAL_STRING, ELEMENT], |_, _, _| Err(ErrorCode::TYPE.into())),
    two("QName", [OPTIONAL_STRING, STRING], |evaluation, namespace, name| {
        qualified_name(evaluation, &namespace, &name)
    }),
    one("prefix-from-QName", [OPTIONAL_NAME], |evaluation, argument| {
        let name = argument.into_item(0);
        let Some(prefix) = name.as_ref().and_then(Item::prefix) else {
            return Ok(Sequence::EMPTY);
        };
        evaluation.budget().build_text(prefix.len())?;
        Ok(nc_name(prefix.clone()))
    }),
    one("local-name-from-QName", [OPTIONAL_NAME], |evaluation, argument| {
        part(evaluation, argument, QName::local_part, |part| nc_name(NcName::from_checked(part)))
    }),
    one("namespace-uri-from-QName", [OPTIONAL_NAME], |evaluation, argument| {
        part(
            evaluation,
            argument,
            |name| name.namespace().unwrap_or_default(),
            |part| Item::new(AnyUri::from_checked(part), AtomicType::ANY_URI).into(),
        )
    }),
    two("namespace-uri-for-prefix", [OPTIONAL_STRING, ELEMENT], |_, _, _| Err(ErrorCode::TYPE.into())),
    one("in-scope-prefixes", [ELEMENT], |_, _| Err(ErrorCode::TYPE.into())),
];

/// An `xs:NCName` with this value.
fn nc_name<'a>(name: NcName) -> Sequence<'a> {
    Item::new(name, AtomicType::BuiltIn(Datatype::NcName)).into()
}

/// A part of an argument of the type `xs:QName?`. `read` selects the part, and `make` turns it into the result. The empty
/// sequence stays empty.
fn part<'a>(evaluation: &mut Evaluation<'a>, argument: Sequence<'a>, read: fn(&QName) -> &str, make: fn(String) -> Sequence<'a>) -> Outcome<'a> {
    let name = argument.into_item(0);
    match name.as_ref().map(Item::value) {
        Some(Value::QName(name)) => {
            let part = read(name);
            evaluation.budget().build_text(part.len())?;
            Ok(make(part.into()))
        }
        Some(_) | None => Ok(Sequence::EMPTY),
    }
}

/// `fn:QName` (section 11.1.2).
fn qualified_name<'a>(evaluation: &mut Evaluation<'a>, namespace: &Sequence<'a>, name: &Sequence<'a>) -> Outcome<'a> {
    let (namespace, name) = (namespace.text(), name.text());
    evaluation.budget().build_text(namespace.len())?;
    evaluation.budget().build_text(name.len())?;
    let name = WhiteSpace::Collapse.normalize(name);
    let (prefix, local_part) = names::q_name(&name).map_err(|_| INVALID_NAME)?;
    if prefix.is_some() && namespace.is_empty() {
        return Err(INVALID_NAME.into());
    }
    let name = QName::new(namespace, local_part).map_err(|_| INVALID_NAME)?;
    let prefix = prefix.map(|prefix| NcName::from_checked(prefix.into()));
    Ok(Item::name(prefix, name).into())
}
