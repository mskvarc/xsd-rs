//! The value nearest to a numeral (`floatLexicalMap` and `doubleLexicalMap` of XSD 1.1 Part 2 section E.1).

use crate::{
    numeric::float::{binary::Binary, power_of_ten::PowerOfTen},
    scan::{
        find,
        numeral::{self, FloatNumeral, IntegerNumeral, Sign, without_leading_zeros},
    },
};
use alloc::{format, string::String};
use core::str;

/// The parser of Rust reads every exponent up to this one exactly. It passes over the last digits of a much larger one,
/// because it takes the number for infinite or zero, whatever the digits before the exponent are.
const LARGEST_EXPONENT: u64 = 65_536;

/// The value nearest to the number that the literal writes with this exponent. Of two that are equally near it is the
/// one with an even significand.
///
/// `None` never happens, because the parser of Rust reads every numeral of XSD.
#[inline]
pub(super) fn read<F: Binary>(literal: &str, exponent: Option<IntegerNumeral<'_>>) -> Option<F> {
    let is_near = |exponent: IntegerNumeral<'_>| exponent.magnitude().is_some_and(|magnitude| magnitude <= LARGEST_EXPONENT);
    if exponent.is_none_or(is_near) {
        literal.parse().ok()
    } else {
        with_near_exponent(literal)?.parse().ok()
    }
}

/// The value nearest to `digits` * 10^`exponent`, when it is the product or the quotient of two values, as it is for most
/// literals.
///
/// IEEE 754 rounds such a result to the value nearest to it.
#[inline]
fn exact_operation<F: Binary>(digits: u64, exponent: i32) -> Option<F> {
    let digits = F::from_integer(digits).filter(|_| F::ROUNDS_ONCE)?;
    let power = *F::POWERS_OF_TEN.get(exponent.unsigned_abs() as usize)?;
    Some(if exponent < 0 { digits / power } else { digits * power })
}

/// The value nearest to `digits` * 10^`exponent`. Of two that are equally near it is the one with an even significand.
///
/// `None` when the calculated product does not decide, because the number lies too close to the middle between two values, and
/// for a value that is subnormal or infinite.
#[inline]
pub(super) fn nearest<F: Binary>(digits: u64, exponent: i32) -> Option<F> {
    if let Some(magnitude) = exact_operation(digits, exponent) {
        return Some(magnitude);
    }
    if digits == 0 {
        return F::from_integer(0);
    }
    let power = PowerOfTen::of(exponent)?;
    let zeros = digits.leading_zeros();
    let (high, low) = power.times(digits << zeros);
    // The highest bit of the product is the last one or the one before it, and it moves to the end.
    let is_low = 1 - (high >> 63);
    let (high, low) = if is_low == 1 { (high << 1 | low >> 63, low << 1) } else { (high, low) };
    // The significand is the upper part, and half of its last bit is the highest one of the rest.
    let half = 1 << (63 - F::SIGNIFICAND_BITS);
    let rest = high % (2 * half);
    let (above, carry) = low.overflowing_add(PRODUCT_ERROR);
    if above <= PRODUCT_ERROR && rest + u64::from(carry) == half {
        return None;
    }
    let significand = (high / half).div_ceil(2);
    // The product is a number from 1 to 2 with the highest bit alone before its point.
    F::normal(significand, power.exponent + 64 - zeros.cast_signed() - i32::from(is_low == 1))
}

/// How far the exact product can lie above the one that is calculated, in units of the last of its 128 bits. The shift by one
/// place doubles the error of the product.
const PRODUCT_ERROR: u64 = 2 * (PowerOfTen::ERROR + 1);

/// The number of a literal written as a fraction of 1 whose first digit is not a zero.
///
/// The exponent alone then says whether the number is in the range of the values, whatever the length of the literal. Far
/// outside the range one exponent is as good as another.
///
/// It reads the literal again. With the two numerals as arguments every other literal would cost more, because they then
/// have to stay in registers up to here.
#[cold]
fn with_near_exponent(literal: &str) -> Option<String> {
    let FloatNumeral::Number { mantissa, exponent } = numeral::float(literal).ok()? else {
        return None;
    };
    let integer = without_leading_zeros(mantissa.integer);
    let zeros = match integer {
        [] => find(mantissa.fraction, |digit| digit != b'0'),
        [..] => 0,
    };
    let exponent = exponent.map_or(0, |numeral| {
        // No literal has enough digits to undo an exponent that is too large for a `u64`.
        let magnitude = i128::from(numeral.magnitude().unwrap_or(u64::MAX));
        if numeral.sign == Sign::Minus { -magnitude } else { magnitude }
    });
    let exponent = (exponent + integer.len() as i128 - zeros as i128).clamp(-1000, 1000);
    let sign = if mantissa.sign == Sign::Minus { "-" } else { "" };
    let integer = str::from_utf8(integer).ok()?;
    let fraction = str::from_utf8(mantissa.fraction.split_at(zeros).1).ok()?;
    Some(format!("{sign}0.{integer}{fraction}E{exponent}"))
}

#[cfg(test)]
mod tests {
    use crate::numeric::float::{
        binary::Binary,
        nearest::nearest,
        shortest::{Shortest, shortest},
    };
    use alloc::format;
    use core::fmt::Debug;

    /// The next number of a `SplitMix64` generator.
    fn random(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (*state ^ (*state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// The number of random values, of which a build without optimization takes a few.
    const COUNT: usize = if cfg!(debug_assertions) { 200_000 } else { 20_000_000 };

    /// Asserts that the value nearest to a decimal is that of the standard library, if the calculation decides about it. It
    /// says whether it does.
    fn assert_nearest<F: Binary + Debug>(digits: u64, exponent: i32) -> bool {
        let value = nearest::<F>(digits, exponent);
        value.is_some_and(|value| {
            let text = format!("{digits}e{exponent}");
            assert_eq!(Some(value), text.parse::<F>().ok(), "{text}");
            true
        })
    }

    #[test]
    fn the_nearest_value_is_that_of_the_standard_library() {
        let mut state = 7;
        let mut unknown = 0;
        for _ in 0..COUNT {
            let digits = random(&mut state) >> (random(&mut state) % 64);
            let exponent = i32::try_from(random(&mut state) % 600).unwrap() - 310;
            assert_nearest::<f64>(digits, exponent);
            unknown += usize::from(!assert_nearest::<f64>(digits, exponent % 40));
            unknown += usize::from(!assert_nearest::<f32>(digits, exponent % 15));
        }
        // Half of the integers with one bit more than a significand lie in the middle.
        assert!(unknown < COUNT / 20, "{unknown} of {COUNT} numbers are left to the standard library");
    }

    #[test]
    fn a_number_in_the_middle_of_two_values_is_left_open_or_goes_to_the_even_one() {
        for (digits, exponent) in [
            (9_007_199_254_740_993, 0),
            (9_007_199_254_740_995, 0),
            (90_071_992_547_409_930, -1),
            (45_035_996_273_704_975, -1),
        ] {
            assert_nearest::<f64>(digits, exponent);
        }
        for digits in [16_777_217, 16_777_219, 33_554_434, 33_554_438] {
            assert_nearest::<f32>(digits, 0);
        }
        // Beside the largest value, the smallest normal one and zero.
        for (digits, exponent) in [
            (17_976_931_348_623_157, 292),
            (17_976_931_348_623_159, 292),
            (22_250_738_585_072_014, -324),
            (22_250_738_585_072_011, -324),
            (0, -400),
        ] {
            assert_nearest::<f64>(digits, exponent);
        }
    }

    #[test]
    fn the_shortest_digits_are_those_of_the_standard_library() {
        let mut state = 8;
        let mut unknown = 0;
        for _ in 0..COUNT {
            let value = f64::from_bits(random(&mut state) >> 1);
            let Some((significand, exponent)) = value.regular_parts() else {
                continue;
            };
            let Some(Shortest { digits, last_digit, exponent }) = shortest(significand, exponent) else {
                unknown += 1;
                continue;
            };
            let text = format!("{digits}{last_digit}e{}", exponent - 1);
            assert_eq!(text.parse(), Ok(value), "{text}");
            // The standard library writes the nearest one of the shortest texts too.
            let digits = format!("{digits}{last_digit}");
            let expected = format!("{value:e}").replace('.', "");
            assert_eq!(Some(digits.trim_end_matches('0')), expected.split('e').next(), "{value:e}");
        }
        assert!(unknown < COUNT / 1_000, "{unknown} of {COUNT} values are left to the standard library");
    }
}
