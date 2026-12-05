//! Lexical space of the `xsd:double` datatype.

use super::{Decimal, Float, FloatBuf, Integer, Overflow};
use crate::macros::str_newtype;
use std::hash::Hash;

str_newtype! {
    /// Double number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#double>
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Double(str);

    /// Owned double number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#double>
    pub struct DoubleBuf(String);

    pub struct InvalidDouble;

    datatype: "double",
    as_ref: as_double,
    validate: validate,
}

/// The `NaN` lexical form.
pub const NAN: &Double = unsafe { Double::new_unchecked("NaN") };
/// The `INF` lexical form.
pub const POSITIVE_INFINITY: &Double = unsafe { Double::new_unchecked("INF") };
/// The `-INF` lexical form.
pub const NEGATIVE_INFINITY: &Double = unsafe { Double::new_unchecked("-INF") };

impl Double {
    /// Checks whether this lexical form denotes an infinity.
    ///
    /// Only `INF`, `+INF` and `-INF` count. A number too large for the type,
    /// such as `1E309` for a double, also maps to an infinity, but it is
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

    /// Interprets this lexical form as a [`Double`](crate::Double) value.
    pub fn value(&self) -> crate::Double {
        self.into()
    }
}

macro_rules! integer_conversion {
	{ $($ty:ty),* } => {
		$(
			impl From<$ty> for DoubleBuf {
				fn from(i: $ty) -> Self {
					unsafe { DoubleBuf::new_unchecked(i.to_string()) }
				}
			}

			impl<'a> TryFrom<&'a Double> for $ty {
				type Error = Overflow;

				fn try_from(i: &'a Double) -> Result<Self, Overflow> {
					i.as_str().parse().map_err(|_| Overflow)
				}
			}

			impl TryFrom<DoubleBuf> for $ty {
				type Error = Overflow;

				fn try_from(i: DoubleBuf) -> Result<Self, Overflow> {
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

impl From<f32> for DoubleBuf {
    fn from(i: f32) -> Self {
        if i.is_finite() {
            unsafe { DoubleBuf::new_unchecked(pretty_dtoa::ftoa(i, DTOA_CONFIG)) }
        } else if i.is_nan() {
            DoubleBuf::nan()
        } else if i.is_sign_positive() {
            DoubleBuf::positive_infinity()
        } else {
            DoubleBuf::negative_infinity()
        }
    }
}

impl<'a> From<&'a Double> for f64 {
    fn from(i: &'a Double) -> Self {
        to_f64(i.as_str())
    }
}

impl From<DoubleBuf> for f64 {
    fn from(i: DoubleBuf) -> Self {
        to_f64(i.as_str())
    }
}

impl<'a> From<&'a Float> for f64 {
    fn from(i: &'a Float) -> Self {
        to_f64(i.as_str())
    }
}

impl From<FloatBuf> for f64 {
    fn from(i: FloatBuf) -> Self {
        to_f64(i.as_str())
    }
}

impl From<f64> for DoubleBuf {
    fn from(i: f64) -> Self {
        if i.is_finite() {
            unsafe { DoubleBuf::new_unchecked(pretty_dtoa::dtoa(i, DTOA_CONFIG)) }
        } else if i.is_nan() {
            DoubleBuf::nan()
        } else if i.is_sign_positive() {
            DoubleBuf::positive_infinity()
        } else {
            DoubleBuf::negative_infinity()
        }
    }
}

impl<'a> From<&'a Decimal> for &'a Double {
    #[inline(always)]
    fn from(d: &'a Decimal) -> Self {
        unsafe { Double::new_unchecked(d) }
    }
}

impl DoubleBuf {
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

/// Reads a lexical form as an [`f64`].
///
/// Rust's float parser accepts every `xsd:float` and `xsd:double` lexical
/// form: `+INF`, `1.`, `.5`, `1.e5`, an `E` in either case, and an exponent
/// of any length. It rounds to the nearest value, ties to even, and reads a
/// number too large for the type as an infinity and one too small as a zero
/// of the same sign, as the XSD 1.1 lexical mappings do.
fn to_f64(s: &str) -> f64 {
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
        Double::new("0").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_02() {
        Double::new("+").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_03() {
        Double::new("-").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_04() {
        Double::new("012+").unwrap();
    }

    #[test]
    fn parse_05() {
        Double::new("+42").unwrap();
    }

    #[test]
    fn parse_06() {
        Double::new("-42").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_07() {
        Double::new(".").unwrap();
    }

    #[test]
    fn parse_08() {
        Double::new(".0").unwrap();
    }

    #[test]
    fn parse_09() {
        Double::new("0.").unwrap();
    }

    #[test]
    fn parse_10() {
        Double::new("42.0").unwrap();
    }

    #[test]
    fn parse_11() {
        Double::new("INF").unwrap();
    }

    #[test]
    fn parse_12() {
        Double::new("-INF").unwrap();
    }

    #[test]
    fn parse_13() {
        Double::new("NaN").unwrap();
    }

    #[test]
    fn parse_14() {
        Double::new(".0e1").unwrap();
    }

    #[test]
    fn parse_15() {
        Double::new("0.e1").unwrap();
    }

    #[test]
    fn parse_16() {
        Double::new("42E10").unwrap();
    }

    #[test]
    fn parse_17() {
        Double::new("-42E+10").unwrap();
    }

    #[test]
    fn parse_18() {
        Double::new("-42E-10").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_19() {
        Double::new("+42E-10e").unwrap();
    }

    #[test]
    fn parse_20() {
        Double::new("+42E-10").unwrap();
    }

    #[test]
    fn parse_21() {
        let d = Double::new("+01234E-56789").unwrap();
        assert_eq!(d.mantissa(), Some(Decimal::new("+01234").unwrap()));
        assert_eq!(d.exponent(), Some(Integer::new("-56789").unwrap()));
    }

    #[test]
    fn parse_22() {
        let a = DoubleBuf::new("+01234E-56789".to_string()).unwrap();
        let b = Double::new("+01234E-56789").unwrap();
        assert_eq!(a, b)
    }

    #[test]
    fn parse_23() {
        for s in ["+.", "-.", "-.E6", "+.e1", "+INF ", "inf", "+NaN", "-NaN"] {
            assert!(Double::new(s).is_err(), "{s}")
        }
    }

    #[test]
    fn infinity_01() {
        let f = Double::new("+INF").unwrap();
        assert!(f.is_infinite() && !f.is_finite() && !f.is_nan());
        assert_eq!(f.mantissa(), None);
        assert_eq!(f.exponent(), None);
        assert_eq!(f64::from(f), f64::INFINITY);
    }

    #[test]
    fn infinity_02() {
        assert_eq!(Double::new("INF").unwrap().value().to_string(), "INF");
        assert_eq!(Double::new("+INF").unwrap().value().to_string(), "INF");
        assert_eq!(Double::new("-INF").unwrap().value().to_string(), "-INF");
    }

    #[test]
    fn infinity_03() {
        let f = Double::new("-1E309").unwrap();
        assert!(f.is_finite());
        assert_eq!(f64::from(f), f64::NEG_INFINITY);
        assert_eq!(f.value().to_string(), "-INF");
    }

    #[test]
    fn format_01() {
        assert_eq!(DoubleBuf::from(1.0e10f64).to_string(), "1.0e10")
    }
}
