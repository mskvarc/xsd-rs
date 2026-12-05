//! Lexical space of the `xsd:float` datatype.

use super::{Decimal, Integer, NonNegativeInteger, NonPositiveInteger, Overflow};
use crate::macros::str_newtype;
use std::hash::Hash;

str_newtype! {
    /// Float number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#float>
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Float(str);

    /// Owned float number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#float>
    pub struct FloatBuf(String);

    pub struct InvalidFloat;

    datatype: "float",
    as_ref: as_float,
    validate: validate,
}

/// The `NaN` lexical form.
pub const NAN: &Float = unsafe { Float::new_unchecked("NaN") };
/// The `INF` lexical form.
pub const POSITIVE_INFINITY: &Float = unsafe { Float::new_unchecked("INF") };
/// The `-INF` lexical form.
pub const NEGATIVE_INFINITY: &Float = unsafe { Float::new_unchecked("-INF") };

impl Float {
    /// Checks whether this lexical form denotes an infinity.
    ///
    /// Only `INF`, `+INF` and `-INF` count. A number too large for the type,
    /// such as `1E39` for a float, also maps to an infinity, but it is
    /// written as a number, and has a mantissa and an exponent.
    pub fn is_infinite(&self) -> bool {
        matches!(&self.0, "INF" | "+INF" | "-INF")
    }

    /// Checks whether this lexical form denotes a finite number.
    ///
    /// That is, whether it is written as a number rather than as `INF`,
    /// `+INF`, `-INF` or `NaN`.
    pub fn is_finite(&self) -> bool {
        !matches!(&self.0, "INF" | "+INF" | "-INF" | "NaN")
    }

    /// Checks whether this lexical form denotes `NaN`.
    pub fn is_nan(&self) -> bool {
        &self.0 == "NaN"
    }

    fn exponent_separator_index(&self) -> Option<usize> {
        for (i, c) in self.0.bytes().enumerate() {
            if matches!(c, b'e' | b'E') {
                return Some(i);
            }
        }

        None
    }

    /// Returns the mantissa of this lexical form, or `None` for `NaN` and
    /// the infinities.
    pub fn mantissa(&self) -> Option<&Decimal> {
        if self.is_finite() {
            Some(match self.exponent_separator_index() {
                Some(e) => unsafe { Decimal::new_unchecked(&self[..e]) },
                None => unsafe { Decimal::new_unchecked(self) },
            })
        } else {
            None
        }
    }

    /// Returns the exponent of this lexical form, if it has one.
    pub fn exponent(&self) -> Option<&Integer> {
        if self.is_finite() {
            self.exponent_separator_index().map(|e| unsafe { Integer::new_unchecked(&self[(e + 1)..]) })
        } else {
            None
        }
    }

    /// Interprets this lexical form as a [`Float`](crate::Float) value.
    pub fn value(&self) -> crate::Float {
        self.into()
    }
}

macro_rules! integer_conversion {
	{ $($ty:ty),* } => {
		$(
			impl From<$ty> for FloatBuf {
				fn from(i: $ty) -> Self {
					unsafe { FloatBuf::new_unchecked(i.to_string()) }
				}
			}

			impl<'a> TryFrom<&'a Float> for $ty {
				type Error = Overflow;

				fn try_from(i: &'a Float) -> Result<Self, Overflow> {
					i.as_str().parse().map_err(|_| Overflow)
				}
			}

			impl TryFrom<FloatBuf> for $ty {
				type Error = Overflow;

				fn try_from(i: FloatBuf) -> Result<Self, Overflow> {
					i.as_str().parse().map_err(|_| Overflow)
				}
			}
		)*
	};
}

integer_conversion! {
    u8,
    i8,
    u16,
    i16,
    u32,
    i32,
    u64,
    i64,
    usize,
    isize
}

const DTOA_CONFIG: pretty_dtoa::FmtFloatConfig = pretty_dtoa::FmtFloatConfig::default();

impl From<f32> for FloatBuf {
    fn from(i: f32) -> Self {
        if i.is_finite() {
            unsafe { FloatBuf::new_unchecked(pretty_dtoa::ftoa(i, DTOA_CONFIG)) }
        } else if i.is_nan() {
            FloatBuf::nan()
        } else if i.is_sign_positive() {
            FloatBuf::positive_infinity()
        } else {
            FloatBuf::negative_infinity()
        }
    }
}

impl<'a> From<&'a Float> for f32 {
    fn from(i: &'a Float) -> Self {
        to_f32(i.as_str())
    }
}

impl From<FloatBuf> for f32 {
    fn from(i: FloatBuf) -> Self {
        to_f32(i.as_str())
    }
}

impl From<f64> for FloatBuf {
    fn from(i: f64) -> Self {
        if i.is_finite() {
            unsafe { FloatBuf::new_unchecked(pretty_dtoa::dtoa(i, DTOA_CONFIG)) }
        } else if i.is_nan() {
            FloatBuf::nan()
        } else if i.is_sign_positive() {
            FloatBuf::positive_infinity()
        } else {
            FloatBuf::negative_infinity()
        }
    }
}

impl<'a> From<&'a Integer> for &'a Float {
    #[inline(always)]
    fn from(d: &'a Integer) -> Self {
        unsafe { Float::new_unchecked(d) }
    }
}

impl<'a> From<&'a NonNegativeInteger> for &'a Float {
    #[inline(always)]
    fn from(d: &'a NonNegativeInteger) -> Self {
        unsafe { Float::new_unchecked(d) }
    }
}

impl<'a> From<&'a NonPositiveInteger> for &'a Float {
    #[inline(always)]
    fn from(d: &'a NonPositiveInteger) -> Self {
        unsafe { Float::new_unchecked(d) }
    }
}

impl FloatBuf {
    #[inline(always)]
    /// Returns the owned `NaN` lexical form.
    pub fn nan() -> Self {
        NAN.to_owned()
    }

    #[inline(always)]
    /// Returns the owned `INF` lexical form.
    pub fn positive_infinity() -> Self {
        POSITIVE_INFINITY.to_owned()
    }

    #[inline(always)]
    /// Returns the owned `-INF` lexical form.
    pub fn negative_infinity() -> Self {
        NEGATIVE_INFINITY.to_owned()
    }
}

/// Reads a lexical form as an [`f32`].
///
/// Rust's float parser accepts every `xsd:float` and `xsd:double` lexical
/// form: `+INF`, `1.`, `.5`, `1.e5`, an `E` in either case, and an exponent
/// of any length. It rounds to the nearest value, ties to even, and reads a
/// number too large for the type as an infinity and one too small as a zero
/// of the same sign, as the XSD 1.1 lexical mappings do.
fn to_f32(s: &str) -> f32 {
    s.parse().expect("every xsd:float and xsd:double lexical form is a Rust float literal")
}

fn validate(s: &str) -> bool {
    matches!(s, "INF" | "+INF" | "-INF" | "NaN") || check_normal(s.bytes())
}

fn check_normal<C: Iterator<Item = u8>>(mut chars: C) -> bool {
    enum State {
        Initial,
        NonEmptyInteger,
        Integer,
        NonEmptyDecimal,
        Decimal,
        ExponentSign,
        NonEmptyExponent,
        Exponent,
    }

    let mut state = State::Initial;

    loop {
        state = match state {
            State::Initial => match chars.next() {
                Some(b'+') => State::NonEmptyInteger,
                Some(b'-') => State::NonEmptyInteger,
                Some(b'.') => State::NonEmptyDecimal,
                Some(b'0'..=b'9') => State::Integer,
                _ => break false,
            },
            State::NonEmptyInteger => match chars.next() {
                Some(b'0'..=b'9') => State::Integer,
                Some(b'.') => State::NonEmptyDecimal,
                _ => break false,
            },
            State::Integer => match chars.next() {
                Some(b'0'..=b'9') => State::Integer,
                Some(b'.') => State::Decimal,
                Some(b'e' | b'E') => State::ExponentSign,
                Some(_) => break false,
                None => break true,
            },
            State::NonEmptyDecimal => match chars.next() {
                Some(b'0'..=b'9') => State::Decimal,
                _ => break false,
            },
            State::Decimal => match chars.next() {
                Some(b'0'..=b'9') => State::Decimal,
                Some(b'e' | b'E') => State::ExponentSign,
                Some(_) => break false,
                None => break true,
            },
            State::ExponentSign => match chars.next() {
                Some(b'+' | b'-') => State::NonEmptyExponent,
                Some(b'0'..=b'9') => State::Exponent,
                _ => break false,
            },
            State::NonEmptyExponent => match chars.next() {
                Some(b'0'..=b'9') => State::Exponent,
                _ => break false,
            },
            State::Exponent => match chars.next() {
                Some(b'0'..=b'9') => State::Exponent,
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
        Float::new("0").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_02() {
        Float::new("+").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_03() {
        Float::new("-").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_04() {
        Float::new("012+").unwrap();
    }

    #[test]
    fn parse_05() {
        Float::new("+42").unwrap();
    }

    #[test]
    fn parse_06() {
        Float::new("-42").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_07() {
        Float::new(".").unwrap();
    }

    #[test]
    fn parse_08() {
        Float::new(".0").unwrap();
    }

    #[test]
    fn parse_09() {
        Float::new("0.").unwrap();
    }

    #[test]
    fn parse_10() {
        Float::new("42.0").unwrap();
    }

    #[test]
    fn parse_11() {
        Float::new("INF").unwrap();
    }

    #[test]
    fn parse_12() {
        Float::new("-INF").unwrap();
    }

    #[test]
    fn parse_13() {
        Float::new("NaN").unwrap();
    }

    #[test]
    fn parse_14() {
        Float::new(".0e1").unwrap();
    }

    #[test]
    fn parse_15() {
        Float::new("0.e1").unwrap();
    }

    #[test]
    fn parse_16() {
        Float::new("42E10").unwrap();
    }

    #[test]
    fn parse_17() {
        Float::new("-42E+10").unwrap();
    }

    #[test]
    fn parse_18() {
        Float::new("-42E-10").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_19() {
        Float::new("+42E-10e").unwrap();
    }

    #[test]
    fn parse_20() {
        Float::new("+42E-10").unwrap();
    }

    #[test]
    fn parse_21() {
        let d = Float::new("+01234E-56789").unwrap();
        assert_eq!(d.mantissa(), Some(Decimal::new("+01234").unwrap()));
        assert_eq!(d.exponent(), Some(Integer::new("-56789").unwrap()));
    }

    #[test]
    fn parse_22() {
        let a = FloatBuf::new("+01234E-56789".to_string()).unwrap();
        let b = Float::new("+01234E-56789").unwrap();
        assert_eq!(a, b)
    }

    #[test]
    fn parse_23() {
        for s in ["+.", "-.", "-.E6", "+.e1", "+INF ", "inf", "+NaN", "-NaN"] {
            assert!(Float::new(s).is_err(), "{s}")
        }
    }

    #[test]
    fn infinity_01() {
        let f = Float::new("+INF").unwrap();
        assert!(f.is_infinite() && !f.is_finite() && !f.is_nan());
        assert_eq!(f.mantissa(), None);
        assert_eq!(f.exponent(), None);
        assert_eq!(f32::from(f), f32::INFINITY);
    }

    #[test]
    fn infinity_02() {
        assert_eq!(Float::new("INF").unwrap().value().to_string(), "INF");
        assert_eq!(Float::new("+INF").unwrap().value().to_string(), "INF");
        assert_eq!(Float::new("-INF").unwrap().value().to_string(), "-INF");
    }

    #[test]
    fn infinity_03() {
        let f = Float::new("-1E39").unwrap();
        assert!(f.is_finite());
        assert_eq!(f32::from(f), f32::NEG_INFINITY);
        assert_eq!(f.value().to_string(), "-INF");
    }

    #[test]
    fn format_01() {
        assert_eq!(FloatBuf::from(1.0e10f32).to_string(), "1.0e10")
    }
}
