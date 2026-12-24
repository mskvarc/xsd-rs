use crate::{
    lexical::{Decimal, DecimalBuf, Integer, IntegerBuf, NonNegativeInteger},
    macros::str_newtype,
};

use super::{NonNegativeIntegerBuf, Overflow};
use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
    str::FromStr,
};

str_newtype! {
    /// Positive integer number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#positiveInteger>
    pub struct PositiveInteger(str);

    /// Owned positive integer number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#positiveInteger>
    pub struct PositiveIntegerBuf(String);

    pub struct InvalidPositiveInteger;

    datatype: "positiveInteger",
    as_ref: as_positive_integer,
    validate: validate,
    parent_forms: {
        as_non_negative_integer: NonNegativeInteger, NonNegativeIntegerBuf,
        as_integer: Integer, IntegerBuf,
        as_decimal: Decimal, DecimalBuf,
    },
}

impl PositiveInteger {
    /// Returns the canonical form of `self` (without leading zeros).
    pub fn canonical(&self) -> &Self {
        let mut last_zero = 0;
        for (i, c) in self.0.bytes().enumerate() {
            match c {
                b'+' => (),
                b'0' => last_zero = i,
                _ => return unsafe { Self::new_unchecked(&self.0[i..]) },
            }
        }

        unsafe { Self::new_unchecked(&self.0[last_zero..]) }
    }

    fn as_canonical_str(&self) -> &str {
        self.canonical().as_str()
    }

    #[inline(always)]
    /// Interprets this lexical form as a
    /// [`PositiveInteger`](crate::PositiveInteger) value.
    pub fn value(&self) -> crate::PositiveInteger {
        use num_bigint::BigInt;
        unsafe { crate::PositiveInteger::new_unchecked(BigInt::from_str(self.as_str()).unwrap()) }
    }
}

impl PartialEq for PositiveInteger {
    fn eq(&self, other: &Self) -> bool {
        self.as_canonical_str() == other.as_canonical_str()
    }
}

impl Eq for PositiveInteger {}

impl Hash for PositiveInteger {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.as_canonical_str().hash(h)
    }
}

impl Ord for PositiveInteger {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_non_negative_integer().cmp(other.as_non_negative_integer())
    }
}

impl PartialOrd for PositiveInteger {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PositiveIntegerBuf {
    /// Returns the owned `1` lexical form.
    pub fn one() -> Self {
        unsafe { Self::new_unchecked("1".to_string()) }
    }
}

macro_rules! number_conversion {
	{ $($ty:ty),* } => {
		$(
			impl TryFrom<$ty> for PositiveIntegerBuf {
				type Error = InvalidPositiveInteger<$ty>;

				fn try_from(i: $ty) -> Result<Self, Self::Error> {
					Self::new(i.to_string()).map_err(|_| InvalidPositiveInteger(i))
				}
			}

			impl<'a> TryFrom<&'a PositiveInteger> for $ty {
				type Error = Overflow;

				fn try_from(i: &'a PositiveInteger) -> Result<Self, Overflow> {
					i.as_str().parse().map_err(|_| Overflow)
				}
			}

			impl TryFrom<PositiveIntegerBuf> for $ty {
				type Error = Overflow;

				fn try_from(i: PositiveIntegerBuf) -> Result<Self, Overflow> {
					i.as_str().parse().map_err(|_| Overflow)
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
    }

    let mut state = State::Initial;

    loop {
        state = match state {
            State::Initial => match chars.next() {
                Some(b'+' | b'0') => State::NonEmptyInteger,
                Some(b'1'..=b'9') => State::Integer,
                _ => break false,
            },
            State::NonEmptyInteger => match chars.next() {
                Some(b'0') => State::NonEmptyInteger,
                Some(b'1'..=b'9') => State::Integer,
                _ => break false,
            },
            State::Integer => match chars.next() {
                Some(b'0'..=b'9') => State::Integer,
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
    fn order() {
        let ascending = ["1", "2", "9", "10", "99", "100"].map(|s| PositiveInteger::new(s).unwrap());
        for (i, a) in ascending.iter().enumerate() {
            for (j, b) in ascending.iter().enumerate() {
                assert_eq!(a.cmp(b), i.cmp(&j), "{a} <=> {b}");
            }
        }

        assert_eq!(PositiveInteger::new("+009").unwrap().cmp(PositiveInteger::new("9").unwrap()), Ordering::Equal);
        assert!(PositiveInteger::new("+010").unwrap() > PositiveInteger::new("9").unwrap());
    }

    #[test]
    fn from_number() {
        assert_eq!(PositiveIntegerBuf::try_from(5u8).unwrap().as_str(), "5");
        assert_eq!(PositiveIntegerBuf::try_from(5i32).unwrap().as_str(), "5");
        assert_eq!(PositiveIntegerBuf::try_from(u128::MAX).unwrap().as_str(), u128::MAX.to_string());

        assert_eq!(PositiveIntegerBuf::try_from(0u8).unwrap_err().0, 0);
        assert_eq!(PositiveIntegerBuf::try_from(-5i32).unwrap_err().to_string(), "invalid xsd:positiveInteger `-5`");
    }
}
