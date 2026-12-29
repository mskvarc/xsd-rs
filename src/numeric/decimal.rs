//! `xs:decimal`.

use crate::{
    Datatype,
    Error,
    XsdType,
    canonical_text::{append, debug_as_text},
    error::Limit,
    numeric::decimal::{form::Form, large::Large, small::Small},
    scan::numeral::{IntegerNumeral, Sign, without_leading_zeros},
    xsd_type::{read_from_str, total_cmp},
};
use alloc::{string::String, vec};
use core::{cmp::Ordering, fmt};

mod form;
mod large;
mod literal;
mod nearest;
mod small;
#[cfg(any(feature = "assertions", feature = "bigdecimal-0_4", feature = "num-bigint-0_4", feature = "num-bigint-0_5"))]
mod unscaled;

/// The largest number of zeros in the plain notation of a number that the number was not given with.
const MOST_ADDED_ZEROS: usize = 131_072;

/// A value of `xs:decimal`, a decimal number of any size (XSD 1.1 Part 2 section 3.3.3).
///
/// Nothing is rounded. Reading, comparing, hashing and printing take time linear in the number of digits. Zeros at
/// either end aren't part of the value, so `2.0` and `2.00` are equal and print as `2`. There's no negative zero.
///
/// ```
/// use xsd_rs::numeric::Decimal;
///
/// let price: Decimal = xsd_rs::parse("+0012.50")?;
/// assert_eq!(price.to_string(), "12.5");
/// assert_eq!(price, Decimal::new(1250, 2)?);
/// assert!(price > Decimal::from(12));
/// # Ok::<(), xsd_rs::Error>(())
/// ```
///
/// The canonical text is also a number in JSON and SQL. The type compares numbers and doesn't calculate. To calculate,
/// convert it to a `BigDecimal` with the feature `bigdecimal-0_4`, or take the nearest `f64` with
/// [`to_f64_nearest`](Decimal::to_f64_nearest).
///
/// A `&Decimal` converts into a Rust integer too, so you don't have to copy a long number to find out that it doesn't
/// fit.
///
/// ```
/// use xsd_rs::numeric::Decimal;
///
/// let total: Decimal = xsd_rs::parse("300.0")?;
/// assert_eq!(i64::try_from(&total)?, 300);
/// assert!(u8::try_from(&total).is_err());
/// assert!(i64::try_from(&Decimal::new(125, 1)?).is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[doc(alias = "BigDecimal")]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Decimal {
    /// The value in the one form that it has.
    value: Form,
}

impl Decimal {
    /// The number `unscaled` / 10^`scale`, so `1250` with a scale of 2 is 12.5.
    ///
    /// ```
    /// use xsd_rs::numeric::Decimal;
    ///
    /// assert_eq!(Decimal::new(-5, 1)?.to_string(), "-0.5");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Unsupported`](crate::error::ErrorKind::Unsupported) when the number written out in full has more than
    /// 131,072 zeros that `unscaled` doesn't have.
    pub fn new(unscaled: i128, scale: u32) -> Result<Decimal, Error> {
        Decimal::from_unscaled(unscaled < 0, unscaled.unsigned_abs(), scale)
    }

    /// The number `magnitude` / 10^`scale`, or its negative, as for [`new`](Decimal::new).
    pub(crate) fn from_unscaled(negative: bool, mut magnitude: u128, scale: u32) -> Result<Decimal, Error> {
        // Zeros at the end behind the point are no part of the value, and zero has nothing else there.
        let mut scale = if magnitude == 0 { 0 } else { scale };
        while scale > 0 && magnitude.is_multiple_of(10) {
            magnitude /= 10;
            scale -= 1;
        }
        match Small::scale_of(scale) {
            Some(scale) => Ok(Decimal::from_parts(negative, magnitude, scale)),
            None => Decimal::from_scaled_digits(negative, Small::new(false, magnitude, 0).magnitude().as_str().as_bytes(), scale.into()),
        }
    }

    /// Whether the value is below zero.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        match &self.value {
            Form::Small(small) => small.is_negative(),
            Form::Large(large) => large.is_negative(),
        }
    }

    /// Whether the value is an integer.
    ///
    /// ```
    /// use xsd_rs::numeric::Decimal;
    ///
    /// let balance: Decimal = xsd_rs::parse("-12.0")?;
    /// assert!(balance.is_integer());
    /// assert!(balance.is_negative());
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn is_integer(&self) -> bool {
        self.fraction_digits() == 0
    }

    /// The number of digits, without zeros that don't change the value. At least 1.
    ///
    /// This is what the facet `totalDigits` limits (XSD 1.1 Part 2 section 4.3.11). It is the smallest `t` for which
    /// the value is `i` / 10^`n` with `|i|` below 10^`t` and `n` at most `t`. It also tells you how much work a
    /// conversion to another number type is.
    ///
    /// ```
    /// use xsd_rs::numeric::Decimal;
    ///
    /// let digits = |literal| {
    ///     xsd_rs::parse::<Decimal>(literal)
    ///         .map(|value| (value.total_digits(), value.fraction_digits()))
    /// };
    /// assert_eq!(digits("100")?, (3, 0));
    /// assert_eq!(digits("12.50")?, (3, 1));
    /// assert_eq!(digits("0.001")?, (3, 3));
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias = "precision")]
    #[must_use]
    pub fn total_digits(&self) -> u64 {
        match &self.value {
            Form::Small(small) => small.digits().max(small.scale().into()).into(),
            Form::Large(large) => large.total_digits() as u64,
        }
    }

    /// Whether the digits fit 128 bits with at most 38 of them after the point, so that there are at most 39.
    #[cfg(feature = "assertions")]
    pub(crate) fn fits_128_bits(&self) -> bool {
        matches!(self.value, Form::Small(_))
    }

    /// The number of digits after the point, without trailing zeros. This is what the facet `fractionDigits` limits
    /// (XSD 1.1 Part 2 section 4.3.12).
    #[doc(alias = "scale")]
    #[must_use]
    pub fn fraction_digits(&self) -> u64 {
        match &self.value {
            Form::Small(small) => small.scale().into(),
            Form::Large(large) => large.fraction_digits() as u64,
        }
    }

    /// The number `digits` / 10^`scale`, or its negative, for ASCII digits with any zeros at either end.
    ///
    /// The error is [`Unsupported`](crate::error::ErrorKind::Unsupported) when the plain notation of the number needs too
    /// many zeros that `digits` does not hold.
    fn from_scaled_digits(negative: bool, digits: &[u8], scale: i64) -> Result<Decimal, Error> {
        let zeros = |count: u64| {
            let count = usize::try_from(count).ok().filter(|count| *count <= MOST_ADDED_ZEROS);
            let zeros = count.map(|count| vec![b'0'; count]);
            zeros.ok_or_else(|| Error::unsupported(Datatype::Decimal, Limit::Exponent))
        };
        let digits = without_leading_zeros(digits);
        if digits.is_empty() {
            return Ok(Decimal::from_integer(false, 0));
        }
        let places = scale.unsigned_abs();
        let point = usize::try_from(places).ok().and_then(|places| digits.len().checked_sub(places));
        match (scale, point) {
            (..0, _) => Ok(Decimal::from_digits(negative, &[digits, zeros(places)?.as_slice()].concat(), &[])),
            (0.., Some(point)) => {
                let (integer, fraction) = digits.split_at(point);
                Ok(Decimal::from_digits(negative, integer, fraction))
            }
            (0.., None) => {
                // The first of the zeros stands before the point.
                let zeros = zeros(1 + places - digits.len() as u64)?;
                Ok(Decimal::from_digits(negative, &[], &[zeros.split_at(1).1, digits].concat()))
            }
        }
    }

    /// The value of the ASCII digits on both sides of a point, with any zeros at either end.
    ///
    /// It gives a number the one form that it has. Whoever makes a value goes through here, or has a number for
    /// [`from_parts`](Decimal::from_parts) without zeros at its end.
    #[cold]
    fn from_digits(negative: bool, integer: &[u8], fraction: &[u8]) -> Decimal {
        let (integer, fraction) = (without_leading_zeros(integer), without_trailing_zeros(fraction));
        let value = match Small::from_digits(negative, integer, fraction) {
            Some(small) => Form::Small(small),
            None => Form::Large(Large::from_digits(negative, integer, fraction)),
        };
        Decimal { value }
    }

    /// The number `unscaled` / 10^`scale`, or its negative, in the small form. `unscaled` ends in no zero unless `scale` is
    /// 0, and `scale` is at most 38.
    #[inline]
    pub(crate) fn from_parts(negative: bool, unscaled: u128, scale: u8) -> Decimal {
        Decimal {
            value: Form::Small(Small::new(negative, unscaled, scale)),
        }
    }

    /// The absolute value. `None` when it needs the large form.
    pub(crate) fn magnitude(&self) -> Option<tempora::Decimal> {
        match &self.value {
            Form::Small(small) => tempora::Decimal::new(small.unscaled(), small.scale()).ok(),
            Form::Large(_) => None,
        }
    }

    /// The integer with this sign and this absolute value.
    pub(crate) const fn from_integer(negative: bool, magnitude: u128) -> Decimal {
        Decimal {
            value: Form::Small(Small::integer(negative, magnitude)),
        }
    }

    /// The value of a numeral without a point.
    #[inline]
    pub(super) fn from_integer_numeral(numeral: &IntegerNumeral<'_>) -> Decimal {
        let negative = numeral.sign == Sign::Minus;
        match numeral.magnitude() {
            Some(magnitude) => Decimal::from_integer(negative, magnitude.into()),
            None => Decimal::from_digits(negative, numeral.digits, &[]),
        }
    }

    /// A number of characters that the canonical representation has at most.
    pub(crate) fn text_room(&self) -> usize {
        match &self.value {
            Form::Small(small) => small.text_room(),
            Form::Large(large) => large.signed().len(),
        }
    }

    /// The value with the other sign.
    #[cfg(feature = "assertions")]
    pub(crate) fn negated(&self) -> Decimal {
        let value = match &self.value {
            Form::Small(small) => Form::Small(Small::new(!small.is_negative(), small.unscaled(), small.scale())),
            Form::Large(large) => Form::Large(large.negated()),
        };
        Decimal { value }
    }

    /// How the value compares with zero.
    pub(crate) fn cmp_zero(&self) -> Ordering {
        match &self.value {
            Form::Small(small) if small.unscaled() == 0 => Ordering::Equal,
            Form::Small(_) | Form::Large(_) if self.is_negative() => Ordering::Less,
            Form::Small(_) | Form::Large(_) => Ordering::Greater,
        }
    }

    /// The integer that the digits write, with the sign, and the number of digits behind the point. `None` when 128 bits do not
    /// hold the integer.
    #[inline]
    pub(crate) fn in_128_bits(&self) -> Option<(i128, u8)> {
        let Form::Small(small) = &self.value else { return None };
        let unscaled = i128::try_from(small.unscaled()).ok()?;
        Some((if small.is_negative() { -unscaled } else { unscaled }, small.scale()))
    }

    /// The value as a binary integer, when it is an integer that `T` holds.
    pub(crate) fn to_native<T: TryFrom<i128> + TryFrom<u128>>(&self) -> Option<T> {
        match &self.value {
            Form::Small(small) if small.scale() > 0 => None,
            Form::Small(small) if small.is_negative() => T::try_from(0_i128.checked_sub_unsigned(small.unscaled())?).ok(),
            Form::Small(small) => T::try_from(small.unscaled()).ok(),
            Form::Large(_) => None,
        }
    }
}

impl XsdType for Decimal {
    const DATATYPE: Datatype = Datatype::Decimal;

    fn total_cmp(&self, other: &Decimal) -> Ordering {
        self.cmp(other)
    }

    fn append_to(&self, text: &mut String) {
        match self.value.short_text() {
            Some(short) => short.append_to(text),
            None => append(self, text),
        }
    }
}

read_from_str!(Decimal);

total_cmp! {
    numeric::Decimal: "10", "9.5";
}

/// The order of the numbers.
impl Ord for Decimal {
    #[inline]
    fn cmp(&self, other: &Decimal) -> Ordering {
        if let (Form::Small(left), Form::Small(right)) = (&self.value, &other.value)
            && let Some(order) = left.cmp_short(right)
        {
            return order;
        }
        self.cmp_long(other)
    }
}

impl Decimal {
    /// The order of two integers. They have no digits after the point, so nothing asks for the number of these.
    #[inline]
    pub(super) fn cmp_integer(&self, other: &Decimal) -> Ordering {
        if let (Form::Small(left), Form::Small(right)) = (&self.value, &other.value)
            && let Some(order) = left.cmp_integer(right)
        {
            return order;
        }
        self.cmp_long(other)
    }

    /// The order of two numbers of any size.
    #[inline(never)]
    fn cmp_long(&self, other: &Decimal) -> Ordering {
        match (self.is_negative(), other.is_negative()) {
            (false, false) => self.value.cmp_magnitude(&other.value),
            (true, true) => other.value.cmp_magnitude(&self.value),
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
        }
    }
}

impl PartialOrd for Decimal {
    #[inline]
    fn partial_cmp(&self, other: &Decimal) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Writes the canonical representation, with no `+`, no zeros that don't change the value, and no point for an integer.
///
/// A width, a fill, `+` and `0` in the format work as they do for Rust integers. A precision has no effect, because the
/// text is always the exact value.
///
/// ```
/// use xsd_rs::numeric::Decimal;
///
/// let price: Decimal = xsd_rs::parse("12.50")?;
/// assert_eq!(
///     format!("{price}|{price:>7}|{price:+}"),
///     "12.5|   12.5|+12.5"
/// );
/// assert_eq!(format!("{price:.2}"), "12.5");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
impl fmt::Display for Decimal {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.value, f)
    }
}

debug_as_text!(Decimal);

/// The digits before the zeros at the end.
fn without_trailing_zeros(mut digits: &[u8]) -> &[u8] {
    while let [rest @ .., b'0'] = digits {
        digits = rest;
    }
    digits
}

#[cfg(test)]
mod tests;
