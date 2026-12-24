use crate::macros::str_newtype;

use super::{Decimal, DecimalBuf, Integer, IntegerBuf, Overflow, Sign};
use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
    str::FromStr,
};

mod positive_integer;

pub use positive_integer::*;

str_newtype! {
    /// Non negative integer number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#nonNegativeInteger>
    pub struct NonNegativeInteger(str);

    /// Owned non negative integer number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#nonNegativeInteger>
    pub struct NonNegativeIntegerBuf(String);

    pub struct InvalidNonNegativeInteger;

    datatype: "nonNegativeInteger",
    as_ref: as_non_negative_integer,
    validate: validate,
    parent_forms: {
        as_integer: Integer, IntegerBuf,
        as_decimal: Decimal, DecimalBuf,
    },
}

impl NonNegativeInteger {
    /// Returns `true` if `self` is positive
    /// and `false` is the number is zero.
    pub fn is_positive(&self) -> bool {
        for c in self.0.bytes() {
            match c {
                b'+' | b'-' | b'0' => (),
                _ => return true,
            }
        }

        false
    }

    /// Returns `true` if `self` is zero
    /// and `false` otherwise.
    pub fn is_zero(&self) -> bool {
        for c in self.0.bytes() {
            if !matches!(c, b'+' | b'-' | b'0') {
                return false;
            }
        }

        true
    }

    /// Returns the sign of this integer.
    pub fn sign(&self) -> Sign {
        for c in self.0.bytes() {
            match c {
                b'+' | b'-' | b'0' => (),
                _ => return Sign::Positive,
            }
        }

        Sign::Zero
    }

    /// Returns the canonical form of `self` (without sign or leading zeros).
    pub fn canonical(&self) -> &Self {
        let mut last_zero = 0;
        for (i, c) in self.0.bytes().enumerate() {
            match c {
                b'+' | b'-' => (),
                b'0' => last_zero = i,
                _ => return unsafe { Self::new_unchecked(&self.0[i..]) },
            }
        }

        unsafe { Self::new_unchecked(&self.0[last_zero..]) }
    }

    #[inline(always)]
    fn as_canonical_str(&self) -> &str {
        self.canonical().as_str()
    }

    #[inline(always)]
    /// Interprets this lexical form as a
    /// [`NonNegativeInteger`](crate::NonNegativeInteger) value.
    pub fn value(&self) -> crate::NonNegativeInteger {
        use num_bigint::BigInt;
        unsafe { crate::NonNegativeInteger::new_unchecked(BigInt::from_str(self.as_str()).unwrap()) }
    }
}

impl PartialEq for NonNegativeInteger {
    fn eq(&self, other: &Self) -> bool {
        self.as_canonical_str() == other.as_canonical_str()
    }
}

impl Eq for NonNegativeInteger {}

impl Hash for NonNegativeInteger {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.as_canonical_str().hash(h)
    }
}

impl Ord for NonNegativeInteger {
    fn cmp(&self, other: &Self) -> Ordering {
        let sign = self.sign();
        let other_sign = other.sign();
        match sign.cmp(&other_sign) {
            Ordering::Equal => {
                let a = &self.canonical().0;
                let b = &other.canonical().0;

                match a.len().cmp(&b.len()) {
                    Ordering::Equal => {
                        if sign.is_negative() {
                            a.cmp(b).reverse()
                        } else {
                            a.cmp(b)
                        }
                    }
                    other => {
                        if sign.is_negative() {
                            other.reverse()
                        } else {
                            other
                        }
                    }
                }
            }
            other => other,
        }
    }
}

impl PartialOrd for NonNegativeInteger {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl NonNegativeIntegerBuf {
    /// Returns the owned `0` lexical form.
    pub fn zero() -> Self {
        unsafe { Self::new_unchecked("0".to_string()) }
    }

    /// Returns the owned `1` lexical form.
    pub fn one() -> Self {
        unsafe { Self::new_unchecked("1".to_string()) }
    }
}

impl Default for NonNegativeIntegerBuf {
    fn default() -> Self {
        Self::zero()
    }
}

macro_rules! from_unsigned {
	{ $($ty:ty),* } => {
		$(
			impl From<$ty> for NonNegativeIntegerBuf {
				fn from(i: $ty) -> Self {
					unsafe { NonNegativeIntegerBuf::new_unchecked(i.to_string()) }
				}
			}
		)*
	};
}

from_unsigned! {
    u8,
    u16,
    u32,
    u64,
    u128,
    usize
}

macro_rules! try_from_signed {
	{ $($ty:ty),* } => {
		$(
			impl TryFrom<$ty> for NonNegativeIntegerBuf {
				type Error = InvalidNonNegativeInteger<$ty>;

				fn try_from(i: $ty) -> Result<Self, Self::Error> {
					Self::new(i.to_string()).map_err(|_| InvalidNonNegativeInteger(i))
				}
			}
		)*
	};
}

try_from_signed! {
    i8,
    i16,
    i32,
    i64,
    i128,
    isize
}

macro_rules! number_conversion {
	{ $($ty:ty),* } => {
		$(
			impl<'a> TryFrom<&'a NonNegativeInteger> for $ty {
				type Error = Overflow;

				fn try_from(i: &'a NonNegativeInteger) -> Result<Self, Overflow> {
					// Unsigned integers do not parse `-0`.
					i.canonical().as_str().parse().map_err(|_| Overflow)
				}
			}

			impl TryFrom<NonNegativeIntegerBuf> for $ty {
				type Error = Overflow;

				fn try_from(i: NonNegativeIntegerBuf) -> Result<Self, Overflow> {
					// Unsigned integers do not parse `-0`.
					i.canonical().as_str().parse().map_err(|_| Overflow)
				}
			}
		)*
	};
}

number_conversion! {
    u8,
    i8,
    u16,
    i16,
    u32,
    i32,
    u64,
    i64,
    u128,
    i128,
    usize,
    isize
}

fn validate(s: &str) -> bool {
    check(s.bytes())
}

fn check<C: Iterator<Item = u8>>(mut chars: C) -> bool {
    enum State {
        Initial,
        NonEmptyInteger,
        Integer,
        NonEmptyZero,
        Zero,
    }

    let mut state = State::Initial;

    loop {
        state = match state {
            State::Initial => match chars.next() {
                Some(b'+') => State::NonEmptyInteger,
                Some(b'-') => State::NonEmptyZero,
                Some(b'0'..=b'9') => State::Integer,
                _ => break false,
            },
            State::NonEmptyInteger => match chars.next() {
                Some(b'0'..=b'9') => State::Integer,
                _ => break false,
            },
            State::Integer => match chars.next() {
                Some(b'0'..=b'9') => State::Integer,
                Some(_) => break false,
                None => break true,
            },
            State::NonEmptyZero => match chars.next() {
                Some(b'0') => State::Zero,
                _ => break false,
            },
            State::Zero => match chars.next() {
                Some(b'0') => State::Zero,
                Some(_) => break false,
                None => break true,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_number() {
        assert_eq!(NonNegativeIntegerBuf::from(0u8).as_str(), "0");
        assert_eq!(NonNegativeIntegerBuf::from(u128::MAX).as_str(), u128::MAX.to_string());
        assert_eq!(NonNegativeIntegerBuf::try_from(0i32).unwrap().as_str(), "0");
        assert_eq!(NonNegativeIntegerBuf::try_from(5i32).unwrap().as_str(), "5");

        assert_eq!(NonNegativeIntegerBuf::try_from(-5i32).unwrap_err().0, -5);
        assert_eq!(
            NonNegativeIntegerBuf::try_from(-1i8).unwrap_err().to_string(),
            "invalid xsd:nonNegativeInteger `-1`"
        );
    }

    #[test]
    fn every_zero_is_zero() {
        for input in ["0", "00", "+0", "+00", "-0", "-00"] {
            let zero = NonNegativeInteger::new(input).unwrap();
            assert!(zero.is_zero(), "{input}");
            assert!(!zero.is_positive(), "{input}");
            assert!(matches!(zero.sign(), Sign::Zero), "{input}");
            assert_eq!(zero.canonical().as_str(), "0", "{input}");
            assert_eq!(zero.value(), crate::NonNegativeInteger::zero(), "{input}");
            assert_eq!(zero, NonNegativeIntegerBuf::zero().as_non_negative_integer(), "{input}");
            assert_eq!(zero.cmp(NonNegativeInteger::new("1").unwrap()), Ordering::Less, "{input}");
            assert!(matches!(u32::try_from(zero), Ok(0)), "{input}");
            assert!(matches!(i32::try_from(zero), Ok(0)), "{input}");
            assert!(matches!(u32::try_from(zero.to_owned()), Ok(0)), "{input}");
        }
    }
}
