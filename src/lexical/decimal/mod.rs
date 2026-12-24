use crate::macros::str_newtype;
use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
};

/// Numeric sign.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Sign {
    /// The value is strictly less than zero.
    Negative,
    /// The value is zero.
    Zero,
    /// The value is strictly greater than zero.
    Positive,
}

impl Sign {
    /// Checks whether the sign is [`Sign::Positive`].
    pub fn is_positive(&self) -> bool {
        matches!(self, Self::Positive)
    }

    /// Checks whether the sign is [`Sign::Negative`].
    pub fn is_negative(&self) -> bool {
        matches!(self, Self::Negative)
    }

    /// Checks whether the sign is [`Sign::Zero`].
    pub fn is_zero(&self) -> bool {
        matches!(self, Self::Zero)
    }
}

/// Error thrown when a conversion function overflowed.
pub struct Overflow;

mod integer;

pub use integer::*;

str_newtype! {
    /// Decimal number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#decimal>
    pub struct Decimal(str);

    /// Owned decimal number.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#decimal>
    pub struct DecimalBuf(String);

    pub struct InvalidDecimal;

    datatype: "decimal",
    as_ref: as_decimal,
    validate: validate,
}

impl Decimal {
    /// Returns `true` if `self` is positive
    /// and `false` is the number is zero or negative.
    pub fn is_positive(&self) -> bool {
        let mut sign_positive = true;
        for c in self.0.bytes() {
            match c {
                b'+' | b'0' | b'.' => (),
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
            if !matches!(c, b'+' | b'-' | b'0' | b'.') {
                return false;
            }
        }

        true
    }

    /// Returns the sign of this decimal.
    pub fn sign(&self) -> Sign {
        let mut sign_positive = true;
        for c in self.0.bytes() {
            match c {
                b'+' | b'0' | b'.' => (),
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

    #[inline(always)]
    /// Returns the integer part of this decimal, sign included.
    ///
    /// A decimal without integer digits, such as `.5` or `-.5`, has a zero
    /// integer part that keeps the written sign: `0` and `-0` here.
    pub fn integer_part(&self) -> &Integer {
        match self.split_once('.') {
            Some((integer_part, _)) => integer_part_of(integer_part),
            None => unsafe { Integer::new_unchecked(self) },
        }
    }

    #[inline(always)]
    /// Returns the fractional part of this decimal, if it has one.
    pub fn fractional_part(&self) -> Option<&FractionalPart> {
        self.split_once('.')
            .map(|(_, fractional_part)| unsafe { FractionalPart::new_unchecked(fractional_part) })
    }

    #[inline(always)]
    /// Returns the fractional part of this decimal with trailing zeros
    /// removed, if anything remains.
    pub fn trimmed_fractional_part(&self) -> Option<&FractionalPart> {
        self.split_once('.').and_then(|(_, fractional_part)| {
            let f = unsafe { FractionalPart::new_unchecked(fractional_part) }.trimmed();
            if f.is_empty() { None } else { Some(f) }
        })
    }

    #[inline(always)]
    /// Splits this decimal into its integer and fractional parts.
    ///
    /// The integer part is the one [`Self::integer_part`] returns.
    pub fn parts(&self) -> (&Integer, Option<&FractionalPart>) {
        match self.split_once('.') {
            Some((i, f)) => (integer_part_of(i), Some(unsafe { FractionalPart::new_unchecked(f) })),
            None => unsafe { (Integer::new_unchecked(self), None) },
        }
    }

    /// Interprets this lexical form as a [`Decimal`](crate::Decimal) value.
    pub fn value(&self) -> crate::Decimal {
        self.to_owned().into()
    }
}

/// Turns the text before a decimal point into an [`Integer`].
///
/// The decimal lexical space lets that text hold a sign and no digit (`.5`,
/// `-.5`). It is not an integer lexical form then, so it reads as a zero with
/// the same sign.
fn integer_part_of(s: &str) -> &Integer {
    let s = match s {
        "" => "0",
        "+" => "+0",
        "-" => "-0",
        s => s,
    };

    unsafe { Integer::new_unchecked(s) }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        // The integer part does not tell the sign of `-0.5`, as `-0` equals `0`.
        self.sign() == other.sign()
            && self.integer_part() == other.integer_part()
            && self.fractional_part().unwrap_or_else(FractionalPart::empty) == other.fractional_part().unwrap_or_else(FractionalPart::empty)
    }
}

impl Eq for Decimal {}

impl Hash for Decimal {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.sign().hash(h);
        self.integer_part().hash(h);
        self.fractional_part().unwrap_or_else(FractionalPart::empty).hash(h)
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        let sign = self.sign();
        match sign.cmp(&other.sign()) {
            Ordering::Equal => {
                let (integer_part, fractional_part) = self.parts();
                let (other_integer_part, other_fractional_part) = other.parts();
                match integer_part.cmp(other_integer_part) {
                    Ordering::Equal => {
                        let fractional_part = fractional_part.unwrap_or_else(FractionalPart::empty);
                        let other_fractional_part = other_fractional_part.unwrap_or_else(FractionalPart::empty);
                        if sign.is_negative() {
                            fractional_part.cmp(other_fractional_part).reverse()
                        } else {
                            fractional_part.cmp(other_fractional_part)
                        }
                    }
                    // The integer parts hold the sign, unlike the fractional parts.
                    other => other,
                }
            }
            other => other,
        }
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

macro_rules! integer_conversion {
	{ $($ty:ty),* } => {
		$(
			impl From<$ty> for DecimalBuf {
				fn from(i: $ty) -> Self {
					unsafe { DecimalBuf::new_unchecked(i.to_string()) }
				}
			}

			impl<'a> TryFrom<&'a Decimal> for $ty {
				type Error = Overflow;

				fn try_from(i: &'a Decimal) -> Result<Self, Overflow> {
					match i.trimmed_fractional_part() {
						Some(_) => Err(Overflow),
						None => i.integer_part().try_into(),
					}
				}
			}

			impl TryFrom<DecimalBuf> for $ty {
				type Error = Overflow;

				fn try_from(i: DecimalBuf) -> Result<Self, Overflow> {
					i.as_decimal().try_into()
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

const DTOA_CONFIG: pretty_dtoa::FmtFloatConfig = pretty_dtoa::FmtFloatConfig::default().force_no_e_notation();

impl From<f32> for DecimalBuf {
    fn from(i: f32) -> Self {
        unsafe { DecimalBuf::new_unchecked(pretty_dtoa::ftoa(i, DTOA_CONFIG)) }
    }
}

impl<'a> TryFrom<&'a Decimal> for f32 {
    type Error = <f32 as std::str::FromStr>::Err;

    fn try_from(i: &'a Decimal) -> Result<Self, Self::Error> {
        i.as_str().parse()
    }
}

impl TryFrom<DecimalBuf> for f32 {
    type Error = <f32 as std::str::FromStr>::Err;

    fn try_from(i: DecimalBuf) -> Result<Self, Self::Error> {
        i.as_str().parse()
    }
}

impl From<f64> for DecimalBuf {
    fn from(i: f64) -> Self {
        unsafe { DecimalBuf::new_unchecked(pretty_dtoa::dtoa(i, DTOA_CONFIG)) }
    }
}

impl<'a> TryFrom<&'a Decimal> for f64 {
    type Error = <f64 as std::str::FromStr>::Err;

    fn try_from(i: &'a Decimal) -> Result<Self, Self::Error> {
        i.as_str().parse()
    }
}

impl TryFrom<DecimalBuf> for f64 {
    type Error = <f64 as std::str::FromStr>::Err;

    fn try_from(i: DecimalBuf) -> Result<Self, Self::Error> {
        i.as_str().parse()
    }
}

/// Fractional part of a decimal lexical representation: the digits
/// following the decimal point.
pub struct FractionalPart([u8]);

impl FractionalPart {
    /// Creates a new fractional part from a byte slice.
    ///
    /// # Safety
    ///
    /// The input byte slice must be a valid fractional part lexical
    /// representation.
    #[inline(always)]
    pub unsafe fn new_unchecked<S: ?Sized + AsRef<[u8]>>(s: &S) -> &Self {
        unsafe { std::mem::transmute(s.as_ref()) }
    }

    #[inline(always)]
    /// Returns the empty fractional part.
    pub fn empty<'a>() -> &'a Self {
        unsafe { Self::new_unchecked(b"") }
    }

    #[inline(always)]
    /// Returns this fractional part as a string slice.
    pub fn as_str(&self) -> &str {
        unsafe { core::str::from_utf8_unchecked(&self.0) }
    }

    #[inline(always)]
    /// Returns this fractional part as a byte slice.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    #[inline(always)]
    /// Checks whether this fractional part has no digits.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns the fractional part without the trailing zeros.
    ///
    /// The returned fractional part may be empty.
    pub fn trimmed(&self) -> &FractionalPart {
        let mut end = 0;
        for (i, &c) in self.0.iter().enumerate() {
            if c != b'0' {
                end = i + 1
            }
        }

        unsafe { Self::new_unchecked(&self.0[0..end]) }
    }
}

impl PartialEq for FractionalPart {
    fn eq(&self, other: &Self) -> bool {
        self.trimmed().0 == other.trimmed().0
    }
}

impl Eq for FractionalPart {}

impl Hash for FractionalPart {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.trimmed().0.hash(h)
    }
}

impl Ord for FractionalPart {
    fn cmp(&self, other: &Self) -> Ordering {
        self.trimmed().0.cmp(&other.trimmed().0)
    }
}

impl PartialOrd for FractionalPart {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl AsRef<[u8]> for FractionalPart {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl AsRef<str> for FractionalPart {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

fn validate(s: &str) -> bool {
    check(s.bytes())
}

fn check<C: Iterator<Item = u8>>(mut chars: C) -> bool {
    enum State {
        Initial,
        NonEmptyInteger,
        Integer,
        NonEmptyDecimal,
        Decimal,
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
                Some(_) => break false,
                None => break true,
            },
            State::NonEmptyDecimal => match chars.next() {
                Some(b'0'..=b'9') => State::Decimal,
                _ => break false,
            },
            State::Decimal => match chars.next() {
                Some(b'0'..=b'9') => State::Decimal,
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
    fn equality_across_types() {
        let inputs = [
            "-10", "-05", "-5", "-5.0", "-0.5", "-0", "0", "+0", "0.0", "0.5", "5", "+5", "005", "5.", "5.0", "10",
        ];

        // Checks each type against those it restricts, on every pair of
        // inputs that are lexical forms of the two.
        macro_rules! check {
            ($($ty:ident: $($parent:ident),*;)*) => {
                $($(
                    let mut equal = 0;
                    for a in inputs.iter().filter_map(|s| $ty::new(*s).ok()) {
                        for b in inputs.iter().filter_map(|s| $parent::new(*s).ok()) {
                            let expected = Decimal::new(a.as_str()).unwrap().value() == Decimal::new(b.as_str()).unwrap().value();
                            assert_eq!(*a == *b, expected, "{} {a} == {} {b}", stringify!($ty), stringify!($parent));
                            equal += u32::from(expected);
                        }
                    }
                    assert!(equal > 0);
                )*)*
            };
        }

        check! {
            Integer: Decimal;
            NonNegativeInteger: Integer, Decimal;
            PositiveInteger: NonNegativeInteger, Integer, Decimal;
            NonPositiveInteger: Integer, Decimal;
            NegativeInteger: NonPositiveInteger, Integer, Decimal;
        }
    }

    #[test]
    fn to_integer() {
        for (input, expected) in [
            ("5", 5),
            ("5.", 5),
            ("5.0", 5),
            ("+005.00", 5),
            ("-5.0", -5),
            ("0", 0),
            (".0", 0),
            ("-0", 0),
            ("-.0", 0),
            ("127.0", 127),
            ("-128.0", -128),
        ] {
            let decimal = Decimal::new(input).unwrap();
            assert_eq!(i8::try_from(decimal).ok(), Some(expected), "{input}");
            assert_eq!(i8::try_from(decimal.to_owned()).ok(), Some(expected), "{input}");
            assert_eq!(u64::try_from(decimal).ok(), u64::try_from(expected).ok(), "{input}");
        }

        for input in ["5.5", "-0.5", ".5", "128.0", "-129", "0.00000000000000000001"] {
            assert!(i8::try_from(Decimal::new(input).unwrap()).is_err(), "{input}");
        }
    }

    #[test]
    fn sign_predicates() {
        for (sign, inputs) in [
            (Sign::Negative, ["-5", "-05", "-.5", "-5."]),
            (Sign::Zero, ["0", "+0", "-0", "-.0"]),
            (Sign::Positive, ["5", "+5", ".5", "5.0"]),
        ] {
            for input in inputs {
                let n = Decimal::new(input).unwrap();
                assert_eq!(n.sign(), sign, "{input}");
                assert_eq!(n.is_negative(), sign.is_negative(), "{input}");
                assert_eq!(n.is_zero(), sign.is_zero(), "{input}");
                assert_eq!(n.is_positive(), sign.is_positive(), "{input}");
            }
        }
    }

    #[test]
    fn equality_agrees_with_order() {
        let hash = |n: &Decimal| {
            let mut hasher = std::hash::DefaultHasher::new();
            n.hash(&mut hasher);
            hasher.finish()
        };

        let inputs = [
            "-5.5", "-005.50", "-5", "-5.", "-5.0", "-0.5", "-.5", "-.50", "-0", "-.0", "0", "+0.0", "0.", ".5", "0.5", "+0.50", "5", "5.", "5.0", "+05.00",
            "5.5",
        ];
        for a in inputs.map(|s| Decimal::new(s).unwrap()) {
            for b in inputs.map(|s| Decimal::new(s).unwrap()) {
                assert_eq!(a == b, a.cmp(b) == Ordering::Equal, "{a} == {b}");
                assert_eq!(a == b, a.value() == b.value(), "{a} == {b}");
                assert!(a != b || hash(a) == hash(b), "{a} and {b} are equal, their hashes are not");
            }
        }
    }

    #[test]
    fn order() {
        let ascending = [
            "-100", "-10.5", "-10", "-9.75", "-9.5", "-9", "-1.5", "-1", "-0.5", "-.25", "0", ".25", "0.5", "1", "1.5", "9", "9.5", "9.75", "10", "10.5", "100",
        ]
        .map(|s| Decimal::new(s).unwrap());
        for (i, a) in ascending.iter().enumerate() {
            for (j, b) in ascending.iter().enumerate() {
                assert_eq!(a.cmp(b), i.cmp(&j), "{a} <=> {b}");
            }
        }

        for (a, b) in [("-0", "0"), ("-010", "-10.0"), ("+1.50", "1.5"), ("-.5", "-0.50")] {
            assert_eq!(Decimal::new(a).unwrap().cmp(Decimal::new(b).unwrap()), Ordering::Equal, "{a} <=> {b}");
        }
    }

    #[test]
    fn parse_01() {
        Decimal::new("0").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_02() {
        Decimal::new("+").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_03() {
        Decimal::new("-").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_04() {
        Decimal::new("012+").unwrap();
    }

    #[test]
    fn parse_05() {
        Decimal::new("+42").unwrap();
    }

    #[test]
    fn parse_06() {
        Decimal::new("-42").unwrap();
    }

    #[test]
    #[should_panic]
    fn parse_07() {
        Decimal::new(".").unwrap();
    }

    #[test]
    fn parse_08() {
        Decimal::new(".0").unwrap();
    }

    #[test]
    fn parse_09() {
        Decimal::new("0.").unwrap();
    }

    #[test]
    fn parse_10() {
        Decimal::new("42.0").unwrap();
    }

    #[test]
    fn parse_11() {
        for s in ["+.", "-.", "+..5", "-.."] {
            assert!(Decimal::new(s).is_err(), "{s}")
        }
    }

    #[test]
    fn format_01() {
        assert_eq!(DecimalBuf::from(1.0e10f32).to_string(), "10000000000.0")
    }

    #[test]
    fn cmp_01() {
        assert!(Decimal::new("0.123").unwrap() < Decimal::new("1.123").unwrap())
    }

    #[test]
    fn cmp_02() {
        assert!(Decimal::new("0.123").unwrap() < Decimal::new("0.1234").unwrap())
    }

    #[test]
    fn cmp_03() {
        assert!(Decimal::new("0.123").unwrap() > Decimal::new("-0.123").unwrap())
    }

    #[test]
    fn cmp_04() {
        assert!(Decimal::new("-0.123").unwrap() > Decimal::new("-0.1234").unwrap())
    }

    #[test]
    fn cmp_05() {
        assert_eq!(Decimal::new("-.5").unwrap().cmp(Decimal::new("-0.5").unwrap()), Ordering::Equal)
    }

    #[test]
    fn eq_01() {
        assert_eq!(Decimal::new(".5").unwrap(), Decimal::new("0.5").unwrap())
    }

    #[test]
    fn eq_02() {
        assert_eq!(Decimal::new("-.5").unwrap(), Decimal::new("-0.5").unwrap())
    }

    #[test]
    fn integer_part_01() {
        assert_eq!(Decimal::new(".5").unwrap().integer_part().as_str(), "0")
    }

    #[test]
    fn integer_part_02() {
        assert_eq!(Decimal::new("-.5").unwrap().integer_part().as_str(), "-0")
    }

    #[test]
    fn integer_part_03() {
        assert_eq!(Decimal::new("+.0").unwrap().parts().0.as_str(), "+0")
    }

    /// Checks that `s` converts to the value `numer / denom`, and that the
    /// value displays as `s` was written, as it does for any other input.
    fn check_value(s: &str, numer: i64, denom: i64) {
        let value = Decimal::new(s).unwrap().value();
        assert_eq!(*value.as_big_rational(), num_rational::BigRational::new(numer.into(), denom.into()));
        assert_eq!(value.to_string(), s);
    }

    #[test]
    fn value_01() {
        check_value(".5", 1, 2)
    }

    #[test]
    fn value_02() {
        check_value("1.", 1, 1)
    }

    #[test]
    fn value_03() {
        check_value("-.5", -1, 2)
    }

    #[test]
    fn value_04() {
        check_value("+.0", 0, 1)
    }

    #[test]
    fn value_05() {
        check_value("-0.", 0, 1)
    }

    #[test]
    fn value_06() {
        check_value("0.", 0, 1)
    }

    #[test]
    fn value_07() {
        check_value("-1.5", -3, 2)
    }

    #[test]
    fn value_08() {
        check_value("-0.5", -1, 2)
    }

    #[test]
    fn value_09() {
        check_value("001.20", 6, 5)
    }

    #[test]
    fn value_10() {
        check_value("+3.0", 3, 1)
    }
}
