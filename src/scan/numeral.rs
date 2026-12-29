//! The numerals of XSD 1.1 Part 2 section D.1.1, which the decimals, the integers and the floating-point numbers share.

use crate::{
    kernel::number::whole,
    scan::{
        Scanner,
        fault::{Expected, Fault},
        find,
    },
};
use core::{cmp::Ordering, hint::cold_path};

/// The number of digits that any `u64` can hold.
pub(crate) const U64_DIGITS: usize = 19;

/// The sign of a numeral.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sign {
    /// A `+`, or no sign.
    Plus,
    /// A `-`, which zero may have too.
    Minus,
}

/// A numeral without a point, `noDecimalPtNumeral` (production 47).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct IntegerNumeral<'a> {
    /// The sign as written.
    pub(crate) sign: Sign,
    /// The digits as written, at least one.
    pub(crate) digits: &'a [u8],
}

impl IntegerNumeral<'_> {
    /// The number without its sign, whatever zeros it is written with. `None` when it does not fit.
    pub(crate) fn magnitude(&self) -> Option<u64> {
        let digits = without_leading_zeros(self.digits);
        match digits.split_last() {
            None => Some(0),
            // The largest number of 64 bits has one digit more than those of which every one fits.
            Some((last, others)) if others.len() == U64_DIGITS => whole::integer(others)?.digits.checked_mul(10)?.checked_add(u64::from(last - b'0')),
            Some(_) => Some(whole::integer(digits)?.digits),
        }
    }

    /// Whether the integer compares with zero in a way that `is_allowed` allows, whatever its size.
    #[inline]
    pub(crate) fn has_side(&self, is_allowed: impl Fn(Ordering) -> bool) -> bool {
        let is_side_allowed = is_allowed(match self.sign {
            Sign::Plus => Ordering::Greater,
            Sign::Minus => Ordering::Less,
        });
        // The digits matter only where zero is another case than the numbers with this sign.
        if is_side_allowed == is_allowed(Ordering::Equal) {
            is_side_allowed
        } else {
            is_side_allowed != self.digits.iter().all(|digit| *digit == b'0')
        }
    }
}

/// A numeral with or without a point, `noDecimalPtNumeral` or `decimalPtNumeral` (productions 47 and 51).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DecimalNumeral<'a> {
    /// The sign as written.
    pub(crate) sign: Sign,
    /// The digits before the point as written.
    pub(crate) integer: &'a [u8],
    /// The digits after the point as written. There is at least one digit on one of the two sides.
    pub(crate) fraction: &'a [u8],
}

/// A literal of `xs:float` and of `xs:double` (productions 47, 51, 53 and 55).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FloatNumeral<'a> {
    /// The name of a value that is not a number.
    Special(SpecialValue),
    /// A numeral with an optional exponent, `scientificNotationNumeral` (production 53).
    Number {
        /// The numeral before the `E`.
        mantissa: DecimalNumeral<'a>,
        /// The numeral after the `E`. `None` without one.
        exponent: Option<IntegerNumeral<'a>>,
    },
}

/// A value of `xs:float` and of `xs:double` that is not a number, `numericalSpecialRep` (production 55).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpecialValue {
    /// `INF`, with a sign or without one.
    Infinity(Sign),
    /// `NaN`.
    NotANumber,
}

/// Reads a whole literal as an integer.
#[inline]
pub(crate) fn integer(literal: &str) -> Result<IntegerNumeral<'_>, Fault> {
    let mut scanner = Scanner::new(literal);
    let sign = scanner.sign();
    let digits = scanner.digit_run();
    let numeral = scanner.integer(sign, digits)?;
    scanner.end(Expected::Integer)?;
    Ok(numeral)
}

/// Reads a whole literal as a decimal number.
#[inline(always)]
pub(crate) fn decimal(literal: &str) -> Result<DecimalNumeral<'_>, Fault> {
    let mut scanner = Scanner::new(literal);
    let sign = scanner.sign();
    let numeral = scanner.decimal(sign, Expected::Digit)?;
    scanner.end(Expected::Decimal)?;
    Ok(numeral)
}

/// Reads a whole literal as a floating-point number.
#[inline(always)]
pub(crate) fn float(literal: &str) -> Result<FloatNumeral<'_>, Fault> {
    let mut scanner = Scanner::new(literal);
    let sign = scanner.sign();
    let mantissa = match scanner.decimal(sign, Expected::Float) {
        Ok(mantissa) => mantissa,
        Err(fault) => return special_value(literal, || fault).map(FloatNumeral::Special),
    };
    let exponent = if scanner.eat(b'E') || scanner.eat(b'e') {
        let sign = scanner.sign();
        let digits = scanner.digit_run();
        Some(scanner.integer(sign, digits)?)
    } else {
        None
    };
    scanner.end(Expected::Float)?;
    Ok(FloatNumeral::Number { mantissa, exponent })
}

/// The fault of a literal whose first character starts no number. `None` says nothing about another one.
///
/// The common way asks for it when it does not know a literal, because this fault is known without a scan. `reason` is what the
/// grammar has at the start.
#[inline]
pub(crate) fn fault_at_start(literal: &str, reason: Expected) -> Option<Fault> {
    let first = *literal.as_bytes().first()?;
    match first {
        // The letters start the names of the special values of a floating-point number.
        b'0'..=b'9' | b'+' | b'-' | b'.' | b'I' | b'N' | ..=b' ' => None,
        _ => Some(Fault { position: 0, reason }),
    }
}

/// The value that is not a number of which a literal is the name. `None` for a literal of another kind.
#[inline]
pub(crate) fn special(literal: &str) -> Option<SpecialValue> {
    /// Reads a literal that ends as a name does.
    #[inline(never)]
    fn named(literal: &str) -> Option<SpecialValue> {
        special_value(literal, || Scanner::new(literal).fault(Expected::Float)).ok()
    }
    if matches!(literal.as_bytes().last(), Some(b'F' | b'N')) {
        named(literal)
    } else {
        None
    }
}

/// Writes the function that finds the fault of a literal with a reader of this file, and `None` for a literal without one.
///
/// A fault is less than half as large as an error, which the caller writes from it where it belongs. A short literal is read without
/// the search in blocks, so that its function needs no stack frame.
macro_rules! fault_of {
    ($($name:ident, $long:ident, $read:ident;)*) => {
        $(
            #[doc = concat!("The fault of a literal that [`", stringify!($read), "`] refuses.")]
            #[inline(never)]
            pub(crate) fn $name(literal: &str) -> Option<Fault> {
                if literal.len() > Scanner::FEW_DIGITS { $long(literal) } else { $read(literal).err() }
            }

            #[doc = concat!("The same as [`", stringify!($name), "`] for a long literal.")]
            #[inline(never)]
            fn $long(literal: &str) -> Option<Fault> {
                $read(literal).err()
            }
        )*
    };
}

fault_of! {
    fault_of_integer, fault_of_long_integer, integer;
    fault_of_decimal, fault_of_long_decimal, decimal;
    fault_of_float, fault_of_long_float, float;
}

/// Reads a whole literal as one of the special values. `fault` is that of a literal which starts like none of them.
///
/// It is rare and still no function of its own, because a call costs every other literal a stack frame.
#[inline]
fn special_value(literal: &str, fault: impl FnOnce() -> Fault) -> Result<SpecialValue, Fault> {
    cold_path();
    let mut scanner = Scanner::new(literal);
    if scanner.eat(b'N') {
        scanner.last_letters(b"aN")?;
        return Ok(SpecialValue::NotANumber);
    }
    let sign = scanner.sign();
    if scanner.eat(b'I') {
        scanner.last_letters(b"NF")?;
        return Ok(SpecialValue::Infinity(sign));
    }
    Err(fault())
}

impl<'a> Scanner<'a> {
    /// Moves over an optional sign. The common path is that of a numeral without one.
    #[inline]
    fn sign(&mut self) -> Sign {
        // Both signs come before the digits in ASCII, so one comparison passes over them.
        if self.peek().is_none_or(|byte| byte >= b'0') {
            return Sign::Plus;
        }
        cold_path();
        if self.eat(b'-') {
            return Sign::Minus;
        }
        self.eat(b'+');
        Sign::Plus
    }

    /// The integer that ends at this place, with the digits that were next behind its sign.
    #[inline]
    fn integer(self, sign: Sign, digits: Option<&'a [u8]>) -> Result<IntegerNumeral<'a>, Fault> {
        match digits {
            Some(digits) => Ok(IntegerNumeral { sign, digits }),
            None => Err(self.fault(Expected::Digit)),
        }
    }

    /// Moves over the digits and the point of a decimal number whose sign is read. `reason` is what a refusal says about
    /// a text without digits.
    #[inline(always)]
    fn decimal(&mut self, sign: Sign, reason: Expected) -> Result<DecimalNumeral<'a>, Fault> {
        let integer = self.digit_run();
        let fraction = if self.eat(b'.') { self.digit_run() } else { None };
        if integer.is_none() && fraction.is_none() {
            return Err(self.fault(reason));
        }
        Ok(DecimalNumeral {
            sign,
            integer: integer.unwrap_or_default(),
            fraction: fraction.unwrap_or_default(),
        })
    }

    /// Moves over the rest of the name of a special value, with which the literal ends.
    #[inline]
    fn last_letters(mut self, letters: &[u8]) -> Result<(), Fault> {
        for letter in letters {
            if !self.eat(*letter) {
                return Err(self.fault(Expected::Float));
            }
        }
        self.end(Expected::End)
    }
}

/// The digits after the zeros at the start.
#[inline]
pub(crate) fn without_leading_zeros(digits: &[u8]) -> &[u8] {
    match digits {
        [b'0', rest @ ..] => {
            cold_path();
            rest.split_at(find(rest, |digit| digit != b'0')).1
        }
        [..] => digits,
    }
}

#[cfg(test)]
mod tests;
