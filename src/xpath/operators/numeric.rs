//! The operators on numbers (XQuery 1.0 and XPath 2.0 Functions and Operators sections 6.2 and 6.3).

use crate::{
    Value,
    numeric::Decimal,
    xpath::{
        budget::Budget,
        error_code::ErrorCode,
        failure::Failure,
        item::{AtomicType, Item},
        operators::{ArithmeticOperator, exact, floating_point::whole_quotient},
        tree::Sign,
    },
};
use alloc::format;
use core::cmp::Ordering;

/// A number is divided by zero.
pub(super) const DIVISION_BY_ZERO: ErrorCode = ErrorCode::new(*b"FOAR0001");
/// The result of an integer division would be NaN or infinite.
const NO_INTEGER: ErrorCode = ErrorCode::new(*b"FOAR0002");

/// A number with the type that the operators distinguish, which is a primitive type or `xs:integer`.
#[derive(Clone, Copy, Debug)]
pub(in crate::xpath) enum Number<'v> {
    /// A value of `xs:integer` or of a type derived from it.
    Integer(&'v Decimal),
    /// Any other value of `xs:decimal`.
    Decimal(&'v Decimal),
    /// A value of `xs:float`.
    Float(f32),
    /// A value of `xs:double`.
    Double(f64),
}

impl<'v> Number<'v> {
    /// The number that an item holds. `None` when its value is not a number.
    pub(in crate::xpath) fn of(item: &'v Item<'_>) -> Option<Number<'v>> {
        match item.value() {
            Value::Decimal(value) if item.atomic_type().is(AtomicType::INTEGER) => Some(Number::Integer(value)),
            Value::Decimal(value) => Some(Number::Decimal(value)),
            Value::Float(value) => Some(Number::Float(value.get())),
            Value::Double(value) => Some(Number::Double(value.get())),
            Value::String(_)
            | Value::Boolean(_)
            | Value::Duration(_)
            | Value::DateTime(_)
            | Value::Time(_)
            | Value::Date(_)
            | Value::GYearMonth(_)
            | Value::GYear(_)
            | Value::GMonthDay(_)
            | Value::GDay(_)
            | Value::GMonth(_)
            | Value::HexBinary(_)
            | Value::Base64Binary(_)
            | Value::AnyUri(_)
            | Value::QName(_)
            | Value::Notation(_)
            | Value::List(_) => None,
        }
    }

    /// The number as an `i128`. `None` when it has a fraction or does not fit.
    pub(in crate::xpath) fn as_integer(self) -> Option<i128> {
        match self {
            Number::Integer(value) | Number::Decimal(value) => i128::try_from(value).ok(),
            Number::Float(value) => integer(value.into()),
            Number::Double(value) => integer(value),
        }
    }

    /// The number as an `xs:double` (XPath 2.0 appendix B.1).
    pub(super) fn to_f64(self, budget: &mut Budget) -> Result<f64, Failure> {
        match self {
            Number::Integer(value) | Number::Decimal(value) => to_f64(value, budget),
            Number::Float(value) => Ok(value.into()),
            Number::Double(value) => Ok(value),
        }
    }

    /// Whether the number is NaN.
    pub(in crate::xpath) fn is_nan(self) -> bool {
        match self {
            Number::Integer(_) | Number::Decimal(_) => false,
            Number::Float(value) => value.is_nan(),
            Number::Double(value) => value.is_nan(),
        }
    }

    /// Whether the number has a minus sign. This includes the negative zero.
    pub(in crate::xpath) fn is_negative(self) -> bool {
        match self {
            Number::Integer(value) | Number::Decimal(value) => value.is_negative(),
            Number::Float(value) => value.is_sign_negative(),
            Number::Double(value) => value.is_sign_negative(),
        }
    }

    /// Whether the number is zero or NaN. The effective boolean value of both is false.
    pub(in crate::xpath) fn is_zero_or_nan(self) -> bool {
        match self {
            Number::Integer(value) | Number::Decimal(value) => value.cmp_zero().is_eq(),
            Number::Float(value) => value == 0.0 || value.is_nan(),
            Number::Double(value) => value == 0.0 || value.is_nan(),
        }
    }
}

/// Two numbers of the same type. The one whose type comes first in the order decimal, float, double has been promoted.
enum PromotedPair<'v> {
    /// Two exact numbers.
    Exact(&'v Decimal, &'v Decimal),
    /// Two values of `xs:float`.
    Float(f32, f32),
    /// Two values of `xs:double`.
    Double(f64, f64),
}

/// Promotes two numbers to one type (XPath 2.0 appendix B.1).
fn promoted<'v>(left: Number<'v>, right: Number<'v>, budget: &mut Budget) -> Result<PromotedPair<'v>, Failure> {
    Ok(match (left, right) {
        (Number::Integer(left) | Number::Decimal(left), Number::Integer(right) | Number::Decimal(right)) => PromotedPair::Exact(left, right),
        (Number::Integer(left) | Number::Decimal(left), Number::Float(right)) => PromotedPair::Float(to_f32(left, budget)?, right),
        (Number::Integer(left) | Number::Decimal(left), Number::Double(right)) => PromotedPair::Double(to_f64(left, budget)?, right),
        (Number::Float(left), Number::Integer(right) | Number::Decimal(right)) => PromotedPair::Float(left, to_f32(right, budget)?),
        (Number::Float(left), Number::Float(right)) => PromotedPair::Float(left, right),
        (Number::Float(left), Number::Double(right)) => PromotedPair::Double(left.into(), right),
        (Number::Double(left), Number::Integer(right) | Number::Decimal(right)) => PromotedPair::Double(left, to_f64(right, budget)?),
        (Number::Double(left), Number::Float(right)) => PromotedPair::Double(left, right.into()),
        (Number::Double(left), Number::Double(right)) => PromotedPair::Double(left, right),
    })
}

/// The order of two numbers. `None` when one of them is NaN.
pub(in crate::xpath) fn order(left: Number<'_>, right: Number<'_>, budget: &mut Budget) -> Result<Option<Ordering>, Failure> {
    Ok(match promoted(left, right, budget)? {
        PromotedPair::Exact(left, right) => {
            // The comparison reads the digits of both numbers. Those of a number of 128 bits are fewer than a single step
            // pays for.
            if !left.fits_128_bits() || !right.fits_128_bits() {
                budget.read(digits(left).max(digits(right)))?;
            }
            Some(left.cmp(right))
        }
        PromotedPair::Float(left, right) => left.partial_cmp(&right),
        PromotedPair::Double(left, right) => left.partial_cmp(&right),
    })
}

/// Applies an arithmetic operator to two numbers.
pub(super) fn arithmetic<'a>(operator: ArithmeticOperator, left: Number<'_>, right: Number<'_>, budget: &mut Budget) -> Result<Item<'a>, Failure> {
    let are_integers = matches!((left, right), (Number::Integer(_), Number::Integer(_)));
    match promoted(left, right, budget)? {
        PromotedPair::Exact(left, right) => {
            let result = exact::calculate(operator, left, right, budget)?.ok_or(DIVISION_BY_ZERO)?;
            // `div` returns a decimal even for two integers, and `idiv` always returns an integer.
            let is_integer = operator == ArithmeticOperator::IntegerDivide || are_integers && operator != ArithmeticOperator::Divide;
            Ok(Item::new(result, if is_integer { AtomicType::INTEGER } else { AtomicType::DECIMAL }))
        }
        PromotedPair::Float(left, right) => match operator {
            ArithmeticOperator::Add => Ok((left + right).into()),
            ArithmeticOperator::Subtract => Ok((left - right).into()),
            ArithmeticOperator::Multiply => Ok((left * right).into()),
            ArithmeticOperator::Divide => Ok((left / right).into()),
            ArithmeticOperator::Modulo => Ok((left % right).into()),
            ArithmeticOperator::IntegerDivide => integer_quotient(left.into(), right.into(), budget).map(Item::integer),
        },
        PromotedPair::Double(left, right) => match operator {
            ArithmeticOperator::Add => Ok((left + right).into()),
            ArithmeticOperator::Subtract => Ok((left - right).into()),
            ArithmeticOperator::Multiply => Ok((left * right).into()),
            ArithmeticOperator::Divide => Ok((left / right).into()),
            ArithmeticOperator::Modulo => Ok((left % right).into()),
            ArithmeticOperator::IntegerDivide => integer_quotient(left, right, budget).map(Item::integer),
        },
    }
}

/// The number with a sign in front of it (sections 6.2.7 and 6.2.8). The type of the result is `xs:integer` or the primitive
/// type.
pub(in crate::xpath) fn signed<'a>(sign: Sign, number: Number<'_>, budget: &mut Budget) -> Result<Item<'a>, Failure> {
    let negate = sign == Sign::Minus;
    let mut exact = |value: &Decimal| {
        budget.build_text(digits(value))?;
        Ok::<_, Failure>(if negate { value.negated() } else { value.clone() })
    };
    Ok(match number {
        Number::Integer(value) => Item::integer(exact(value)?),
        Number::Decimal(value) => Item::new(exact(value)?, AtomicType::DECIMAL),
        Number::Float(value) => Item::from(if negate { -value } else { value }),
        Number::Double(value) => Item::from(if negate { -value } else { value }),
    })
}

/// The quotient of two numbers without its fraction, for `idiv` (section 6.2.5).
fn integer_quotient(left: f64, right: f64, budget: &mut Budget) -> Result<Decimal, Failure> {
    if right == 0.0 {
        return Err(DIVISION_BY_ZERO.into());
    }
    if left.is_nan() || right.is_nan() || left.is_infinite() {
        return Err(NO_INTEGER.into());
    }
    if right.is_infinite() {
        return Ok(Decimal::from(0));
    }
    whole_quotient(left, right, budget)
}

/// A binary number as an `i128`. `None` when it has a fraction or does not fit.
fn integer(number: f64) -> Option<i128> {
    // The formatter writes all digits of an integer, at most 309.
    if number % 1.0 == 0.0 { format!("{number:.0}").parse().ok() } else { None }
}

/// The `xs:double` that is nearest to a decimal number (section 17.1.3.2).
pub(in crate::xpath) fn to_f64(number: &Decimal, budget: &mut Budget) -> Result<f64, Failure> {
    budget.build_text(digits(number))?;
    Ok(number.to_f64_nearest())
}

/// The `xs:float` that is nearest to a decimal number (section 17.1.3.1).
pub(in crate::xpath) fn to_f32(number: &Decimal, budget: &mut Budget) -> Result<f32, Failure> {
    budget.build_text(digits(number))?;
    number.nearest().ok_or(ErrorCode::INVALID_VALUE.into())
}

/// The number of characters in the canonical representation of a number.
pub(in crate::xpath) fn text_length(number: &Decimal) -> usize {
    let (sign, fraction_digits) = (
        usize::from(number.is_negative()),
        usize::try_from(number.fraction_digits()).unwrap_or(usize::MAX),
    );
    let point = usize::from(fraction_digits > 0);
    let digits_before_point = digits(number).saturating_sub(fraction_digits).max(1);
    digits_before_point.saturating_add(fraction_digits).saturating_add(sign + point)
}

/// The number of digits in a number.
pub(in crate::xpath) fn digits(number: &Decimal) -> usize {
    usize::try_from(number.total_digits()).unwrap_or(usize::MAX)
}
