//! The shortest decimal number that reads as a value.

use crate::numeric::float::power_of_ten::PowerOfTen;

/// The number of bits behind the point of the scaled value that its upper half has.
const FRACTION_BITS: u32 = 6;

/// How far the scaled value and half a unit together can lie above what is calculated for them, in units of 2^-64.
///
/// The error of the product is less than four units of a number that is 2^6 times as fine, so what the last shift drops is most
/// of it.
const ERROR: u64 = 4;

/// The number `digits` * 10^`exponent`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Shortest {
    /// Fifteen or sixteen digits, which can end in zeros.
    pub(super) digits: u64,
    /// The digit behind them, which is 0 when the shortest number has at most sixteen.
    pub(super) last_digit: u64,
    /// The power of ten that the last of the sixteen digits counts.
    pub(super) exponent: i32,
}

/// The shortest decimal number that reads as `significand` * 2^`exponent`, and among those of its length the one nearest to
/// the value.
///
/// The significand has at most 53 bits, and the next value on either side has the next significand. `None` when the
/// calculated numbers do not decide, because the value or an end of its interval lies too close to a decimal number or to the
/// middle between two of them.
#[inline]
pub(super) fn shortest(significand: u64, exponent: i32) -> Option<Shortest> {
    // The value is scaled so that one unit of its significand is at least 0.1 and less than 1. Then at most one integer reads
    // as the value, and otherwise one more digit is always enough. The factor is the logarithm of 2 for the base 10.
    let power = ((exponent * 315_653) >> 20) + 1;
    let scale = PowerOfTen::of(-power)?;
    // One unit lies between 2^`unit` and 2^(`unit` + 1), and `unit` is one of -4 to -1.
    let unit = exponent + scale.exponent;
    let (high, low) = scale.times(significand << (FRACTION_BITS.cast_signed() + 1 + unit));
    let integer = high >> FRACTION_BITS;
    let fraction = high << (64 - FRACTION_BITS) | low >> FRACTION_BITS;
    // The numbers up to half a unit away read as the value.
    let half_unit = scale.high >> -unit;
    // Where two of these numbers are closer than the error, an exact calculation can give another answer.
    let is_near = |left: u64, right: u64| left.wrapping_sub(right).wrapping_add(ERROR) <= 2 * ERROR;
    let above = fraction.wrapping_add(half_unit);
    let (rest, tenth) = fraction.carrying_mul(10, 1 << 63);
    if is_near(fraction, half_unit) || is_near(above, 0) || rest > u64::MAX - 10 * ERROR {
        return None;
    }
    let is_integer_below = fraction < half_unit;
    let is_integer_above = above < fraction;
    let last_digit = if is_integer_below || is_integer_above { 0 } else { tenth };
    let digits = integer + u64::from(is_integer_above);
    let (digits, last_digit, exponent) = if digits < 100_000_000 {
        // A `float` has six to eight digits.
        let all = 10 * digits + last_digit;
        if digits < 1_000_000 {
            (all * 100_000_000, 0, power - 9)
        } else {
            (all * 10_000_000, 0, power - 8)
        }
    } else {
        (digits, last_digit, power)
    };
    // Only the smallest subnormal values have fewer digits.
    (digits >= FIFTEEN_DIGITS).then_some(Shortest { digits, last_digit, exponent })
}

/// 10^14, the first number of fifteen digits.
const FIFTEEN_DIGITS: u64 = 100_000_000_000_000;
