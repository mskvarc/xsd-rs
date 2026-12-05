use std::{borrow::Borrow, collections::HashSet, fmt, hash::Hash, ops::Deref, str::FromStr};

use lazy_static::lazy_static;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, ToPrimitive, Zero};
use once_cell::unsync::OnceCell;

use crate::{
    Datatype,
    DecimalDatatype,
    Double,
    Float,
    IntDatatype,
    LongDatatype,
    NonNegativeIntegerDatatype,
    NonPositiveIntegerDatatype,
    ParseXsd,
    ShortDatatype,
    UnsignedIntDatatype,
    UnsignedLongDatatype,
    UnsignedShortDatatype,
    XsdValue,
    lexical,
    lexical::LexicalFormOf,
};

pub use num_bigint::Sign;

mod integer;

pub use integer::*;

lazy_static! {
    static ref I64_MIN: BigInt = i64::MIN.into();
    static ref I64_MIN_RATIO: BigRational = I64_MIN.clone().into();
    static ref I32_MIN: BigInt = i32::MIN.into();
    static ref I32_MIN_RATIO: BigRational = I32_MIN.clone().into();
    static ref I16_MIN: BigInt = i16::MIN.into();
    static ref I16_MIN_RATIO: BigRational = I16_MIN.clone().into();
    static ref I8_MIN: BigInt = i8::MIN.into();
    static ref I8_MIN_RATIO: BigRational = I8_MIN.clone().into();
    static ref U64_MAX: BigInt = u64::MAX.into();
    static ref U64_MAX_RATIO: BigRational = U64_MAX.clone().into();
    static ref U32_MAX: BigInt = u32::MAX.into();
    static ref U32_MAX_RATIO: BigRational = U32_MAX.clone().into();
    static ref U16_MAX: BigInt = u16::MAX.into();
    static ref U16_MAX_RATIO: BigRational = U16_MAX.clone().into();
    static ref U8_MAX: BigInt = u8::MAX.into();
    static ref U8_MAX_RATIO: BigRational = U8_MAX.clone().into();
    static ref TEN: BigInt = 10u32.into();
}

/// Decimal number.
///
/// Internally a decimal number is represented as a `BigRational` with a finite
/// decimal representation.
#[derive(Clone)]
pub struct Decimal {
    data: BigRational,
    lexical: OnceCell<lexical::DecimalBuf>,
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.data.eq(&other.data)
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.data.cmp(&other.data)
    }
}

impl Hash for Decimal {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.data.hash(state)
    }
}

impl fmt::Debug for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Decimal({:?})", self.data)
    }
}

/// Checks that a rational has a finite decimal representation.
///
/// This structure will cache some data to avoid reallocation.
/// This way running the check for multiple rational numbers can be slightly
/// more efficient.
#[derive(Default)]
pub struct DecimalCheck {
    set: HashSet<BigInt>,
}

impl DecimalCheck {
    /// Checks whether `r` has a finite decimal representation.
    pub fn is_decimal(&mut self, r: &BigRational) -> bool {
        self.set.clear();

        let mut rem = if *r < BigRational::zero() { -r.numer() } else { r.numer().clone() };

        rem %= r.denom();
        while !rem.is_zero() && !self.set.contains(&rem) {
            self.set.insert(rem.clone());
            rem = (rem * TEN.clone()) % r.denom();
        }

        rem.is_zero()
    }
}

/// Checks that the given rational has a finite decimal representation.
#[inline(always)]
pub fn is_decimal(r: &BigRational) -> bool {
    let mut c = DecimalCheck::default();
    c.is_decimal(r)
}

/// Returns the decimal lexical representation of the given rational number, if
/// any.
pub fn decimal_lexical_representation(r: &BigRational) -> Option<lexical::DecimalBuf> {
    use std::fmt::Write;

    let mut fraction = String::new();
    let mut map = std::collections::HashMap::new();

    let mut rem = if r.is_negative() { -r.numer() } else { r.numer().clone() };

    rem %= r.denom();
    while !rem.is_zero() && !map.contains_key(&rem) {
        map.insert(rem.clone(), fraction.len());
        rem *= TEN.clone();
        fraction.push_str(&(rem.clone() / r.denom()).to_string());
        rem %= r.denom();
    }

    let mut output = if r.is_negative() { "-".to_owned() } else { String::new() };

    output.push_str(&(r.numer() / r.denom()).to_string());

    if rem.is_zero() {
        if !fraction.is_empty() {
            write!(output, ".{}", fraction).unwrap();
        }

        Some(unsafe { lexical::DecimalBuf::new_unchecked(output) })
    } else {
        None
    }
}

impl Decimal {
    /// Creates a new decimal number from a rational number.
    ///
    /// # Safety
    ///
    /// The input rational number must have a finite decimal representation.
    pub unsafe fn new_unchecked(r: BigRational) -> Self {
        Self {
            data: r,
            lexical: OnceCell::new(),
        }
    }

    /// Borrows the underlying rational number.
    #[inline(always)]
    pub fn as_big_rational(&self) -> &BigRational {
        &self.data
    }

    /// Consumes this value, returning the underlying rational number.
    #[inline(always)]
    pub fn into_big_rational(self) -> BigRational {
        self.data
    }

    /// Returns the decimal `0`.
    #[inline(always)]
    pub fn zero() -> Self {
        Self {
            data: BigRational::zero(),
            lexical: OnceCell::new(),
        }
    }

    /// Checks whether this decimal is `0`.
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        self.data.is_zero()
    }

    /// Checks whether this decimal is strictly greater than `0`.
    #[inline(always)]
    pub fn is_positive(&self) -> bool {
        self.data.is_positive()
    }

    /// Checks whether this decimal is strictly less than `0`.
    #[inline(always)]
    pub fn is_negative(&self) -> bool {
        self.data.is_negative()
    }

    /// Borrows this decimal as an [`Integer`], if it has no fractional part.
    pub fn as_integer(&self) -> Option<&Integer> {
        if self.data.is_integer() {
            Some(Integer::from_bigint_ref(self.data.numer()))
        } else {
            None
        }
    }

    /// Converts this decimal into an [`Integer`], if it has no fractional
    /// part.
    pub fn into_integer(self) -> Option<Integer> {
        if self.data.is_integer() {
            Some(Integer::from(self.data.numer().clone())) // TODO avoid cloning.
        } else {
            None
        }
    }

    /// Returns the most specific `xsd:decimal`-derived datatype this value
    /// belongs to.
    pub fn decimal_type(&self) -> DecimalDatatype {
        if self.data.is_integer() {
            if self.data >= BigRational::zero() {
                if self.data > BigRational::zero() {
                    if self.data <= *U8_MAX_RATIO {
                        UnsignedShortDatatype::UnsignedByte.into()
                    } else if self.data <= *U16_MAX_RATIO {
                        UnsignedShortDatatype::UnsignedShort.into()
                    } else if self.data <= *U32_MAX_RATIO {
                        UnsignedIntDatatype::UnsignedInt.into()
                    } else if self.data <= *U64_MAX_RATIO {
                        UnsignedLongDatatype::UnsignedLong.into()
                    } else {
                        NonNegativeIntegerDatatype::PositiveInteger.into()
                    }
                } else {
                    UnsignedShortDatatype::UnsignedByte.into()
                }
            } else if self.data >= *I8_MIN_RATIO {
                ShortDatatype::Byte.into()
            } else if self.data >= *I16_MIN_RATIO {
                ShortDatatype::Short.into()
            } else if self.data >= *I32_MIN_RATIO {
                IntDatatype::Int.into()
            } else if self.data >= *I64_MIN_RATIO {
                LongDatatype::Long.into()
            } else {
                NonPositiveIntegerDatatype::NegativeInteger.into()
            }
        } else {
            DecimalDatatype::Decimal
        }
    }

    /// Returns the lexical representation of this decimal, computing and
    /// caching it on first use.
    #[inline(always)]
    pub fn lexical_representation(&self) -> &lexical::DecimalBuf {
        self.lexical.get_or_init(|| decimal_lexical_representation(&self.data).unwrap())
    }

    /// Converts this decimal into an [`f64`], if it is representable.
    pub fn as_f64(&self) -> Option<f64> {
        self.data.to_f64()
    }

    /// Converts this decimal into an [`f32`], if it is representable.
    pub fn as_f32(&self) -> Option<f32> {
        self.data.to_f32()
    }

    /// Converts this decimal into an `xsd:float` value, if it is
    /// representable.
    pub fn as_float(&self) -> Option<Float> {
        self.as_f32().map(Float::from)
    }

    /// Converts this decimal into an `xsd:double` value, if it is
    /// representable.
    pub fn as_double(&self) -> Option<Double> {
        self.as_f64().map(Double::from)
    }
}

impl fmt::Display for Decimal {
    #[inline(always)]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.lexical_representation().fmt(f)
    }
}

impl<'a> From<&'a lexical::Decimal> for Decimal {
    #[inline(always)]
    fn from(value: &'a lexical::Decimal) -> Self {
        value.to_owned().into()
    }
}

impl From<lexical::DecimalBuf> for Decimal {
    #[inline(always)]
    fn from(value: lexical::DecimalBuf) -> Self {
        // Either part may have no digits (`.5`, `1.`), and the sign applies to
        // the whole number (`-1.5` is not `-1 + 0.5`). So the integer part,
        // sign included, and the fraction digits are read as one integer,
        // scaled down by the number of fraction digits.
        let (integer_part, fractional_part) = value.parts();
        let fraction = fractional_part.map_or("", lexical::FractionalPart::as_str);
        let mut digits = String::with_capacity(integer_part.as_str().len() + fraction.len());
        digits.push_str(integer_part.as_str());
        digits.push_str(fraction);
        let numer: BigInt = digits.parse().expect("an integer lexical form followed by digits is an integer lexical form");
        let denom = num_traits::pow(TEN.clone(), fraction.len());
        let data = BigRational::new(numer, denom);

        Self { data, lexical: value.into() }
    }
}

impl FromStr for Decimal {
    type Err = lexical::InvalidDecimal;

    #[inline(always)]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let l = lexical::DecimalBuf::new(s.to_owned())?;
        Ok(l.into())
    }
}

macro_rules! from_int {
	($($ty:ident),*) => {
		$(
			impl From<$ty> for Decimal {
				fn from(value: $ty) -> Self {
					Self {
						data: BigInt::from(value).into(),
						lexical: OnceCell::new()
					}
				}
			}
		)*
	};
}

from_int!(u8, u16, u32, u64, i8, i16, i32, i64, usize, isize);

macro_rules! try_into_int {
	($($ty:ident),*) => {
		$(
			impl TryFrom<Decimal> for $ty {
				type Error = FromDecimalError;

				fn try_from(value: Decimal) -> Result<Self, FromDecimalError> {
					match value.as_integer() {
						Some(i) => {
							i.try_into().map_err(|_| FromDecimalError)
						}
						None => Err(FromDecimalError)
					}
				}
			}

			impl<'a> TryFrom<&'a Decimal> for $ty {
				type Error = FromDecimalError;

				fn try_from(value: &'a Decimal) -> Result<Self, FromDecimalError> {
					match value.as_integer() {
						Some(i) => {
							i.try_into().map_err(|_| FromDecimalError)
						}
						None => Err(FromDecimalError)
					}
				}
			}
		)*
	};
}

/// Error raised when a [`Decimal`] cannot be converted into the target type.
#[derive(Debug, thiserror::Error)]
#[error("decimal number conversion failed")]
pub struct FromDecimalError;

try_into_int!(u8, u16, u32, u64, i8, i16, i32, i64, usize, isize);

impl TryFrom<Decimal> for f32 {
    type Error = FromDecimalError;

    fn try_from(value: Decimal) -> Result<Self, Self::Error> {
        value.as_f32().ok_or(FromDecimalError)
    }
}

impl TryFrom<Decimal> for Float {
    type Error = FromDecimalError;

    fn try_from(value: Decimal) -> Result<Self, Self::Error> {
        value.as_float().ok_or(FromDecimalError)
    }
}

impl TryFrom<Decimal> for f64 {
    type Error = FromDecimalError;

    fn try_from(value: Decimal) -> Result<Self, Self::Error> {
        value.as_f64().ok_or(FromDecimalError)
    }
}

impl TryFrom<Decimal> for Double {
    type Error = FromDecimalError;

    fn try_from(value: Decimal) -> Result<Self, Self::Error> {
        value.as_double().ok_or(FromDecimalError)
    }
}

impl From<BigInt> for Decimal {
    #[inline(always)]
    fn from(value: BigInt) -> Self {
        Self {
            data: value.into(),
            lexical: OnceCell::new(),
        }
    }
}

impl From<Integer> for Decimal {
    #[inline(always)]
    fn from(value: Integer) -> Self {
        let n: BigInt = value.into();
        n.into()
    }
}

impl AsRef<BigRational> for Decimal {
    #[inline(always)]
    fn as_ref(&self) -> &BigRational {
        &self.data
    }
}

impl Borrow<BigRational> for Decimal {
    #[inline(always)]
    fn borrow(&self) -> &BigRational {
        &self.data
    }
}

impl Deref for Decimal {
    type Target = BigRational;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

/// Error raised when trying to create a decimal value from a rational without
/// finite decimal representation.
#[derive(Debug, thiserror::Error)]
#[error("no decimal representation for rational number {0}")]
pub struct NoDecimalRepresentation(pub BigRational);

impl TryFrom<BigRational> for Decimal {
    type Error = NoDecimalRepresentation;

    #[inline(always)]
    fn try_from(value: BigRational) -> Result<Self, Self::Error> {
        if is_decimal(&value) {
            Ok(unsafe { Self::new_unchecked(value) })
        } else {
            Err(NoDecimalRepresentation(value))
        }
    }
}

impl From<Decimal> for BigRational {
    #[inline(always)]
    fn from(value: Decimal) -> Self {
        value.data
    }
}

impl XsdValue for Decimal {
    #[inline(always)]
    fn datatype(&self) -> Datatype {
        self.decimal_type().into()
    }
}

impl ParseXsd for Decimal {
    type LexicalForm = lexical::Decimal;
}

impl LexicalFormOf<Decimal> for lexical::Decimal {
    type ValueError = std::convert::Infallible;

    fn try_as_value(&self) -> Result<Decimal, Self::ValueError> {
        Ok(self.value())
    }
}

/// Error raised when a floating point value has no decimal representation.
#[derive(Debug, thiserror::Error)]
pub enum NonDecimalFloat {
    /// The value is not a number.
    #[error("float is NaN")]
    Nan,

    /// The value is positive infinity.
    #[error("float is positive infinity")]
    PositiveInfinity,

    /// The value is negative infinity.
    #[error("float is negative infinity")]
    NegativeInfinity,
}

impl TryFrom<Float> for Decimal {
    type Error = NonDecimalFloat;

    fn try_from(value: Float) -> Result<Self, Self::Error> {
        if value.is_nan() {
            Err(NonDecimalFloat::Nan)
        } else if value.is_infinite() {
            if value.is_positive() {
                Err(NonDecimalFloat::PositiveInfinity)
            } else {
                Err(NonDecimalFloat::NegativeInfinity)
            }
        } else {
            Ok(BigRational::from_float(value.into_f32()).unwrap().try_into().unwrap())
        }
    }
}

impl TryFrom<Double> for Decimal {
    type Error = NonDecimalFloat;

    fn try_from(value: Double) -> Result<Self, Self::Error> {
        if value.is_nan() {
            Err(NonDecimalFloat::Nan)
        } else if value.is_infinite() {
            if value.is_sign_positive() {
                Err(NonDecimalFloat::PositiveInfinity)
            } else {
                Err(NonDecimalFloat::NegativeInfinity)
            }
        } else {
            Ok(BigRational::from_float(*value).unwrap().try_into().unwrap())
        }
    }
}
