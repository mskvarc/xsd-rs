//! A decimal as a binary integer and a number of digits after the point.

#[cfg(any(feature = "assertions", feature = "bigdecimal-0_4"))]
use crate::Error;
use crate::{
    numeric::decimal::{Decimal, form::Form},
    scan::numeral::U64_DIGITS,
};
use alloc::vec::Vec;
use num_bigint::{BigInt, BigUint, Sign};

/// The most digits that are read one chunk after the other.
const FEW: usize = 1_000;

impl Decimal {
    /// The digits without the point, with the sign. The value is this number / 10^[`fraction_digits`](Decimal::fraction_digits).
    pub(crate) fn to_unscaled(&self) -> BigInt {
        let magnitude = match &self.value {
            Form::Small(small) => small.unscaled().into(),
            Form::Large(large) => {
                let digits = large.magnitude().iter().copied().filter(u8::is_ascii_digit).collect::<Vec<_>>();
                number_of(&digits)
            }
        };
        BigInt::from_biguint(if self.is_negative() { Sign::Minus } else { Sign::Plus }, magnitude)
    }

    /// The number `unscaled` / 10^`scale`, with the limit of [`from_scaled_digits`](Decimal::from_scaled_digits).
    #[cfg(any(feature = "assertions", feature = "bigdecimal-0_4"))]
    pub(crate) fn from_big_unscaled(unscaled: &BigInt, scale: i64) -> Result<Decimal, Error> {
        Decimal::from_scaled_digits(unscaled.sign() == Sign::Minus, unscaled.magnitude().to_str_radix(10).as_bytes(), scale)
    }

    /// The integer `magnitude`, or its negative.
    #[cfg(any(feature = "num-bigint-0_4", feature = "num-bigint-0_5"))]
    pub(crate) fn from_big_integer(negative: bool, magnitude: &BigUint) -> Decimal {
        Decimal::from_digits(negative, magnitude.to_str_radix(10).as_bytes(), &[])
    }
}

/// The number that ASCII digits write.
///
/// Reading one chunk after the other costs the square of the length. The two halves of a longer text are joined by one
/// multiplication of numbers of the same size, for which the other crate has faster ways.
fn number_of(digits: &[u8]) -> BigUint {
    if digits.len() <= FEW {
        return with_power(digits).0;
    }
    // Only the lower half needs its power of ten. That of the whole number would be its largest product.
    let (high, low) = digits.split_at(digits.len() / 2);
    let (low, power) = with_power(low);
    number_of(high) * power + low
}

/// The number that ASCII digits write, and the power of ten with as many zeros.
fn with_power(digits: &[u8]) -> (BigUint, BigUint) {
    if digits.len() > FEW {
        let (high, low) = digits.split_at(digits.len() / 2);
        let ((high, power_of_high), (low, power_of_low)) = (with_power(high), with_power(low));
        return (high * &power_of_low + low, power_of_high * power_of_low);
    }
    let of_chunk = |chunk: &[u8]| {
        let append = |(value, power), digit: &u8| (10 * value + u64::from(digit - b'0'), 10 * power);
        chunk.iter().fold((0_u64, 1_u64), append)
    };
    let start = (BigUint::ZERO, BigUint::from(1_u32));
    digits
        .chunks(U64_DIGITS)
        .map(of_chunk)
        .fold(start, |(number, power_of_number), (value, power)| {
            (number * power + value, power_of_number * power)
        })
}
