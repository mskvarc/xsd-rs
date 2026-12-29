//! Exact arithmetic with decimals and integers of any size. Only a quotient without a finite decimal expansion is rounded.
//!
//! Most operands fit 128 bits, so every calculation is tried in machine integers first. The big integers of the crate
//! `num-bigint` take over when a number does not fit.

use crate::{
    error::Limit,
    numeric::Decimal,
    xpath::{
        budget::{Budget, DIGITS_PER_STEP},
        failure::Failure,
        operators::ArithmeticOperator,
    },
};
use num_bigint::{BigInt, BigUint, Sign};

/// The number of significant digits of a rounded quotient. Functions and Operators section 6.2 leaves it to the
/// implementation.
const QUOTIENT_DIGITS: u32 = 38;

/// The number of digits that one round of the long division can add. A remainder of 64 bits times 10^19 still fits 128 bits.
const MAX_DIGITS_PER_ROUND: u32 = 19;

/// The smallest dividend with so many digits that the budget charges for them.
const SMALLEST_COUNTED_DIVIDEND: u128 = 10_u128.pow(DIGITS_PER_STEP - 1);

/// Applies an operator to two numbers. `None` for a division by zero.
pub(super) fn calculate(operator: ArithmeticOperator, left: &Decimal, right: &Decimal, budget: &mut Budget) -> Result<Option<Decimal>, Failure> {
    let digits = || left.total_digits().max(right.total_digits());
    if budget.limits_128_bits() {
        budget.allow_digits(digits())?;
    }
    if let Some(result) = in_128_bits(operator, left, right) {
        return Ok(Some(result));
    }
    budget.calculate(digits())?;
    in_any_size(operator, left, right)
}

/// Applies an operator to two numbers of any size. `None` for a division by zero.
fn in_any_size(operator: ArithmeticOperator, left: &Decimal, right: &Decimal) -> Result<Option<Decimal>, Failure> {
    let (left, right) = (Scaled::of(left), Scaled::of(right));
    if operator.divides() && right.unscaled.sign() == Sign::NoSign {
        return Ok(None);
    }
    let result = match operator {
        ArithmeticOperator::Add => {
            let (left, right, scale) = aligned(left, right)?;
            Scaled { unscaled: left + right, scale }
        }
        ArithmeticOperator::Subtract => {
            let (left, right, scale) = aligned(left, right)?;
            Scaled { unscaled: left - right, scale }
        }
        ArithmeticOperator::Multiply => Scaled {
            unscaled: left.unscaled * right.unscaled,
            scale: left.scale + right.scale,
        },
        ArithmeticOperator::Divide => quotient(left, right)?,
        // The division of the crate `num-bigint` truncates, so the remainder has the sign of the dividend.
        ArithmeticOperator::IntegerDivide => {
            let (left, right, _) = aligned(left, right)?;
            Scaled {
                unscaled: left / right,
                scale: 0,
            }
        }
        ArithmeticOperator::Modulo => {
            let (left, right, scale) = aligned(left, right)?;
            Scaled { unscaled: left % right, scale }
        }
    };
    result.into_decimal().map(Some)
}

/// Applies an operator to two numbers. `None` when a number or an intermediate result does not fit 128 bits, and for a
/// division by zero.
fn in_128_bits(operator: ArithmeticOperator, left: &Decimal, right: &Decimal) -> Option<Decimal> {
    let (left_digits, right_digits) = (left.magnitude()?, right.magnitude()?);
    let (left_scale, right_scale) = (left_digits.scale(), right_digits.scale());
    let (left_digits, right_digits) = (left_digits.mantissa(), right_digits.mantissa());
    let scale = left_scale.max(right_scale);
    let aligned = |digits: u128, own: u8| digits.checked_mul(10_u128.checked_pow(u32::from(scale - own))?);
    let signed = |digits: u128, is_negative: bool| {
        let magnitude = i128::try_from(digits).ok()?;
        Some(if is_negative { -magnitude } else { magnitude })
    };
    let has_two_signs = left.is_negative() != right.is_negative();
    match operator {
        ArithmeticOperator::Add | ArithmeticOperator::Subtract => {
            let left = signed(aligned(left_digits, left_scale)?, left.is_negative())?;
            let is_negative = right.is_negative() != (operator == ArithmeticOperator::Subtract);
            let right = signed(aligned(right_digits, right_scale)?, is_negative)?;
            let sum = left.checked_add(right)?;
            Decimal::from_unscaled(sum < 0, sum.unsigned_abs(), scale.into()).ok()
        }
        ArithmeticOperator::Multiply => {
            let product = left_digits.checked_mul(right_digits)?;
            Decimal::from_unscaled(has_two_signs, product, u32::from(left_scale) + u32::from(right_scale)).ok()
        }
        ArithmeticOperator::Divide => {
            let (digits, digits_after_point) = quotient_in_128_bits(aligned(left_digits, left_scale)?, aligned(right_digits, right_scale)?, scale.into())?;
            Decimal::from_unscaled(has_two_signs, digits, digits_after_point).ok()
        }
        ArithmeticOperator::IntegerDivide => {
            let quotient = aligned(left_digits, left_scale)?.checked_div(aligned(right_digits, right_scale)?)?;
            Decimal::from_unscaled(has_two_signs, quotient, 0).ok()
        }
        ArithmeticOperator::Modulo => {
            let remainder = aligned(left_digits, left_scale)?.checked_rem(aligned(right_digits, right_scale)?)?;
            Decimal::from_unscaled(left.is_negative(), remainder, scale.into()).ok()
        }
    }
}

/// The quotient of two numbers that both have `scale` digits after the point. The numbers are given without their points.
/// Returns the digits of the quotient and the number of digits after its point.
///
/// The result is the same as that of [`quotient`]. `None` when that one would keep more than 38 digits, when the divisor has
/// more than 64 bits, and when an operand can have so many digits that the budget charges for them.
fn quotient_in_128_bits(dividend: u128, divisor: u128, scale: u32) -> Option<(u128, u32)> {
    if dividend >= SMALLEST_COUNTED_DIVIDEND || divisor > u64::MAX.into() || scale >= DIGITS_PER_STEP {
        return None;
    }
    let (mut digits, mut rest) = (dividend.checked_div(divisor)?, dividend.checked_rem(divisor)?);
    let mut digits_after_point = 0;
    while rest != 0 {
        let digit_count = digits.checked_ilog10().map_or(0, |power| power + 1);
        if digit_count == QUOTIENT_DIGITS {
            return (scale <= digits_after_point && !ends(rest, divisor)).then(|| (digits + u128::from(rest * 2 > divisor), digits_after_point));
        }
        let added = (QUOTIENT_DIGITS - digit_count).min(MAX_DIGITS_PER_ROUND);
        let power = u128::from(10_u64.pow(added));
        digits = digits * power + rest * power / divisor;
        rest = rest * power % divisor;
        digits_after_point += added;
    }
    Some((digits, digits_after_point))
}

/// Whether the quotient of two positive numbers has a finite decimal expansion. This is so when the dividend contains every
/// prime factor of the divisor other than 2 and 5.
fn ends(dividend: u128, divisor: u128) -> bool {
    let mut others = divisor >> divisor.trailing_zeros();
    while others.is_multiple_of(5) {
        others /= 5;
    }
    dividend.is_multiple_of(others)
}

/// The number `unscaled` / 10^`scale`.
struct Scaled {
    /// The digits without the point, with the sign.
    unscaled: BigInt,
    /// The number of digits after the point. A negative number adds zeros in front of the point.
    scale: i64,
}

impl Scaled {
    /// A number as an integer and a scale.
    fn of(number: &Decimal) -> Scaled {
        Scaled {
            unscaled: number.to_unscaled(),
            // A number with 2^63 digits does not fit into memory.
            scale: number.fraction_digits().cast_signed(),
        }
    }

    /// The value as a [`Decimal`]. The error is that it has too many additional zeros.
    fn into_decimal(self) -> Result<Decimal, Failure> {
        let number = Decimal::from_big_unscaled(&self.unscaled, self.scale);
        number.map_err(|_| Limit::Exponent.into())
    }
}

/// Brings two numbers to the larger one of their scales. Returns both integers and that scale.
fn aligned(left: Scaled, right: Scaled) -> Result<(BigInt, BigInt, i64), Limit> {
    let scale = left.scale.max(right.scale);
    let at_scale = |number: Scaled| Ok::<_, Limit>(number.unscaled * BigInt::from(power_of_ten(scale - number.scale)?));
    Ok((at_scale(left)?, at_scale(right)?, scale))
}

/// The quotient of two numbers. It is exact when its decimal expansion is finite. Otherwise it is rounded to 38 significant
/// digits, or to the larger one of the two scales when that keeps more digits.
fn quotient(left: Scaled, right: Scaled) -> Result<Scaled, Limit> {
    let (sign, divisor) = right.unscaled.into_parts();
    let dividend = if sign == Sign::Minus { -left.unscaled } else { left.unscaled };
    let (sign, dividend) = dividend.into_parts();
    let scale = left.scale - right.scale;
    // The expansion is finite when some power of ten makes the dividend a multiple of the divisor. The power has to contain
    // every factor 2 and 5 of the divisor. A factor 5 takes more than 9/4 bits, which bounds their number.
    let factors_of_2 = divisor.trailing_zeros().unwrap_or_default();
    let zeros = factors_of_2.max(divisor.bits() * 4 / 9).cast_signed();
    let scaled = &dividend * power_of_ten(zeros)?;
    let exact = &scaled / &divisor;
    if &exact * &divisor == scaled {
        return Ok(Scaled {
            unscaled: BigInt::from_biguint(sign, exact),
            scale: scale + zeros,
        });
    }
    let most_digits = i64::from(QUOTIENT_DIGITS);
    // The lengths of the operands give the position of the first digit of the quotient up to one. When it is the higher one,
    // the result has one digit too many.
    let digits_before_point = digits_of(&dividend) - digits_of(&divisor) - scale;
    let kept = (most_digits - digits_before_point).max(left.scale).max(right.scale);
    let mut result = &dividend * power_of_ten(kept + 1 - scale)? / &divisor;
    let mut spare = 1;
    if kept == most_digits - digits_before_point && digits_of(&result) > most_digits + 1 && kept > left.scale.max(right.scale) {
        spare = 2;
    }
    // The expansion goes on after these digits, so the quotient is never exactly halfway between two results.
    let unit = power_of_ten(spare)?;
    let is_above_half = &result % &unit * 2_u32 >= unit;
    result /= unit;
    if is_above_half {
        result += 1_u32;
    }
    Ok(Scaled {
        unscaled: BigInt::from_biguint(sign, result),
        scale: kept + 1 - spare,
    })
}

/// The number of decimal digits of an integer.
fn digits_of(number: &BigUint) -> i64 {
    (number.to_radix_be(10).len() as u64).cast_signed()
}

/// A power of ten. The exponent is the difference between a scale and a smaller one, so it is never negative.
///
/// # Errors
///
/// An exponent that does not fit 32 bits belongs to a number with too many digits for a calculation.
fn power_of_ten(exponent: i64) -> Result<BigUint, Limit> {
    let exponent = u32::try_from(exponent).map_err(|_| Limit::AssertionDigits)?;
    Ok(BigUint::from(10_u32).pow(exponent))
}

#[cfg(test)]
mod tests;
