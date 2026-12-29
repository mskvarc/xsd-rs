//! The operators on durations, dates and times (XQuery 1.0 and XPath 2.0 Functions and Operators sections 10.4, 10.6 and
//! 10.8).
//!
//! XPath gives a date or time without an offset the implicit one, so any two values of a type can be compared. This is not
//! the order of XSD, in which a value without an offset can have no order with one that has an offset.

use crate::{
    Datatype,
    Value,
    error::Limit,
    numeric::Decimal,
    temporal::{Date, DateTime, DayTimeDuration, Duration, Time, TimezoneOffset, YearMonthDuration, timeline::Place},
    xpath::{
        budget::Budget,
        error_code::ErrorCode,
        failure::Failure,
        item::{AtomicType, Item},
        operators::{
            ArithmeticOperator::{self, Add, Divide, Multiply, Subtract},
            Relation,
            exact,
            numeric::{DIVISION_BY_ZERO, Number},
            rounding::Rounding,
        },
    },
};
use alloc::string::ToString;
use core::cmp::Ordering;

/// A duration is multiplied by NaN or divided by it.
const NOT_A_NUMBER: ErrorCode = ErrorCode::new(*b"FOCA0005");
/// A duration is multiplied by an infinity or divided by zero.
const NO_FINITE_DURATION: ErrorCode = ErrorCode::new(*b"FODT0002");

/// `xs:yearMonthDuration`.
const YEAR_MONTH_DURATION: AtomicType = AtomicType::BuiltIn(Datatype::YearMonthDuration);
/// `xs:dayTimeDuration`.
const DAY_TIME_DURATION: AtomicType = AtomicType::BuiltIn(Datatype::DayTimeDuration);

/// The largest number of fraction digits in the second of a date or time.
const MAX_SECOND_FRACTION_DIGITS: i64 = 9;

/// A number of digits that always fits the seconds of a duration, wherever the point is.
const MAX_DURATION_DIGITS: u64 = 38;

/// The position of a date or time on the timeline. `None` for any other value. A value without an offset is treated as if it
/// had the implicit one.
pub(in crate::xpath) fn place(value: &Value, implicit_timezone: TimezoneOffset) -> Option<Place> {
    /// Calls the same methods on a value of each type, because the types have no trait in common.
    macro_rules! place {
        ($($variant:ident),*) => {
            match value {
                $(Value::$variant(value) => Some(value.replace_timezone_offset(value.timezone_offset().unwrap_or(implicit_timezone)).place()),)*
                _other => None,
            }
        };
    }
    place!(DateTime, Time, Date, GYearMonth, GYear, GMonthDay, GDay, GMonth)
}

/// Whether two durations, dates or times are related (section 10.4).
///
/// Only `xs:dateTime`, `xs:date`, `xs:time` and the two types derived from `xs:duration` have an order. All other values here
/// can only be equal or not.
pub(super) fn compare(relation: Relation, left: &Item<'_>, right: &Item<'_>, implicit_timezone: TimezoneOffset) -> Result<bool, Failure> {
    if left.value().primitive() != right.value().primitive() {
        return Err(ErrorCode::TYPE.into());
    }
    let (order, has_order) = match (place(left.value(), implicit_timezone), place(right.value(), implicit_timezone)) {
        (Some(left_place), Some(right_place)) => (
            Some(left_place.order(&right_place)),
            matches!(left.value(), Value::DateTime(_) | Value::Date(_) | Value::Time(_)),
        ),
        (_, _) => (
            left.value().partial_cmp(right.value()),
            [YEAR_MONTH_DURATION, DAY_TIME_DURATION]
                .iter()
                .any(|ordered| left.atomic_type().is(*ordered) && right.atomic_type().is(*ordered)),
        ),
    };
    if has_order {
        Ok(relation.holds(order))
    } else {
        relation.holds_without_order(order.is_some_and(Ordering::is_eq))
    }
}

/// An operand of an arithmetic operator on durations, dates and times.
#[derive(Clone, Copy, Debug)]
enum Operand<'v> {
    /// A number.
    Number(Number<'v>),
    /// A value of `xs:yearMonthDuration`.
    Months(YearMonthDuration),
    /// A value of `xs:dayTimeDuration`.
    Seconds(DayTimeDuration),
    /// A value of `xs:dateTime`.
    DateTime(DateTime),
    /// A value of `xs:date`.
    Date(Date),
    /// A value of `xs:time`.
    Time(Time),
}

impl<'v> Operand<'v> {
    /// The operand for an item. An `xs:duration` that has neither of the two derived types is a type error, because no
    /// operator takes one.
    fn of(item: &'v Item<'_>) -> Result<Operand<'v>, Failure> {
        if let Some(number) = Number::of(item) {
            return Ok(Operand::Number(number));
        }
        match item.value() {
            Value::Duration(duration) if item.atomic_type().is(YEAR_MONTH_DURATION) => Ok(Operand::Months(YearMonthDuration::try_from(*duration)?)),
            Value::Duration(duration) if item.atomic_type().is(DAY_TIME_DURATION) => Ok(Operand::Seconds(DayTimeDuration::try_from(*duration)?)),
            Value::DateTime(value) => Ok(Operand::DateTime(*value)),
            Value::Date(value) => Ok(Operand::Date(*value)),
            Value::Time(value) => Ok(Operand::Time(*value)),
            Value::Duration(_)
            | Value::GYearMonth(_)
            | Value::GYear(_)
            | Value::GMonthDay(_)
            | Value::GDay(_)
            | Value::GMonth(_)
            | Value::String(_)
            | Value::Boolean(_)
            | Value::Decimal(_)
            | Value::Float(_)
            | Value::Double(_)
            | Value::HexBinary(_)
            | Value::Base64Binary(_)
            | Value::AnyUri(_)
            | Value::QName(_)
            | Value::Notation(_)
            | Value::List(_) => Err(ErrorCode::TYPE.into()),
        }
    }
}

/// Applies an arithmetic operator to two values that are not both numbers (sections 10.6 and 10.8).
pub(super) fn arithmetic<'a>(
    operator: ArithmeticOperator,
    left: &Item<'_>,
    right: &Item<'_>,
    implicit_timezone: TimezoneOffset,
    budget: &mut Budget,
) -> Result<Item<'a>, Failure> {
    match (Operand::of(left)?, operator, Operand::of(right)?) {
        (Operand::Months(left), Add, Operand::Months(right)) => Ok(Item::new(left.checked_add(right)?, YEAR_MONTH_DURATION)),
        (Operand::Months(left), Subtract, Operand::Months(right)) => Ok(Item::new(left.checked_sub(right)?, YEAR_MONTH_DURATION)),
        (Operand::Months(left), Divide, Operand::Months(right)) => quotient(&left.total_months().into(), &right.total_months().into(), budget),
        (Operand::Months(duration), Multiply | Divide, Operand::Number(factor)) | (Operand::Number(factor), Multiply, Operand::Months(duration)) => {
            scaled_months(operator, duration, factor, budget)
        }
        (Operand::Seconds(left), Add, Operand::Seconds(right)) => Ok(Item::new(left.checked_add(right)?, DAY_TIME_DURATION)),
        (Operand::Seconds(left), Subtract, Operand::Seconds(right)) => Ok(Item::new(left.checked_sub(right)?, DAY_TIME_DURATION)),
        (Operand::Seconds(left), Divide, Operand::Seconds(right)) => quotient(&left.total_seconds(), &right.total_seconds(), budget),
        (Operand::Seconds(duration), Multiply | Divide, Operand::Number(factor)) | (Operand::Number(factor), Multiply, Operand::Seconds(duration)) => {
            scaled_seconds(operator, duration, factor, budget)
        }
        (Operand::DateTime(_), Subtract, Operand::DateTime(_))
        | (Operand::Date(_), Subtract, Operand::Date(_))
        | (Operand::Time(_), Subtract, Operand::Time(_)) => difference(left.value(), right.value(), implicit_timezone),
        (duration @ (Operand::Months(_) | Operand::Seconds(_)), Add, start) => moved(start, Add, duration, budget),
        (start, Add | Subtract, duration) => moved(start, operator, duration, budget),
        (_, _, _) => Err(ErrorCode::TYPE.into()),
    }
}

/// An `xs:yearMonthDuration` with this many months.
fn of_months<'a>(months: i128) -> Result<Item<'a>, Failure> {
    Ok(Item::new(YearMonthDuration::from_months(months)?, YEAR_MONTH_DURATION))
}

/// An `xs:dayTimeDuration` with this many seconds.
fn of_seconds<'a>(seconds: Decimal) -> Result<Item<'a>, Failure> {
    Ok(Item::new(DayTimeDuration::from_seconds(seconds)?, DAY_TIME_DURATION))
}

/// The ratio of two durations, given by their months or their seconds (sections 10.6.5 and 10.6.10).
fn quotient<'a>(left: &Decimal, right: &Decimal, budget: &mut Budget) -> Result<Item<'a>, Failure> {
    let quotient = exact::calculate(Divide, left, right, budget)?.ok_or(DIVISION_BY_ZERO)?;
    Ok(Item::new(quotient, AtomicType::DECIMAL))
}

/// Multiplies or divides the months or the seconds of a duration by a number.
///
/// The number is taken as the shortest decimal number that has the same `xs:double`. So 2.1 stands for exactly 2.1 and not
/// for the binary number next to it. A quotient without a finite decimal expansion is rounded to 38 digits, which section 6.2
/// leaves to the implementation.
fn scaled(operator: ArithmeticOperator, duration: &Decimal, number: Number<'_>, budget: &mut Budget) -> Result<Decimal, Failure> {
    let factor = number.to_f64(budget)?;
    if factor.is_nan() {
        return Err(NOT_A_NUMBER.into());
    }
    let is_result_infinite = if operator == Divide { factor == 0.0 } else { factor.is_infinite() };
    if is_result_infinite {
        return Err(NO_FINITE_DURATION.into());
    }
    if factor.is_infinite() {
        return Ok(Decimal::from(0));
    }
    let factor = factor.to_string().parse::<Decimal>()?;
    exact::calculate(operator, duration, &factor, budget)?.ok_or(DIVISION_BY_ZERO.into())
}

/// Multiplies or divides an `xs:yearMonthDuration` by a number (sections 10.6.3 and 10.6.4). The result is rounded to a whole
/// month like `fn:round`.
fn scaled_months<'a>(operator: ArithmeticOperator, duration: YearMonthDuration, number: Number<'_>, budget: &mut Budget) -> Result<Item<'a>, Failure> {
    // A quotient within the range of a duration is a fraction with a numerator below 10^37. If it is not exactly halfway
    // between two months, it differs from that by more than the rounding to 38 digits can change.
    let months = Rounding::HalfUp.whole(&scaled(operator, &duration.total_months().into(), number, budget)?, budget)?;
    of_months(i128::try_from(&months).map_err(|_| Limit::DurationMonths)?)
}

/// Multiplies or divides an `xs:dayTimeDuration` by a number (sections 10.6.8 and 10.6.9). A result with more digits than a
/// duration can hold is rounded.
fn scaled_seconds<'a>(operator: ArithmeticOperator, duration: DayTimeDuration, number: Number<'_>, budget: &mut Budget) -> Result<Item<'a>, Failure> {
    let seconds = scaled(operator, &duration.total_seconds(), number, budget)?;
    if let Ok(duration) = DayTimeDuration::from_seconds(seconds.clone()) {
        return Ok(Item::new(duration, DAY_TIME_DURATION));
    }
    let digits_before_point = seconds.total_digits() - seconds.fraction_digits();
    let places = MAX_DURATION_DIGITS.saturating_sub(digits_before_point);
    of_seconds(Rounding::HalfToEven.to_places(&seconds, places.cast_signed(), budget)?)
}

/// The time between two values of the same type (sections 10.8.1 to 10.8.3).
fn difference<'a>(end: &Value, start: &Value, implicit_timezone: TimezoneOffset) -> Result<Item<'a>, Failure> {
    let (Some(end), Some(start)) = (place(end, implicit_timezone), place(start, implicit_timezone)) else {
        return Err(ErrorCode::TYPE.into());
    };
    Ok(Item::new(end.since(&start), DAY_TIME_DURATION))
}

/// Adds a duration to a date or time, or subtracts it (sections 10.8.4 to 10.8.13). Months cannot be added to an `xs:time`.
///
/// The result for an `xs:date` has no seconds, so the whole duration is used there. The other two take a [`truncated`] one.
fn moved<'a>(start: Operand<'_>, operator: ArithmeticOperator, duration: Operand<'_>, budget: &mut Budget) -> Result<Item<'a>, Failure> {
    let directed = |step: Duration| if operator == Subtract { step.negated() } else { step };
    let (sum, datatype): (Value, Datatype) = match (start, duration) {
        (Operand::DateTime(start), Operand::Months(months)) => (start.checked_add(directed(months.into()))?.into(), Datatype::DateTime),
        (Operand::DateTime(start), Operand::Seconds(seconds)) => {
            let step = truncated(seconds, budget)?;
            (start.checked_add(directed(step.into()))?.into(), Datatype::DateTime)
        }
        (Operand::Date(start), Operand::Months(months)) => (start.checked_add(directed(months.into()))?.into(), Datatype::Date),
        (Operand::Date(start), Operand::Seconds(seconds)) => (start.checked_add(directed(seconds.into()))?.into(), Datatype::Date),
        (Operand::Time(start), Operand::Seconds(seconds)) => {
            let step = truncated(seconds, budget)?;
            let sum = if operator == Subtract {
                start.wrapping_sub(step)
            } else {
                start.wrapping_add(step)
            };
            (sum?.into(), Datatype::Time)
        }
        (_, _) => return Err(ErrorCode::TYPE.into()),
    };
    Ok(Item::new(sum, AtomicType::BuiltIn(datatype)))
}

/// The duration with as many fraction digits as the second of a date or time can have, truncated toward zero.
///
/// Section 10.1.1 requires a result even when the seconds have more digits than this crate supports. Truncating the duration and
/// not the sum makes adding and subtracting it move a value by the same amount.
fn truncated(duration: DayTimeDuration, budget: &mut Budget) -> Result<DayTimeDuration, Failure> {
    let seconds = Rounding::TowardZero.to_places(&duration.total_seconds(), MAX_SECOND_FRACTION_DIGITS, budget)?;
    Ok(DayTimeDuration::from_seconds(seconds)?)
}
