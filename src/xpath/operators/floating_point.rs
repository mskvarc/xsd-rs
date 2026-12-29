//! Exact calculations with floating-point numbers, which are split into an integer and a power of two.

use crate::{
    numeric::Decimal,
    xpath::{budget::Budget, failure::Failure},
};
use num_bigint::{BigInt, BigUint, Sign};

/// The number of bits that an `f64` stores for its fraction.
pub(in crate::xpath) const FRACTION_BITS: u32 = 52;

/// The bias of the exponent of an `f64`.
pub(in crate::xpath) const BIAS: u64 = 1023;

/// The biased exponent and the integer mantissa of a finite `f64`. The mantissa includes the leading bit, which the format
/// does not store.
pub(in crate::xpath) fn parts(number: f64) -> (u64, u64) {
    let bits = number.to_bits();
    let (exponent, fraction) = ((bits >> FRACTION_BITS) % 2048, bits % (1 << FRACTION_BITS));
    // A subnormal number has the exponent of the smallest normal numbers and no leading bit.
    if exponent == 0 {
        (1, fraction)
    } else {
        (exponent, 1 << FRACTION_BITS | fraction)
    }
}

/// The quotient of two finite numbers without its fraction. The divisor must not be zero. The result has at most 632 digits.
pub(super) fn whole_quotient(left: f64, right: f64, budget: &mut Budget) -> Result<Decimal, Failure> {
    let ((left_exponent, left_mantissa), (right_exponent, right_mantissa)) = (parts(left), parts(right));
    // Both numbers are written as multiples of the smaller power of two, which then cancels out.
    let dividend = BigUint::from(left_mantissa) << left_exponent.saturating_sub(right_exponent);
    let divisor = BigUint::from(right_mantissa) << right_exponent.saturating_sub(left_exponent);
    // The quotient is less than 2^`bits`, and three bits hold less than one decimal digit.
    let bits = (dividend.bits() + 1).saturating_sub(divisor.bits());
    budget.build_text(usize::try_from(bits / 3 + 1).unwrap_or(usize::MAX))?;
    let sign = if left.is_sign_negative() == right.is_sign_negative() {
        Sign::Plus
    } else {
        Sign::Minus
    };
    let quotient = BigInt::from_biguint(sign, dividend / divisor);
    Decimal::from_big_unscaled(&quotient, 0).map_err(Failure::from)
}
