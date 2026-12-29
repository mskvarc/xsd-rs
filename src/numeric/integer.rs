//! `xs:integer`.

use crate::{
    Context,
    Datatype,
    Error,
    XsdType,
    canonical_text::debug_as_text,
    kernel::{
        number::whole::{self, Whole},
        number_form,
    },
    numeric::{Decimal, canonical::is_canonical_integer},
    scan::{
        fault::Expected,
        numeral::{self, IntegerNumeral},
    },
    xsd_type::{
        read_from_str,
        sealed::{Internal, LexicalMapping},
        total_cmp,
    },
};
use alloc::string::String;
use core::{cmp::Ordering, fmt};

/// A value of `xs:integer`, an integer of any size (XSD 1.1 Part 2 section 3.4.13).
///
/// A literal is digits with an optional sign, and never has a point. Reading, comparing, hashing and printing take time
/// linear in the number of digits.
///
/// ```
/// use xsd_rs::numeric::Integer;
///
/// let count: Integer = xsd_rs::parse("-00000000000000000000000000000000000000000012")?;
/// assert_eq!(count.to_string(), "-12");
/// assert_eq!(i64::try_from(&count)?, -12);
/// assert_eq!(i128::try_from(count)?, -12);
/// assert!(xsd_rs::parse::<Integer>("12.0").is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[doc(alias("BigInt", "i128", "u128"))]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Integer(pub(super) Decimal);

impl Integer {
    /// Whether the value is below zero.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.0.is_negative()
    }

    /// The number of digits, without leading zeros. At least 1.
    ///
    /// It tells you how much work a conversion to a binary integer is.
    #[must_use]
    pub fn total_digits(&self) -> u64 {
        self.0.total_digits()
    }

    /// The nearest `f64`, as [`Decimal::to_f64_nearest`] gives it.
    ///
    /// ```
    /// use xsd_rs::numeric::Integer;
    ///
    /// // No `f64` lies between 2^53 and 2^53 + 2.
    /// let count = Integer::from(9_007_199_254_740_993_i64);
    /// assert_eq!(count.to_f64_nearest(), 9_007_199_254_740_992.0);
    /// ```
    #[doc(alias("as_f64", "to_f64"))]
    #[must_use]
    pub fn to_f64_nearest(&self) -> f64 {
        self.0.to_f64_nearest()
    }

    /// The integer with this sign and these digits.
    #[inline]
    pub(super) fn from_short(number: Whole) -> Integer {
        Integer(Decimal::from_integer(number.is_negative, number.digits.into()))
    }

    /// The value of a numeral.
    #[inline]
    pub(super) fn from_numeral(numeral: &IntegerNumeral<'_>) -> Integer {
        Integer(Decimal::from_integer_numeral(numeral))
    }

    /// The value as a decimal.
    #[cfg(any(feature = "bigdecimal-0_4", feature = "num-bigint-0_4", feature = "num-bigint-0_5"))]
    pub(crate) fn as_decimal(&self) -> &Decimal {
        &self.0
    }
}

impl LexicalMapping for Integer {
    #[inline]
    fn check(literal: &str, _: Internal) -> Result<(), Error> {
        if number_form::is_integer(literal.as_bytes()) {
            return Ok(());
        }
        if let Some(fault) = numeral::fault_at_start(literal, Expected::Digit) {
            return Err(Error::lexical(Datatype::Integer, fault));
        }
        match numeral::fault_of_integer(literal) {
            None => Ok(()),
            Some(fault) => Err(Error::lexical(Datatype::Integer, fault)),
        }
    }

    #[inline]
    fn read_common<R>(literal: &str, _: Internal, then: impl FnOnce(Integer) -> R) -> Option<R> {
        whole::integer(literal.as_bytes()).map(Integer::from_short).map(then)
    }

    #[inline]
    fn read(literal: &str, _: &Context<'_>, _: Internal) -> Result<Integer, Error> {
        if let Some(fault) = numeral::fault_at_start(literal, Expected::Digit) {
            return Err(Error::lexical(Datatype::Integer, fault));
        }
        read_any(literal)
    }

    #[inline]
    fn is_canonical(literal: &str, _: Internal) -> bool {
        is_canonical_integer(literal)
    }
}

/// Reads a literal of any length.
#[inline(never)]
fn read_any(literal: &str) -> Result<Integer, Error> {
    match numeral::integer(literal) {
        Ok(numeral) => Ok(Integer::from_numeral(&numeral)),
        Err(fault) => Err(Error::lexical(Datatype::Integer, fault)),
    }
}

impl XsdType for Integer {
    const DATATYPE: Datatype = Datatype::Integer;

    fn total_cmp(&self, other: &Integer) -> Ordering {
        self.cmp(other)
    }

    fn append_to(&self, text: &mut String) {
        self.0.append_to(text);
    }
}

// By hand, because a derive takes the order of the decimals, which first writes both with as many digits after the point.
impl Ord for Integer {
    #[inline]
    fn cmp(&self, other: &Integer) -> Ordering {
        self.0.cmp_integer(&other.0)
    }
}

impl PartialOrd for Integer {
    #[inline]
    fn partial_cmp(&self, other: &Integer) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

read_from_str!(Integer);

total_cmp! {
    numeric::Integer: "10", "9";
}

/// Writes the canonical representation, with no `+` and no leading zeros.
///
/// A width, a fill, `+` and `0` in the format work as they do for Rust integers. A precision has no effect, because the
/// text is always the exact value.
impl fmt::Display for Integer {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

debug_as_text!(Integer);
