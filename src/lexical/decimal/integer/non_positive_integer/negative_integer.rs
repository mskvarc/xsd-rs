use crate::{
    lexical::{Decimal, DecimalBuf, Integer, IntegerBuf, NonNegativeInteger, NonPositiveInteger, NonPositiveIntegerBuf},
    macros::str_newtype,
};

use super::Overflow;
use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
    str::FromStr,
};

str_newtype! {
    /// Negative integer number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#negativeInteger>
    pub struct NegativeInteger(str);

    /// Owned negative integer number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#negativeInteger>
    pub struct NegativeIntegerBuf(String);

    pub struct InvalidNegativeInteger;

    datatype: "negativeInteger",
    as_ref: as_negative_integer,
    validate: validate,
    parent_forms: {
        as_non_positive_integer: NonPositiveInteger, NonPositiveIntegerBuf,
        as_integer: Integer, IntegerBuf,
        as_decimal: Decimal, DecimalBuf,
    },
}

impl NegativeInteger {
    /// Returns the canonical form of the absolute value of `self` (without leading zeros).
    pub fn abs(&self) -> &NonNegativeInteger {
        let mut last_zero = 0;
        for (i, c) in self.0.bytes().enumerate() {
            match c {
                b'-' => (),
                b'0' => last_zero = i,
                _ => return unsafe { NonNegativeInteger::new_unchecked(&self.0[i..]) },
            }
        }

        unsafe { NonNegativeInteger::new_unchecked(&self.0[last_zero..]) }
    }

    fn as_canonical_str(&self) -> &str {
        self.abs().as_str()
    }

    #[inline(always)]
    /// Interprets this lexical form as a
    /// [`NegativeInteger`](crate::NegativeInteger) value.
    pub fn value(&self) -> crate::NegativeInteger {
        use num_bigint::BigInt;
        unsafe { crate::NegativeInteger::new_unchecked(BigInt::from_str(self.as_str()).unwrap()) }
    }
}

impl PartialEq for NegativeInteger {
    fn eq(&self, other: &Self) -> bool {
        self.as_canonical_str() == other.as_canonical_str()
    }
}

impl Eq for NegativeInteger {}

impl Hash for NegativeInteger {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.as_canonical_str().hash(h)
    }
}

impl Ord for NegativeInteger {
    fn cmp(&self, other: &Self) -> Ordering {
        // The larger the absolute value, the lower the number.
        other.abs().cmp(self.abs())
    }
}

impl PartialOrd for NegativeInteger {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl NegativeIntegerBuf {
    /// Returns the owned `-1` lexical form.
    pub fn minus_one() -> Self {
        unsafe { Self::new_unchecked("-1".to_string()) }
    }
}

macro_rules! number_conversion {
	{ $($ty:ty),* } => {
		$(
			impl TryFrom<$ty> for NegativeIntegerBuf {
				type Error = InvalidNegativeInteger<$ty>;

				fn try_from(i: $ty) -> Result<Self, Self::Error> {
					Self::new(i.to_string()).map_err(|_| InvalidNegativeInteger(i))
				}
			}

			impl<'a> TryFrom<&'a NegativeInteger> for $ty {
				type Error = Overflow;

				fn try_from(i: &'a NegativeInteger) -> Result<Self, Overflow> {
					i.as_str().parse().map_err(|_| Overflow)
				}
			}

			impl TryFrom<NegativeIntegerBuf> for $ty {
				type Error = Overflow;

				fn try_from(i: NegativeIntegerBuf) -> Result<Self, Overflow> {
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
                Some(b'-') => State::NonEmptyInteger,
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
    fn non_positive_parent() {
        let n = NegativeInteger::new("-5").unwrap();
        let parent: &NonPositiveInteger = n.as_non_positive_integer();
        assert_eq!(parent.as_str(), "-5");
    }

    #[test]
    fn order() {
        let ascending = ["-100", "-99", "-10", "-9", "-2", "-1"].map(|s| NegativeInteger::new(s).unwrap());
        for (i, a) in ascending.iter().enumerate() {
            for (j, b) in ascending.iter().enumerate() {
                assert_eq!(a.cmp(b), i.cmp(&j), "{a} <=> {b}");
            }
        }

        assert_eq!(NegativeInteger::new("-009").unwrap().cmp(NegativeInteger::new("-9").unwrap()), Ordering::Equal);
        assert!(NegativeInteger::new("-010").unwrap() < NegativeInteger::new("-9").unwrap());
    }

    #[test]
    fn from_number() {
        assert_eq!(NegativeIntegerBuf::try_from(-5i32).unwrap().as_str(), "-5");
        assert_eq!(NegativeIntegerBuf::try_from(i128::MIN).unwrap().as_str(), i128::MIN.to_string());

        assert_eq!(NegativeIntegerBuf::try_from(0i32).unwrap_err().0, 0);
        assert_eq!(NegativeIntegerBuf::try_from(5i32).unwrap_err().0, 5);
        assert_eq!(NegativeIntegerBuf::try_from(0u8).unwrap_err().0, 0);
        assert_eq!(NegativeIntegerBuf::try_from(5u8).unwrap_err().to_string(), "invalid xsd:negativeInteger `5`");
    }
}
