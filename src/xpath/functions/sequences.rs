//! The functions on sequences (XQuery 1.0 and XPath 2.0 Functions and Operators sections 15.1 to 15.3).

use crate::{
    Datatype,
    Value,
    xpath::{
        error_code::ErrorCode,
        evaluator::{Evaluation, Outcome, effective_boolean_value},
        functions::{
            DOUBLE,
            Function,
            ITEMS,
            STRING,
            VALUES,
            collation,
            distinct::{distinct_values, is_nan},
            one,
            positions,
            three,
            two,
        },
        item::Item,
        sequence::Sequence,
        sequence_type::{ItemType, SequenceType},
    },
};
use alloc::vec::Vec;
use core::ops::Range;

/// `xs:integer`.
const INTEGER: SequenceType = SequenceType::one(ItemType::of(Datatype::Integer));

/// `xs:anyAtomicType`.
const VALUE: SequenceType = SequenceType::one(ItemType::ANY_ATOMIC);

/// The argument of `fn:zero-or-one` has more than one item (XQuery 1.0 and XPath 2.0 Functions and Operators appendix C).
const MORE_THAN_ONE: ErrorCode = ErrorCode::new(*b"FORG0003");
/// The argument of `fn:one-or-more` is empty.
const NONE: ErrorCode = ErrorCode::new(*b"FORG0004");
/// The argument of `fn:exactly-one` is empty or has more than one item.
const NOT_ONE: ErrorCode = ErrorCode::new(*b"FORG0005");

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    one("boolean", [ITEMS], |_, argument| Ok(Sequence::from(effective_boolean_value(&argument)?))),
    two("index-of", [VALUES, VALUE], index_of),
    three("index-of", [VALUES, VALUE, STRING], |evaluation, sequence, searched, collation| {
        collation::check(evaluation, &collation)?;
        index_of(evaluation, sequence, searched)
    }),
    one("empty", [ITEMS], |_, argument| Ok(Sequence::from(argument.is_empty()))),
    one("exists", [ITEMS], |_, argument| Ok(Sequence::from(!argument.is_empty()))),
    one("distinct-values", [VALUES], distinct_values),
    two("distinct-values", [VALUES, STRING], |evaluation, argument, collation| {
        collation::check(evaluation, &collation)?;
        distinct_values(evaluation, argument)
    }),
    three("insert-before", [ITEMS, INTEGER, ITEMS], insert_before),
    two("remove", [ITEMS, INTEGER], remove),
    one("reverse", [ITEMS], reverse),
    two("subsequence", [ITEMS, DOUBLE], |evaluation, sequence, start| {
        subsequence(evaluation, sequence, positions::selected(&start, None))
    }),
    three("subsequence", [ITEMS, DOUBLE, DOUBLE], |evaluation, sequence, start, length| {
        subsequence(evaluation, sequence, positions::selected(&start, Some(&length)))
    }),
    one("unordered", [ITEMS], |_, argument| Ok(argument)),
    one("zero-or-one", [ITEMS], |_, argument| {
        if argument.len() <= 1 { Ok(argument) } else { Err(MORE_THAN_ONE.into()) }
    }),
    one(
        "one-or-more",
        [ITEMS],
        |_, argument| if argument.is_empty() { Err(NONE.into()) } else { Ok(argument) },
    ),
    one(
        "exactly-one",
        [ITEMS],
        |_, argument| if argument.len() == 1 { Ok(argument) } else { Err(NOT_ONE.into()) },
    ),
    two("deep-equal", [ITEMS, ITEMS], |evaluation, left, right| deep_equal(evaluation, &left, &right)),
    three("deep-equal", [ITEMS, ITEMS, STRING], |evaluation, left, right, collation| {
        collation::check(evaluation, &collation)?;
        deep_equal(evaluation, &left, &right)
    }),
];

/// The position that an argument of the type `xs:integer` gives, counted from 1. A number less than 1 becomes 0, and one that
/// does not fit becomes the largest `u128`.
fn position(argument: Sequence<'_>) -> u128 {
    let integer = argument.into_iter().next();
    match integer.as_ref().map(Item::value) {
        Some(Value::Decimal(integer)) if !integer.is_negative() => u128::try_from(integer).unwrap_or(u128::MAX),
        Some(_) | None => 0,
    }
}

/// `fn:index-of` (section 15.1.3).
fn index_of<'a>(evaluation: &mut Evaluation<'a>, sequence: Sequence<'a>, searched: Sequence<'a>) -> Outcome<'a> {
    let mut positions = Sequence::EMPTY;
    let Some(searched) = searched.into_item(0) else { return Ok(positions) };
    for (item, position) in sequence.into_iter().zip(1..) {
        if evaluation.are_equal(&item, &searched)? {
            evaluation.budget().allocate_items(1)?;
            positions.push(Item::count(position));
        }
    }
    Ok(positions)
}

/// `fn:insert-before` (section 15.1.7).
fn insert_before<'a>(evaluation: &mut Evaluation<'a>, target: Sequence<'a>, place: Sequence<'a>, inserts: Sequence<'a>) -> Outcome<'a> {
    let place = position(place);
    evaluation.budget().allocate_items(target.len().saturating_add(inserts.len()))?;
    let mut result = Sequence::EMPTY;
    let mut inserts = Some(inserts);
    for (item, position) in target.into_iter().zip(1..) {
        if position >= place {
            result.append(inserts.take().unwrap_or(Sequence::EMPTY));
        }
        result.push(item);
    }
    result.append(inserts.unwrap_or(Sequence::EMPTY));
    Ok(result)
}

/// `fn:remove` (section 15.1.8).
fn remove<'a>(evaluation: &mut Evaluation<'a>, target: Sequence<'a>, place: Sequence<'a>) -> Outcome<'a> {
    let place = position(place);
    if place == 0 || place > target.len() {
        return Ok(target);
    }
    evaluation.budget().allocate_items(target.len())?;
    let mut result = Sequence::EMPTY;
    for (item, position) in target.into_iter().zip(1..) {
        if position != place {
            result.push(item);
        }
    }
    Ok(result)
}

/// `fn:reverse` (section 15.1.9).
fn reverse<'a>(evaluation: &mut Evaluation<'a>, argument: Sequence<'a>) -> Outcome<'a> {
    if argument.len() <= 1 {
        return Ok(argument);
    }
    evaluation.budget().allocate_items(argument.len())?;
    let mut items = argument.into_iter().collect::<Vec<_>>();
    items.reverse();
    Ok(Sequence::Owned(items))
}

/// `fn:subsequence` (section 15.1.10). The positions are those that the numbers of the call select, counted from 0.
fn subsequence<'a>(evaluation: &mut Evaluation<'a>, sequence: Sequence<'a>, positions: Range<u128>) -> Outcome<'a> {
    // Slicing an owned sequence drops the items around the slice, which takes time. Any other sequence is sliced in place.
    if matches!(sequence, Sequence::Owned(_)) {
        evaluation.budget().visit(&sequence)?;
    }
    Ok(sequence.slice(positions))
}

/// `fn:deep-equal` (section 15.3.1). NaN is equal to NaN here, and no item is a node.
fn deep_equal<'a>(evaluation: &mut Evaluation<'a>, left: &Sequence<'a>, right: &Sequence<'a>) -> Outcome<'a> {
    if left.len() != right.len() {
        return Ok(false.into());
    }
    for (left, right) in left.iter().zip(right.iter()) {
        let are_equal = evaluation.are_equal(&left, &right)? || is_nan(&left) && is_nan(&right);
        if !are_equal {
            return Ok(false.into());
        }
    }
    Ok(true.into())
}
