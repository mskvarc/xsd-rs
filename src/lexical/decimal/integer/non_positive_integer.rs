use crate::macros::str_newtype;

use super::{Decimal, DecimalBuf, Integer, IntegerBuf, NonNegativeInteger, Overflow, Sign};
use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
    str::FromStr,
};

mod negative_integer;

pub use negative_integer::*;

str_newtype! {
    /// Non positive integer number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#nonPositiveInteger>
    pub struct NonPositiveInteger(str);

    /// Owned non positive integer number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#nonPositiveInteger>
    pub struct NonPositiveIntegerBuf(String);

    pub struct InvalidNonPositiveInteger;

    datatype: "nonPositiveInteger",
    as_ref: as_non_positive_integer,
    validate: validate,
    parent_forms: {
        as_integer: Integer, IntegerBuf,
        as_decimal: Decimal, DecimalBuf,
    },
}

impl NonPositiveInteger {
    /// Returns `true` if `self` is negative
    /// and `false` is the number is zero.
    pub fn is_negative(&self) -> bool {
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
                _ => return Sign::Negative,
            }
        }

        Sign::Zero
    }

    /// Returns the absolute value of `self`.
    ///
    /// The returned integer is in canonical form (without leading zeros).
    pub fn abs(&self) -> &NonNegativeInteger {
        let mut last_zero = 0;
        for (i, c) in self.0.bytes().enumerate() {
            match c {
                b'+' | b'-' => (),
                b'0' => last_zero = i,
                _ => return unsafe { NonNegativeInteger::new_unchecked(&self.0[i..]) },
            }
        }

        unsafe { NonNegativeInteger::new_unchecked(&self.0[last_zero..]) }
    }

    #[inline(always)]
    /// Interprets this lexical form as a
    /// [`NonPositiveInteger`](crate::NonPositiveInteger) value.
    pub fn value(&self) -> crate::NonPositiveInteger {
        use num_bigint::BigInt;
        unsafe { crate::NonPositiveInteger::new_unchecked(BigInt::from_str(self.as_str()).unwrap()) }
    }
}

impl PartialEq for NonPositiveInteger {
    fn eq(&self, other: &Self) -> bool {
        self.sign() == other.sign() && self.abs() == other.abs()
    }
}

impl Eq for NonPositiveInteger {}

impl Hash for NonPositiveInteger {
    fn hash<H: Hasher>(&self, h: &mut H) {
        match self.sign() {
            Sign::Zero => 0.hash(h),
            sign => {
                sign.hash(h);
                self.abs().hash(h)
            }
        }
    }
}

impl Ord for NonPositiveInteger {
    fn cmp(&self, other: &Self) -> Ordering {
        let sign = self.sign();
        let other_sign = other.sign();
        match sign.cmp(&other_sign) {
            Ordering::Equal => {
                let a = &self.abs();
                let b = &other.abs();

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

impl PartialOrd for NonPositiveInteger {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl NonPositiveIntegerBuf {
    /// Returns the owned `0` lexical form.
    pub fn zero() -> Self {
        unsafe { Self::new_unchecked("0".to_string()) }
    }

    /// Returns the owned `-1` lexical form.
    pub fn minus_one() -> Self {
        unsafe { Self::new_unchecked("-1".to_string()) }
    }
}

impl Default for NonPositiveIntegerBuf {
    fn default() -> Self {
        Self::zero()
    }
}

macro_rules! number_conversion {
	{ $($ty:ty),* } => {
		$(
			impl TryFrom<$ty> for NonPositiveIntegerBuf {
				type Error = InvalidNonPositiveInteger<$ty>;

				fn try_from(i: $ty) -> Result<Self, Self::Error> {
					Self::new(i.to_string()).map_err(|_| InvalidNonPositiveInteger(i))
				}
			}

			impl<'a> TryFrom<&'a NonPositiveInteger> for $ty {
				type Error = Overflow;

				fn try_from(i: &'a NonPositiveInteger) -> Result<Self, Overflow> {
					// Unsigned integers do not parse `-0`.
					let digits = if i.is_zero() { "0" } else { i.as_str() };
					digits.parse().map_err(|_| Overflow)
				}
			}

			impl TryFrom<NonPositiveIntegerBuf> for $ty {
				type Error = Overflow;

				fn try_from(i: NonPositiveIntegerBuf) -> Result<Self, Overflow> {
					i.as_non_positive_integer().try_into()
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
                Some(b'-') => State::NonEmptyInteger,
                Some(b'+') => State::NonEmptyZero,
                Some(b'0') => State::Zero,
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
        assert_eq!(NonPositiveIntegerBuf::try_from(0u8).unwrap().as_str(), "0");
        assert_eq!(NonPositiveIntegerBuf::try_from(-5i32).unwrap().as_str(), "-5");
        assert_eq!(NonPositiveIntegerBuf::try_from(i128::MIN).unwrap().as_str(), i128::MIN.to_string());

        assert_eq!(NonPositiveIntegerBuf::try_from(5i32).unwrap_err().0, 5);
        assert_eq!(
            NonPositiveIntegerBuf::try_from(5u8).unwrap_err().to_string(),
            "invalid xsd:nonPositiveInteger `5`"
        );
    }

    #[test]
    fn every_zero_is_zero() {
        for input in ["0", "00", "+0", "+00", "-0", "-00"] {
            let zero = NonPositiveInteger::new(input).unwrap();
            assert!(zero.is_zero(), "{input}");
            assert!(!zero.is_negative(), "{input}");
            assert!(matches!(zero.sign(), Sign::Zero), "{input}");
            assert_eq!(zero.abs().as_str(), "0", "{input}");
            assert_eq!(zero.value(), crate::NonPositiveInteger::zero(), "{input}");
            assert_eq!(zero, NonPositiveIntegerBuf::zero().as_non_positive_integer(), "{input}");
            assert_eq!(zero.cmp(NonPositiveInteger::new("-1").unwrap()), Ordering::Greater, "{input}");
            assert!(matches!(u32::try_from(zero), Ok(0)), "{input}");
            assert!(matches!(i32::try_from(zero), Ok(0)), "{input}");
            assert!(matches!(u32::try_from(zero.to_owned()), Ok(0)), "{input}");
        }
    }
}
