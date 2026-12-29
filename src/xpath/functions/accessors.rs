//! The accessors (XQuery 1.0 and XPath 2.0 Functions and Operators section 2).

use crate::xpath::{
    casts,
    evaluator::{Evaluation, Outcome},
    functions::{Function, ITEMS, OPTIONAL_NODE, nodes::context_node, one, zero},
    item::{AtomicType, Item},
    sequence::Sequence,
    sequence_type::{ItemType, SequenceType},
};
use alloc::string::String;

/// The functions of this file. No node exists, so the functions on nodes only ever get the empty sequence, and return it.
pub(super) const FUNCTIONS: &[Function] = &[
    one("node-name", [OPTIONAL_NODE], |_, _| Ok(Sequence::EMPTY)),
    one("nilled", [OPTIONAL_NODE], |_, _| Ok(Sequence::EMPTY)),
    zero("string", context_string),
    one("string", [SequenceType::optional(ItemType::Any)], |evaluation, argument| {
        match argument.into_iter().next() {
            Some(item) => string(evaluation, item),
            None => Ok(Item::text(String::new()).into()),
        }
    }),
    one("data", [ITEMS], |_, argument| Ok(argument)),
    zero("base-uri", context_node),
    one("base-uri", [OPTIONAL_NODE], |_, _| Ok(Sequence::EMPTY)),
    one("document-uri", [OPTIONAL_NODE], |_, _| Ok(Sequence::EMPTY)),
];

/// The value of the context item as an `xs:string` (section 2.3).
pub(super) fn context_string<'a>(evaluation: &mut Evaluation<'a>) -> Outcome<'a> {
    let item = evaluation.context_item()?;
    string(evaluation, item)
}

/// The value of an item as an `xs:string` (section 2.3).
fn string<'a>(evaluation: &mut Evaluation<'a>, item: Item<'a>) -> Outcome<'a> {
    casts::cast(item, AtomicType::STRING, evaluation.budget()).map(Sequence::from)
}
