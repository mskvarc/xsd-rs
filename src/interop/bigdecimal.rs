//! Conversions with `BigDecimal` of `bigdecimal` 0.4.
//!
//! Every decimal and every integer has a counterpart. A `BigDecimal` has an exponent, so a few characters can stand for a
//! number with billions of zeros. One that needs more than 131,072 zeros that it does not hold is refused before any is
//! written.

use crate::{
    Datatype,
    Error,
    numeric::{Decimal, Integer},
};
use bigdecimal::BigDecimal;

/// The same number as a `BigDecimal` of `bigdecimal`.
///
/// The scale is [`Decimal::fraction_digits`] and never negative. `BigDecimal` prints and hashes such a number without
/// extra zeros. As here, two equal values have equal hashes, whatever their scales are.
///
/// `BigDecimal` is binary, so the cost grows faster than the number of digits. A million digits take a few tenths of a
/// second. Before you convert a number from an untrusted source, check [`Decimal::total_digits`] and refuse one that's
/// too long.
///
/// ```
/// use bigdecimal::BigDecimal;
/// use xsd_rs::numeric::Decimal;
///
/// let price: Decimal = xsd_rs::parse("12.50")?;
/// assert_eq!(BigDecimal::from(price).to_string(), "12.5");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl From<Decimal> for BigDecimal {
    fn from(value: Decimal) -> BigDecimal {
        BigDecimal::from(&value)
    }
}

/// The same number as a `BigDecimal` of `bigdecimal`, as for an owned [`Decimal`].
impl From<&Decimal> for BigDecimal {
    fn from(value: &Decimal) -> BigDecimal {
        // The digits are bytes in memory, so their number fits an `i64`.
        BigDecimal::from_bigint(value.to_unscaled(), value.fraction_digits().cast_signed())
    }
}

/// The same number as a `BigDecimal` of `bigdecimal`. The scale is 0, and the cost is that of a [`Decimal`] with as
/// many digits.
impl From<Integer> for BigDecimal {
    fn from(value: Integer) -> BigDecimal {
        BigDecimal::from(&value)
    }
}

/// The same number as a `BigDecimal` of `bigdecimal`, as for an owned [`Integer`].
impl From<&Integer> for BigDecimal {
    fn from(value: &Integer) -> BigDecimal {
        BigDecimal::from(value.as_decimal())
    }
}

/// The same number as the `BigDecimal` of `bigdecimal`. The scale isn't part of the value, so it's lost.
///
/// If the number written out in full needs more than 131,072 zeros that it doesn't already have, it's
/// [`Unsupported`](crate::error::ErrorKind::Unsupported). It's refused before the zeros take memory.
///
/// The zeros of any other number are written out. The eight characters `1e131072` are enough for a [`Decimal`] that
/// keeps 128 KiB, and making it takes three times as much. If you read many numbers from an untrusted source, limit
/// their scales first.
///
/// ```
/// use bigdecimal::BigDecimal;
/// use xsd_rs::{error::Limit, numeric::Decimal};
///
/// let total = BigDecimal::new(1250.into(), 2);
/// assert_eq!(Decimal::try_from(total)?.to_string(), "12.5");
///
/// let error = Decimal::try_from(BigDecimal::new(1.into(), 4_000_000_000)).unwrap_err();
/// assert_eq!(error.limit(), Some(Limit::Exponent));
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl TryFrom<BigDecimal> for Decimal {
    type Error = Error;

    fn try_from(number: BigDecimal) -> Result<Decimal, Error> {
        Decimal::try_from(&number)
    }
}

/// The same number, as for an owned `BigDecimal` of `bigdecimal`.
impl TryFrom<&BigDecimal> for Decimal {
    type Error = Error;

    fn try_from(number: &BigDecimal) -> Result<Decimal, Error> {
        let (unscaled, scale) = number.as_bigint_and_scale();
        Decimal::from_big_unscaled(&unscaled, scale)
    }
}

/// The same number as the `BigDecimal` of `bigdecimal`.
///
/// A number with a fraction is refused as [`ValueSpace`](crate::error::ErrorKind::ValueSpace). A number that can't
/// become a [`Decimal`] is [`Unsupported`](crate::error::ErrorKind::Unsupported), whether it's an integer or not.
impl TryFrom<BigDecimal> for Integer {
    type Error = Error;

    fn try_from(number: BigDecimal) -> Result<Integer, Error> {
        Integer::try_from(&number)
    }
}

/// The same number, as for an owned `BigDecimal` of `bigdecimal`.
impl TryFrom<&BigDecimal> for Integer {
    type Error = Error;

    fn try_from(number: &BigDecimal) -> Result<Integer, Error> {
        let number = Decimal::try_from(number).map_err(|error| error.of_part_of(Datatype::Integer))?;
        Integer::try_from(number)
    }
}
