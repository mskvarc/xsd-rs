use crate::macros::str_newtype;

use super::{Decimal, DecimalBuf, Overflow, Sign};
use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
    str::FromStr,
};

mod non_negative_integer;
mod non_positive_integer;

pub use non_negative_integer::*;
pub use non_positive_integer::*;

str_newtype! {
    /// Integer number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#integer>
    pub struct Integer(str);

    /// Owned integer number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#integer>
    pub struct IntegerBuf(String);

    pub struct InvalidInteger;

    datatype: "integer",
    as_ref: as_integer,
    validate: validate,
    parent_forms: {
        as_decimal: Decimal, DecimalBuf,
    },
}

impl Integer {
    /// Returns `true` if `self` is positive
    /// and `false` is the number is zero or negative.
    pub fn is_positive(&self) -> bool {
        let mut sign_positive = true;
        for c in self.0.bytes() {
            match c {
                b'+' | b'0' => (),
                b'-' => sign_positive = false,
                _ => return sign_positive,
            }
        }

        false
    }

    /// Returns `true` if `self` is negative
    /// and `false` is the number is zero or positive.
    pub fn is_negative(&self) -> bool {
        self.sign().is_negative()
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

    /// Returns `true` if `self` is positive or zero
    /// and `false` if it is negative.
    pub fn is_non_negative(&self) -> bool {
        !self.sign().is_negative()
    }

    /// Returns the sign of this integer.
    pub fn sign(&self) -> Sign {
        let mut sign_positive = true;
        for c in self.0.bytes() {
            match c {
                b'+' | b'0' => (),
                b'-' => sign_positive = false,
                _ => {
                    if sign_positive {
                        return Sign::Positive;
                    } else {
                        return Sign::Negative;
                    }
                }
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

    /// Returns the canonical form of `self` (without leading zeros).
    ///
    /// The result borrows from `self`, so a negative integer is returned as
    /// it is: its leading zeros follow the `-` and cannot be left out.
    pub fn canonical(&self) -> &Self {
        if self.is_zero() {
            unsafe { Self::new_unchecked(&self.0[self.0.len() - 1..]) }
        } else {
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
    }

    #[inline(always)]
    /// Interprets this lexical form as an [`Integer`](crate::Integer) value.
    pub fn value(&self) -> crate::Integer {
        crate::Integer::from_str(self.as_str()).unwrap()
    }
}

impl PartialEq for Integer {
    fn eq(&self, other: &Self) -> bool {
        self.sign() == other.sign() && self.abs() == other.abs()
    }
}

impl Eq for Integer {}

impl Hash for Integer {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.sign().hash(h);
        self.abs().hash(h)
    }
}

impl Ord for Integer {
    fn cmp(&self, other: &Self) -> Ordering {
        let sign = self.sign();
        let other_sign = other.sign();
        match sign.cmp(&other_sign) {
            Ordering::Equal => {
                let a = self.abs().as_bytes();
                let b = other.abs().as_bytes();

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

impl PartialOrd for Integer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl IntegerBuf {
    /// Returns the owned `0` lexical form.
    pub fn zero() -> Self {
        unsafe { Self::new_unchecked("0".to_string()) }
    }

    /// Returns the owned `1` lexical form.
    pub fn one() -> Self {
        unsafe { Self::new_unchecked("1".to_string()) }
    }
}

impl Default for IntegerBuf {
    fn default() -> Self {
        Self::zero()
    }
}

macro_rules! number_conversion {
	{ $($ty:ty),* } => {
		$(
			impl From<$ty> for IntegerBuf {
				fn from(i: $ty) -> Self {
					unsafe { IntegerBuf::new_unchecked(i.to_string()) }
				}
			}

			impl<'a> TryFrom<&'a Integer> for $ty {
				type Error = Overflow;

				fn try_from(i: &'a Integer) -> Result<Self, Overflow> {
					// Unsigned integers do not parse `-0`.
					i.canonical().as_str().parse().map_err(|_| Overflow)
				}
			}

			impl TryFrom<IntegerBuf> for $ty {
				type Error = Overflow;

				fn try_from(i: IntegerBuf) -> Result<Self, Overflow> {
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
    }

    let mut state = State::Initial;

    loop {
        state = match state {
            State::Initial => match chars.next() {
                Some(b'+') => State::NonEmptyInteger,
                Some(b'-') => State::NonEmptyInteger,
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_01() {
        Integer::new("0").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_02() {
        Integer::new("+").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_03() {
        Integer::new("-").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_04() {
        Integer::new("012+").unwrap();
    }

    #[test]
    fn parse_05() {
        Integer::new("+42").unwrap();
    }

    #[test]
    fn parse_06() {
        Integer::new("-42").unwrap();
    }

    #[test]
    fn abs_01() {
        assert_eq!(Integer::new("01").unwrap().abs().as_str(), "1")
    }

    #[test]
    fn abs_02() {
        assert_eq!(Integer::new("00").unwrap().abs().as_str(), "0")
    }

    #[test]
    fn abs_03() {
        assert_eq!(Integer::new("+00000").unwrap().abs().as_str(), "0")
    }

    #[test]
    fn abs_04() {
        assert_eq!(Integer::new("-00000").unwrap().abs().as_str(), "0")
    }

    #[test]
    fn abs_05() {
        assert_eq!(Integer::new("-00100").unwrap().abs().as_str(), "100")
    }

    #[test]
    fn eq_01() {
        assert_eq!(Integer::new("+001").unwrap(), Integer::new("1").unwrap())
    }

    #[test]
    fn eq_02() {
        assert_ne!(Integer::new("-001").unwrap(), Integer::new("1").unwrap())
    }

    #[test]
    fn eq_03() {
        assert_eq!(Integer::new("-000").unwrap(), Integer::new("+0").unwrap())
    }

    #[test]
    fn zero_to_number() {
        for input in ["0", "00", "+0", "+00", "-0", "-00"] {
            let zero = Integer::new(input).unwrap();
            assert!(matches!(u32::try_from(zero), Ok(0)), "{input}");
            assert!(matches!(i32::try_from(zero), Ok(0)), "{input}");
            assert!(matches!(u32::try_from(zero.to_owned()), Ok(0)), "{input}");
        }

        assert!(matches!(i32::try_from(Integer::new("-005").unwrap()), Ok(-5)));
        assert!(matches!(u32::try_from(Integer::new("+005").unwrap()), Ok(5)));
        assert!(u32::try_from(Integer::new("-5").unwrap()).is_err());
    }

    #[test]
    fn equality_agrees_with_order() {
        let hash = |n: &Integer| {
            let mut hasher = std::hash::DefaultHasher::new();
            n.hash(&mut hasher);
            hasher.finish()
        };

        let inputs = ["-10", "-010", "-5", "-05", "-005", "-0", "0", "+0", "00", "5", "+5", "005", "+005", "10"];
        for a in inputs.map(|s| Integer::new(s).unwrap()) {
            for b in inputs.map(|s| Integer::new(s).unwrap()) {
                assert_eq!(a == b, a.cmp(b) == Ordering::Equal, "{a} == {b}");
                assert_eq!(a == b, a.value() == b.value(), "{a} == {b}");
                assert!(a != b || hash(a) == hash(b), "{a} and {b} are equal, their hashes are not");
            }
        }
    }

    #[test]
    fn sign_predicates() {
        for (sign, inputs) in [
            (Sign::Negative, ["-5", "-05", "-10"]),
            (Sign::Zero, ["0", "+0", "-0"]),
            (Sign::Positive, ["5", "+5", "005"]),
        ] {
            for input in inputs {
                let n = Integer::new(input).unwrap();
                assert_eq!(n.sign(), sign, "{input}");
                assert_eq!(n.is_negative(), sign.is_negative(), "{input}");
                assert_eq!(n.is_zero(), sign.is_zero(), "{input}");
                assert_eq!(n.is_positive(), sign.is_positive(), "{input}");
            }
        }
    }

    #[test]
    fn non_negative() {
        for input in ["0", "+0", "-0", "-00", "5", "+5", "005"] {
            assert!(Integer::new(input).unwrap().is_non_negative(), "{input}");
        }

        for input in ["-5", "-05", "-10"] {
            assert!(!Integer::new(input).unwrap().is_non_negative(), "{input}");
        }
    }

    #[test]
    fn cmp_01() {
        assert!(Integer::new("123").unwrap() < Integer::new("456").unwrap())
    }

    #[test]
    fn cmp_02() {
        assert!(Integer::new("1230").unwrap() > Integer::new("456").unwrap())
    }

    #[test]
    fn cmp_03() {
        assert!(Integer::new("-1230").unwrap() < Integer::new("456").unwrap())
    }

    #[test]
    fn cmp_04() {
        assert!(Integer::new("-1230").unwrap() < Integer::new("-456").unwrap())
    }

    #[test]
    fn cmp_05() {
        assert!(Integer::new("-123").unwrap() > Integer::new("-456").unwrap())
    }

    #[test]
    fn cmp_06() {
        assert_eq!(Integer::new("+123456").unwrap().cmp(Integer::new("0000123456").unwrap()), Ordering::Equal)
    }
}
