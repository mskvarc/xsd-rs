//! The conversions between the exact numbers.
//!
//! A conversion never changes the value. It is `From` where every value of the source is one of the target, and
//! `TryFrom` with the kind [`ValueSpace`](crate::error::ErrorKind::ValueSpace) otherwise. The integers of Rust that are
//! no type of a datatype have the kind [`NoCounterpart`](crate::error::ErrorKind::NoCounterpart) and the datatype of the
//! source.

use crate::{
    Datatype,
    Error,
    error::{ErrorKind, cause::Requirement},
    numeric::{Decimal, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
};

/// A type over a decimal whose values are some of those of `xs:decimal`.
pub(crate) trait FromDecimal: Sized {
    /// Whether the type holds the value.
    fn holds(value: &Decimal) -> bool;

    /// The same value, which the type holds.
    fn from_held(value: Decimal) -> Self;
}

impl FromDecimal for Integer {
    fn holds(value: &Decimal) -> bool {
        value.is_integer()
    }

    fn from_held(value: Decimal) -> Integer {
        Integer(value)
    }
}

/// Writes `FromDecimal` for the integers with a bound at zero.
macro_rules! sign_restricted_from_decimal {
    ($($type:ident),+) => {
        $(
            impl FromDecimal for $type {
                fn holds(value: &Decimal) -> bool {
                    Integer::holds(value) && $type::has_side(value.cmp_zero())
                }

                fn from_held(value: Decimal) -> $type {
                    $type(Integer(value))
                }
            }
        )+
    };
}

sign_restricted_from_decimal!(NonPositiveInteger, NegativeInteger, NonNegativeInteger, PositiveInteger);

/// The same value in the type of `datatype`, which may not hold it.
fn narrow<T: FromDecimal>(value: impl Into<Decimal>, datatype: Datatype) -> Result<T, Error> {
    let value = value.into();
    if T::holds(&value) { Ok(T::from_held(value)) } else { Err(not_held(datatype)) }
}

/// The error for a number that an integer datatype does not have.
#[cold]
pub(crate) fn not_held(datatype: Datatype) -> Error {
    if datatype == Datatype::Integer {
        Error::because(ErrorKind::ValueSpace, datatype, Requirement::WholeNumber)
    } else {
        // The message gives the range of every other one, which says that its numbers have no fraction.
        Error::new(ErrorKind::ValueSpace, datatype)
    }
}

/// Writes `From` for each source into a type that holds all its values, by one expression.
macro_rules! widened {
    ($($source:ty => $target:ty, |$value:ident| $body:expr;)*) => {
        $(
            /// The same number.
            impl From<$source> for $target {
                fn from($value: $source) -> $target {
                    $body
                }
            }
        )*
    };
}

/// Writes `From` for the integers of Rust into each integer that holds all of them, and `TryFrom` into the others.
macro_rules! from_native {
    (signed: $($signed:ty),+; unsigned: $($unsigned:ty),+;) => {
        $(
            /// The same number.
            impl From<$signed> for Integer {
                fn from(number: $signed) -> Integer {
                    Integer(Decimal::from(number))
                }
            }

            narrowed! {
                $signed => NonNegativeInteger, NonNegativeInteger;
                $signed => PositiveInteger, PositiveInteger;
                $signed => NonPositiveInteger, NonPositiveInteger;
                $signed => NegativeInteger, NegativeInteger;
            }
        )+
        $(
            /// The same number.
            impl From<$unsigned> for Integer {
                fn from(number: $unsigned) -> Integer {
                    Integer(Decimal::from(number))
                }
            }

            /// The same number.
            impl From<$unsigned> for NonNegativeInteger {
                fn from(number: $unsigned) -> NonNegativeInteger {
                    NonNegativeInteger(Integer::from(number))
                }
            }

            narrowed! {
                $unsigned => PositiveInteger, PositiveInteger;
            }
        )+
    };
}

/// Writes `TryFrom` for each source into a type that does not hold all its values. The second name is the datatype that
/// the error names.
macro_rules! narrowed {
    ($($source:ty => $target:ty, $datatype:ident;)*) => {
        $(
            #[doc = concat!("The same number, if `", stringify!($datatype), "` can hold it.")]
            impl TryFrom<$source> for $target {
                type Error = Error;

                fn try_from(value: $source) -> Result<$target, Error> {
                    narrow(value, Datatype::$datatype)
                }
            }
        )*
    };
}

/// Writes `TryFrom` for a number without a limit into integers of Rust, from a borrowed one and from an owned one. The
/// expression borrows the number as a decimal. Each type has the datatype and the kind of its refusal.
macro_rules! into_integers {
    ($source:ident, |$value:ident| $decimal:expr => $($target:ident: $datatype:ident, $kind:ident;)+) => {
        $(
            #[doc = concat!("The same number, if `", stringify!($target), "` can hold it. The number isn't copied.")]
            impl TryFrom<&$source> for $target {
                type Error = Error;

                fn try_from($value: &$source) -> Result<$target, Error> {
                    let decimal: &Decimal = $decimal;
                    decimal.to_native().ok_or_else(|| Error::new(ErrorKind::$kind, Datatype::$datatype))
                }
            }

            #[doc = concat!("The same number, as for a borrowed `", stringify!($source), "`.")]
            impl TryFrom<$source> for $target {
                type Error = Error;

                fn try_from(value: $source) -> Result<$target, Error> {
                    $target::try_from(&value)
                }
            }
        )+
    };
}

/// Writes `TryFrom` for each number without a limit into the integers of Rust.
macro_rules! into_native {
    ($($source:ident, |$value:ident| $decimal:expr;)+) => {
        $(
            into_integers! {
                $source, |$value| $decimal =>
                i8: Byte, ValueSpace;
                i16: Short, ValueSpace;
                i32: Int, ValueSpace;
                i64: Long, ValueSpace;
                u8: UnsignedByte, ValueSpace;
                u16: UnsignedShort, ValueSpace;
                u32: UnsignedInt, ValueSpace;
                u64: UnsignedLong, ValueSpace;
                i128: $source, NoCounterpart;
                isize: $source, NoCounterpart;
                u128: $source, NoCounterpart;
                usize: $source, NoCounterpart;
            }
        )+
    };
}

widened! {
    i8 => Decimal, |number| Decimal::from_integer(number < 0, number.unsigned_abs().into());
    i16 => Decimal, |number| Decimal::from_integer(number < 0, number.unsigned_abs().into());
    i32 => Decimal, |number| Decimal::from_integer(number < 0, number.unsigned_abs().into());
    i64 => Decimal, |number| Decimal::from_integer(number < 0, number.unsigned_abs().into());
    i128 => Decimal, |number| Decimal::from_integer(number < 0, number.unsigned_abs());
    isize => Decimal, |number| Decimal::from(number as i64);
    u8 => Decimal, |number| Decimal::from_integer(false, number.into());
    u16 => Decimal, |number| Decimal::from_integer(false, number.into());
    u32 => Decimal, |number| Decimal::from_integer(false, number.into());
    u64 => Decimal, |number| Decimal::from_integer(false, number.into());
    u128 => Decimal, |number| Decimal::from_integer(false, number);
    usize => Decimal, |number| Decimal::from(number as u64);
}

from_native! {
    signed: i8, i16, i32, i64, i128, isize;
    unsigned: u8, u16, u32, u64, u128, usize;
}

widened! {
    Integer => Decimal, |value| value.0;
    NonPositiveInteger => Decimal, |value| value.0.0;
    NegativeInteger => Decimal, |value| value.0.0;
    NonNegativeInteger => Decimal, |value| value.0.0;
    PositiveInteger => Decimal, |value| value.0.0;
    NonPositiveInteger => Integer, |value| value.0;
    NegativeInteger => Integer, |value| value.0;
    NonNegativeInteger => Integer, |value| value.0;
    PositiveInteger => Integer, |value| value.0;
    NegativeInteger => NonPositiveInteger, |value| NonPositiveInteger(value.0);
    PositiveInteger => NonNegativeInteger, |value| NonNegativeInteger(value.0);
}

narrowed! {
    Decimal => Integer, Integer;
    Decimal => NonPositiveInteger, NonPositiveInteger;
    Decimal => NegativeInteger, NegativeInteger;
    Decimal => NonNegativeInteger, NonNegativeInteger;
    Decimal => PositiveInteger, PositiveInteger;
    Integer => NonPositiveInteger, NonPositiveInteger;
    Integer => NegativeInteger, NegativeInteger;
    Integer => NonNegativeInteger, NonNegativeInteger;
    Integer => PositiveInteger, PositiveInteger;
    NonPositiveInteger => NegativeInteger, NegativeInteger;
    NonNegativeInteger => PositiveInteger, PositiveInteger;
}

into_native! {
    Decimal, |value| value;
    Integer, |value| &value.0;
    NonPositiveInteger, |value| &value.0.0;
    NegativeInteger, |value| &value.0.0;
    NonNegativeInteger, |value| &value.0.0;
    PositiveInteger, |value| &value.0.0;
}
