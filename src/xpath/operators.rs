//! The operators on two atomic values, which are chosen by the types of both (XPath 2.0 appendix B.2).

use crate::{
    Value,
    name::QName,
    temporal::TimezoneOffset,
    xpath::{budget::Budget, error_code::ErrorCode, failure::Failure, item::Item, operators::numeric::Number},
};
use core::cmp::Ordering;

mod exact;
pub(super) mod floating_point;
pub(super) mod numeric;
pub(super) mod rounding;
pub(super) mod temporal;

/// An arithmetic operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ArithmeticOperator {
    /// `+`.
    Add,
    /// `-`.
    Subtract,
    /// `*`.
    Multiply,
    /// `div`.
    Divide,
    /// `idiv`.
    IntegerDivide,
    /// `mod`.
    Modulo,
}

impl ArithmeticOperator {
    /// Whether the operator divides, so that it has no result when the second operand is zero.
    fn divides(self) -> bool {
        match self {
            ArithmeticOperator::Add | ArithmeticOperator::Subtract | ArithmeticOperator::Multiply => false,
            ArithmeticOperator::Divide | ArithmeticOperator::IntegerDivide | ArithmeticOperator::Modulo => true,
        }
    }
}

/// The relation that a comparison tests. Value comparisons and general comparisons have the same six.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Relation {
    /// `eq` and `=`.
    Equal,
    /// `ne` and `!=`.
    NotEqual,
    /// `lt` and `<`.
    Less,
    /// `le` and `<=`.
    LessOrEqual,
    /// `gt` and `>`.
    Greater,
    /// `ge` and `>=`.
    GreaterOrEqual,
}

impl Relation {
    /// The relation that holds for the two values in reverse order.
    pub(super) fn mirrored(self) -> Relation {
        match self {
            Relation::Equal | Relation::NotEqual => self,
            Relation::Less => Relation::Greater,
            Relation::LessOrEqual => Relation::GreaterOrEqual,
            Relation::Greater => Relation::Less,
            Relation::GreaterOrEqual => Relation::LessOrEqual,
        }
    }

    /// Whether the relation holds for two values with this order. NaN has no order with any number, so only
    /// [`NotEqual`](Relation::NotEqual) holds for it.
    pub(super) fn holds(self, order: Option<Ordering>) -> bool {
        match self {
            Relation::Equal => order.is_some_and(Ordering::is_eq),
            Relation::NotEqual => !order.is_some_and(Ordering::is_eq),
            Relation::Less => order.is_some_and(Ordering::is_lt),
            Relation::LessOrEqual => order.is_some_and(Ordering::is_le),
            Relation::Greater => order.is_some_and(Ordering::is_gt),
            Relation::GreaterOrEqual => order.is_some_and(Ordering::is_ge),
        }
    }

    /// Whether the relation holds for two values of a type without an order. A relation that needs an order is a type error.
    fn holds_without_order(self, are_equal: bool) -> Result<bool, Failure> {
        match self {
            Relation::Equal => Ok(are_equal),
            Relation::NotEqual => Ok(!are_equal),
            Relation::Less | Relation::LessOrEqual | Relation::Greater | Relation::GreaterOrEqual => Err(ErrorCode::TYPE.into()),
        }
    }
}

/// Applies an arithmetic operator to two values. A date or time without an offset is treated as if it had the implicit one.
pub(super) fn arithmetic<'a>(
    operator: ArithmeticOperator,
    left: &Item<'_>,
    right: &Item<'_>,
    implicit_timezone: TimezoneOffset,
    budget: &mut Budget,
) -> Result<Item<'a>, Failure> {
    match (Number::of(left), Number::of(right)) {
        (Some(left), Some(right)) => numeric::arithmetic(operator, left, right, budget),
        (Some(_) | None, Some(_) | None) => temporal::arithmetic(operator, left, right, implicit_timezone, budget),
    }
}

/// Whether two values are related. An `xs:untypedAtomic` is compared like an `xs:string`, and a date or time without an
/// offset is treated as if it had the implicit one.
pub(super) fn compare(relation: Relation, left: &Item<'_>, right: &Item<'_>, implicit_timezone: TimezoneOffset, budget: &mut Budget) -> Result<bool, Failure> {
    if let (Some(left), Some(right)) = (Number::of(left), Number::of(right)) {
        return Ok(relation.holds(numeric::order(left, right, budget)?));
    }
    // Both `xs:string` and `xs:anyURI` are compared by code points, and the bytes of UTF-8 have the same order.
    if let (Some(left), Some(right)) = (left.as_text(), right.as_text()) {
        budget.read(left.len().min(right.len()))?;
        return Ok(relation.holds(Some(left.cmp(right))));
    }
    match (left.value(), right.value()) {
        (Value::Boolean(left), Value::Boolean(right)) => Ok(relation.holds(Some(left.cmp(right)))),
        (Value::HexBinary(left), Value::HexBinary(right)) => {
            budget.read(left.len().min(right.len()))?;
            relation.holds_without_order(left == right)
        }
        (Value::Base64Binary(left), Value::Base64Binary(right)) => {
            budget.read(left.len().min(right.len()))?;
            relation.holds_without_order(left == right)
        }
        (Value::QName(left), Value::QName(right)) => are_related_names(relation, left, right, budget),
        (Value::Notation(left), Value::Notation(right)) => are_related_names(relation, left.name(), right.name(), budget),
        _other => temporal::compare(relation, left, right, implicit_timezone),
    }
}

/// Whether two names are related. Names have no order.
fn are_related_names(relation: Relation, left: &QName, right: &QName, budget: &mut Budget) -> Result<bool, Failure> {
    let length = |name: &QName| name.namespace().map_or(0, str::len) + name.local_part().len();
    budget.read(length(left) + length(right))?;
    relation.holds_without_order(left == right)
}
