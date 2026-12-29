//! Conversions with `BigInt` of `num-bigint` 0.4. Every integer has a counterpart in both directions.

use crate::numeric::{Decimal, Integer, conversion::FromDecimal};
use num_bigint::{BigInt, Sign};

/// The same number as a `BigInt` of `num-bigint` 0.4.
///
/// `BigInt` is binary, so the cost grows faster than the number of digits. A million digits take a few tenths of a
/// second. Before you convert a number from an untrusted source, check [`Integer::total_digits`] and refuse one that's
/// too long.
///
/// ```
/// use num_bigint::BigInt;
/// use xsd_rs::numeric::Integer;
///
/// let count: Integer = xsd_rs::parse("340282366920938463463374607431768211456")?;
/// assert_eq!(BigInt::from(count), BigInt::from(2).pow(128));
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl From<Integer> for BigInt {
    fn from(value: Integer) -> BigInt {
        BigInt::from(&value)
    }
}

/// The same number as a `BigInt` of `num-bigint` 0.4, as for an owned [`Integer`].
impl From<&Integer> for BigInt {
    fn from(value: &Integer) -> BigInt {
        value.as_decimal().to_unscaled()
    }
}

/// The same number as the `BigInt` of `num-bigint` 0.4. The cost grows faster than the number of digits, as in the other
/// direction.
impl From<BigInt> for Integer {
    fn from(number: BigInt) -> Integer {
        Integer::from(&number)
    }
}

/// The same number, as for an owned `BigInt` of `num-bigint` 0.4.
impl From<&BigInt> for Integer {
    fn from(number: &BigInt) -> Integer {
        Integer::from_held(Decimal::from_big_integer(number.sign() == Sign::Minus, number.magnitude()))
    }
}
