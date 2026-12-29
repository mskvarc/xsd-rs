//! `xs:float` and `xs:double`.

use crate::{
    Context,
    Datatype,
    Error,
    XsdType,
    canonical_text::{append, debug_as_text},
    error::ErrorKind,
    kernel::{number::scientific::scientific, number_form},
    scan::{
        fault::Expected,
        numeral::{self, FloatNumeral, Sign, SpecialValue},
    },
    xsd_type::{
        read_from_str,
        sealed::{Internal, LexicalMapping},
        total_cmp,
    },
};
use alloc::string::String;
use core::{cmp::Ordering, fmt};

mod binary;
mod canonical;
mod nearest;
mod power_of_ten;
mod shortest;

/// Writes a type over a floating-point type of Rust.
macro_rules! floating_point {
    ($($(#[$documentation:meta])* $name:ident, $number:ident;)*) => {
        $(
            $(#[$documentation])*
            #[derive(Clone, Copy, PartialEq, PartialOrd)]
            pub struct $name($number);

            impl $name {
                /// The value for a Rust number.
                #[must_use]
                pub const fn new(number: $number) -> $name {
                    $name(number)
                }

                #[doc = concat!("The value as an `", stringify!($number), "`.")]
                #[must_use]
                pub fn get(self) -> $number {
                    self.0
                }
            }

            impl $name {
                /// Reads a literal of any kind and length.
                #[inline(never)]
                fn read_any(literal: &str) -> Result<$name, Error> {
                    let number = match numeral::float(literal) {
                        Ok(FloatNumeral::Number { exponent, .. }) => nearest::read(literal, exponent),
                        Ok(FloatNumeral::Special(value)) => return Ok($name::of_special(value)),
                        Err(fault) => return Err(Error::lexical(Datatype::$name, fault)),
                    };
                    number.map($name).ok_or_else(|| Error::new(ErrorKind::Lexical, Datatype::$name))
                }

                /// A value that is not a number.
                #[inline]
                fn of_special(value: SpecialValue) -> $name {
                    $name(match value {
                        SpecialValue::Infinity(Sign::Plus) => $number::INFINITY,
                        SpecialValue::Infinity(Sign::Minus) => $number::NEG_INFINITY,
                        SpecialValue::NotANumber => $number::NAN,
                    })
                }
            }

            impl LexicalMapping for $name {
                #[inline]
                fn check(literal: &str, _: Internal) -> Result<(), Error> {
                    if number_form::is_scientific(literal.as_bytes()) {
                        return Ok(());
                    }
                    if let Some(fault) = numeral::fault_at_start(literal, Expected::Float) {
                        return Err(Error::lexical(Datatype::$name, fault));
                    }
                    if numeral::special(literal).is_some() {
                        return Ok(());
                    }
                    match numeral::fault_of_float(literal) {
                        None => Ok(()),
                        Some(fault) => Err(Error::lexical(Datatype::$name, fault)),
                    }
                }

                #[inline]
                fn read_common<R>(literal: &str, _: Internal, then: impl FnOnce($name) -> R) -> Option<R> {
                    let number = scientific(literal.as_bytes())?;
                    let magnitude = nearest::nearest::<$number>(number.digits, number.exponent())?;
                    Some(then($name(if number.is_negative() { -magnitude } else { magnitude })))
                }

                #[inline]
                fn read(literal: &str, _: &Context<'_>, _: Internal) -> Result<$name, Error> {
                    if let Some(fault) = numeral::fault_at_start(literal, Expected::Float) {
                        return Err(Error::lexical(Datatype::$name, fault));
                    }
                    if let Some(value) = numeral::special(literal) {
                        return Ok($name::of_special(value));
                    }
                    $name::read_any(literal)
                }

                #[inline]
                fn is_canonical(literal: &str, _: Internal) -> bool {
                    canonical::is_canonical(literal, $number::DIGITS, $number::MAX_10_EXP)
                }
            }

            impl XsdType for $name {
                const DATATYPE: Datatype = Datatype::$name;

                /// Whether the two values are the same. NaN is identical to itself, and the two zeros aren't identical.
                fn identical(&self, other: &$name) -> bool {
                    self.0.is_nan() && other.0.is_nan() || self.0.to_bits() == other.0.to_bits()
                }

                /// The order of the numbers, with the negative zero before the positive one and NaN last.
                fn total_cmp(&self, other: &$name) -> Ordering {
                    // The method of Rust puts a NaN with a sign first, and tells one NaN from another.
                    match (self.0.is_nan(), other.0.is_nan()) {
                        (false, false) => self.0.total_cmp(&other.0),
                        (is_nan, is_other_nan) => is_nan.cmp(&is_other_nan),
                    }
                }

                fn append_to(&self, text: &mut String) {
                    match canonical::scientific(self.0) {
                        Some(digits) => digits.append_to(text),
                        None => append(self, text),
                    }
                }
            }

            read_from_str!($name);
            debug_as_text!($name);

            impl From<$number> for $name {
                fn from(number: $number) -> $name {
                    $name(number)
                }
            }

            impl From<$name> for $number {
                fn from(value: $name) -> $number {
                    value.0
                }
            }

            /// Writes the canonical representation, with one digit before the point and an exponent, such as `1.0E2`.
            /// It reads back as the same value.
            ///
            /// A width, a fill, `+` and `0` in the format work as they do for Rust numbers. A precision has no effect,
            /// because the text is always the whole value. To round, format the number that `get` returns.
            impl fmt::Display for $name {
                #[inline]
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    canonical::write(self.0, f)
                }
            }
        )*
    };
}

floating_point! {
    /// A value of `xs:float`, an IEEE 754 binary32 number (XSD 1.1 Part 2 section 3.3.4).
    ///
    /// It's an `f32` that reads and writes text by the rules of XSD. `==` and `<` are those of `f32`, so NaN equals
    /// nothing, not even itself.
    ///
    /// ```
    /// use xsd_rs::numeric::{Double, Float};
    ///
    /// let ratio: Float = xsd_rs::parse("0.25")?;
    /// assert_eq!(ratio.to_string(), "2.5E-1");
    /// assert_eq!(Double::new(ratio.get().into()), Double::new(0.25));
    ///
    /// assert_eq!(xsd_rs::parse::<Float>("16777217")?.get(), 16_777_216.0);
    /// assert_eq!(xsd_rs::parse::<Float>("1E39")?.get(), f32::INFINITY);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// A literal is rounded to the nearest value. A number beyond the largest value reads as infinity and one too close
    /// to zero reads as zero, and neither is an error.
    ///
    /// The canonical text of a finite value is a JSON number (RFC 8259 section 6). The other texts are `INF`, `-INF`
    /// and `NaN`, which JSON doesn't have.
    ///
    /// An `xs:float` never equals an `xs:double` or an `xs:decimal`, so the types don't convert into each other. Go
    /// through the number, as in `Double::new(ratio.get().into())`, or through the text.
    #[doc(alias = "f32")]
    Float, f32;
    /// A value of `xs:double`, an IEEE 754 binary64 number (XSD 1.1 Part 2 section 3.3.5).
    ///
    /// It's an `f64` that reads and writes text by the rules of XSD. `==` and `<` are those of `f64`, so NaN equals
    /// nothing, not even itself.
    ///
    /// ```
    /// use xsd_rs::numeric::Double;
    ///
    /// let length: Double = xsd_rs::parse("100")?;
    /// assert_eq!(length.get(), 100.0);
    /// assert_eq!(length.to_string(), "1.0E2");
    /// assert_eq!(xsd_rs::parse::<Double>("1E309")?.get(), f64::INFINITY);
    ///
    /// const FREEZING: Double = Double::new(273.15);
    /// assert!(length < FREEZING);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// A literal is rounded to the nearest value. A number beyond the largest value reads as infinity and one too close
    /// to zero reads as zero, and neither is an error.
    ///
    /// The canonical text of a finite value is a JSON number (RFC 8259 section 6). The other texts are `INF`, `-INF`
    /// and `NaN`, which JSON doesn't have.
    ///
    /// An `xs:double` never equals an `xs:float` or an `xs:decimal`, so the types don't convert into each other. Go
    /// through the number, as in `Double::new(ratio.get().into())` for a [`Float`], or through the text.
    #[doc(alias = "f64")]
    Double, f64;
}

total_cmp! {
    numeric::Float: "NaN", "INF";
    numeric::Double: "NaN", "INF";
}

#[cfg(test)]
mod tests {
    use crate::{XsdType, numeric::Double};

    #[test]
    fn identity_joins_nan_and_tells_the_zeros_apart() {
        let (nan, other_nan) = (Double::new(f64::NAN), Double::new(-f64::NAN));
        assert_ne!(nan, nan);
        assert!(nan.identical(&other_nan));
        assert_eq!(Double::new(0.0), Double::new(-0.0));
        assert!(!Double::new(0.0).identical(&Double::new(-0.0)));
        assert!(!nan.identical(&Double::new(1.0)));
        assert!(Double::new(1.0).identical(&Double::new(1.0)));
    }
}
