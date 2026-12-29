//! The functions on numbers (XQuery 1.0 and XPath 2.0 Functions and Operators section 6.4).

use crate::{
    Datatype,
    Value,
    xpath::{
        budget::Budget,
        casts::numbers::{exact, shortened},
        error_code::ErrorCode,
        evaluator::{Evaluation, Outcome},
        failure::Failure,
        functions::{Function, one, two},
        item::{AtomicType, Item},
        operators::{
            numeric::{self, Number},
            rounding::Rounding,
        },
        sequence::Sequence,
        sequence_type::{ItemType, SequenceType},
        tree::Sign,
    },
};

/// `numeric?`.
const OPTIONAL_NUMBER: SequenceType = SequenceType::optional(ItemType::Numeric);

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    one("abs", [OPTIONAL_NUMBER], |evaluation, argument| {
        of_number(evaluation, &argument, |number, budget| {
            numeric::signed(if number.is_negative() { Sign::Minus } else { Sign::Plus }, number, budget)
        })
    }),
    one("ceiling", [OPTIONAL_NUMBER], |evaluation, argument| {
        of_number(evaluation, &argument, |number, budget| whole(number, Rounding::Up, budget))
    }),
    one("floor", [OPTIONAL_NUMBER], |evaluation, argument| {
        of_number(evaluation, &argument, |number, budget| whole(number, Rounding::Down, budget))
    }),
    one("round", [OPTIONAL_NUMBER], |evaluation, argument| {
        of_number(evaluation, &argument, |number, budget| whole(number, Rounding::HalfUp, budget))
    }),
    one("round-half-to-even", [OPTIONAL_NUMBER], |evaluation, argument| {
        of_number(evaluation, &argument, |number, budget| whole(number, Rounding::HalfToEven, budget))
    }),
    two(
        "round-half-to-even",
        [OPTIONAL_NUMBER, SequenceType::one(ItemType::of(Datatype::Integer))],
        |evaluation, argument, precision| {
            let places = places(precision.iter().next().ok_or(ErrorCode::TYPE)?.value())?;
            of_number(evaluation, &argument, |number, budget| nearest(number, places, budget))
        },
    ),
];

/// Applies a function to the number that its argument holds. The empty sequence stays empty.
fn of_number<'a>(
    evaluation: &mut Evaluation<'a>,
    argument: &Sequence<'_>,
    function: impl FnOnce(Number<'_>, &mut Budget) -> Result<Item<'a>, Failure>,
) -> Outcome<'a> {
    let Some(item) = argument.iter().next() else { return Ok(Sequence::EMPTY) };
    let number = Number::of(&item).ok_or(ErrorCode::TYPE)?;
    function(number, evaluation.budget()).map(Sequence::from)
}

/// Rounds a number to a whole one (sections 6.4.2 to 6.4.5). The type of the result is `xs:integer` or the primitive type.
fn whole<'a>(number: Number<'_>, rounding: Rounding, budget: &mut Budget) -> Result<Item<'a>, Failure> {
    match number {
        Number::Integer(_) => numeric::signed(Sign::Plus, number, budget),
        Number::Decimal(number) => Ok(Item::new(rounding.whole(number, budget)?, AtomicType::DECIMAL)),
        // The rounded number is exact as an `xs:float`, so nothing is truncated.
        Number::Float(number) => Ok(shortened(rounding.whole_binary(number.into())).into()),
        Number::Double(number) => Ok(rounding.whole_binary(number).into()),
    }
}

/// The nearest multiple of 10^−`places` (section 6.4.5).
fn nearest<'a>(number: Number<'_>, places: i64, budget: &mut Budget) -> Result<Item<'a>, Failure> {
    match number {
        Number::Integer(number) => Ok(Item::integer(Rounding::HalfToEven.to_places(number, places, budget)?)),
        Number::Decimal(number) => Ok(Item::new(Rounding::HalfToEven.to_places(number, places, budget)?, AtomicType::DECIMAL)),
        Number::Float(number) if number.is_finite() => {
            let rounded = Rounding::HalfToEven.to_places(&exact(number.into(), budget)?, places, budget)?;
            Ok(numeric::to_f32(&rounded, budget)?.copysign(number).into())
        }
        Number::Double(number) if number.is_finite() => {
            let rounded = Rounding::HalfToEven.to_places(&exact(number, budget)?, places, budget)?;
            Ok(numeric::to_f64(&rounded, budget)?.copysign(number).into())
        }
        Number::Float(number) => Ok(number.into()),
        Number::Double(number) => Ok(number.into()),
    }
}

/// A precision as a number of digits after the point. A precision that does not fit is replaced by the closest one that does.
fn places(precision: &Value) -> Result<i64, Failure> {
    let Value::Decimal(precision) = precision else {
        return Err(ErrorCode::TYPE.into());
    };
    let closest = if precision.is_negative() { i64::MIN } else { i64::MAX };
    Ok(i64::try_from(precision).unwrap_or(closest))
}
