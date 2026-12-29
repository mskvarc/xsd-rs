//! The bounded integers, whose values are those of the integer types of Rust.

use crate::{
    Context,
    Datatype,
    Error,
    XsdType,
    kernel::{
        long_text::LongText,
        number::whole,
        number_form,
        short_text::{FOURTEEN_DIGITS_END, ShortText},
    },
    numeric::canonical::{canonical_integer, is_canonical_integer},
    scan::{
        fault::Expected,
        numeral::{self, Sign},
    },
    xsd_type::sealed::{Internal, LexicalMapping},
};
use alloc::string::String;
use core::cmp::Ordering;

/// A type of Rust that holds the integers of a bounded datatype.
trait Bounded: Sized {
    /// The most digits that write no integer out of the range, below zero or above it.
    const SAFE_DIGITS: usize;

    /// Whether a literal surely is in the range, by its form and the number of its digits. `false` says nothing about it.
    fn is_surely_in_range(literal: &str) -> bool;

    /// The integer with this absolute value, or its negative. `None` for one out of the range.
    fn new(is_negative: bool, magnitude: u64) -> Option<Self>;
}

/// Writes the integers of each type.
macro_rules! bounded {
    (signed { $($signed:ident)* } unsigned { $($unsigned:ident)* }) => {
        $(
            impl Bounded for $signed {
                const SAFE_DIGITS: usize = $signed::MAX.ilog10() as usize;

                #[inline]
                fn is_surely_in_range(literal: &str) -> bool {
                    number_form::is_integer_up_to(literal.as_bytes(), <$signed>::SAFE_DIGITS)
                }

                #[inline]
                fn new(is_negative: bool, magnitude: u64) -> Option<$signed> {
                    // Below zero there is one integer more than above it.
                    if magnitude > i64::MAX.unsigned_abs() + u64::from(is_negative) {
                        return None;
                    }
                    let number = if is_negative { magnitude.wrapping_neg() } else { magnitude };
                    $signed::try_from(number.cast_signed()).ok()
                }
            }
        )*
        $(
            impl Bounded for $unsigned {
                const SAFE_DIGITS: usize = $unsigned::MAX.ilog10() as usize;

                #[inline]
                fn is_surely_in_range(literal: &str) -> bool {
                    // Zero may have the sign of the numbers below it, and it is rare with one.
                    !literal.starts_with('-') && number_form::is_integer_up_to(literal.as_bytes(), <$unsigned>::SAFE_DIGITS)
                }

                #[inline]
                fn new(is_negative: bool, magnitude: u64) -> Option<$unsigned> {
                    // Zero may have the sign of the numbers below it.
                    let is_in_range = !is_negative || magnitude == 0;
                    $unsigned::try_from(magnitude).ok().filter(|_| is_in_range)
                }
            }
        )*
    };
}

bounded! {
    signed { i8 i16 i32 i64 }
    unsigned { u8 u16 u32 u64 }
}

/// Writes the lexical mapping of each type, with its datatype.
macro_rules! lexical_mapping {
    ($($type:ident, $datatype:ident;)*) => {
        $(
            impl LexicalMapping for $type {
                #[inline]
                fn check(literal: &str, internal: Internal) -> Result<(), Error> {
                    // A few digits come in lengths on both sides of the safe one, and a branch would often be the wrong one.
                    let is_known = const { <$type>::SAFE_DIGITS > 4 };
                    if is_known && <$type>::is_surely_in_range(literal) {
                        return Ok(());
                    }
                    // A literal that is not longer than that has a fault, but for zero with a sign.
                    if (!is_known || literal.len() > <$type>::SAFE_DIGITS) && $type::read_common(literal, internal, |_| ()).is_some() {
                        return Ok(());
                    }
                    check_any::<$type>(literal, Datatype::$datatype)
                }

                #[inline]
                fn read_common<R>(literal: &str, _: Internal, then: impl FnOnce($type) -> R) -> Option<R> {
                    let is_large = const { <$type>::SAFE_DIGITS > 4 };
                    // One digit alone is a column of its own, such as a grade or a count of children.
                    if is_large && let [digit @ b'0'..=b'9'] = literal.as_bytes() {
                        return <$type>::new(false, (digit - b'0').into()).map(then);
                    }
                    let number = if is_large { whole::integer(literal.as_bytes()) } else { whole::small_integer(literal.as_bytes()) }?;
                    <$type>::new(number.is_negative, number.digits).map(then)
                }

                #[inline]
                fn read(literal: &str, _: &Context<'_>, _: Internal) -> Result<$type, Error> {
                    if let Some(fault) = numeral::fault_at_start(literal, Expected::Digit) {
                        return Err(Error::lexical(Datatype::$datatype, fault));
                    }
                    read(literal, Datatype::$datatype)
                }

                #[inline]
                fn is_canonical(literal: &str, internal: Internal) -> bool {
                    match canonical_integer(literal) {
                        Some(number) => <$type>::new(number.is_negative, number.digits).is_some(),
                        // The largest `u64` has twenty digits.
                        None => is_canonical_integer(literal) && $type::check(literal, internal).is_ok(),
                    }
                }
            }
        )*
    };
}

/// Checks a literal of `datatype`, whatever its length.
#[inline]
fn check_any<T: Bounded>(literal: &str, datatype: Datatype) -> Result<(), Error> {
    if let Some(fault) = numeral::fault_at_start(literal, Expected::Digit) {
        return Err(Error::lexical(datatype, fault));
    }
    match numeral::fault_of_integer(literal) {
        None => read::<T>(literal, datatype).map(|_| ()),
        Some(fault) => Err(Error::lexical(datatype, fault)),
    }
}

/// Reads a literal of `datatype`, whatever its length.
#[inline(never)]
fn read<T: Bounded>(literal: &str, datatype: Datatype) -> Result<T, Error> {
    match numeral::integer(literal) {
        Ok(numeral) => numeral
            .magnitude()
            .and_then(|magnitude| T::new(numeral.sign == Sign::Minus, magnitude))
            .ok_or_else(|| Error::out_of_range(datatype)),
        Err(fault) => Err(Error::lexical(datatype, fault)),
    }
}

/// Appends the integer with this absolute value, or its negative.
#[inline]
fn append_integer(is_negative: bool, magnitude: u64, text: &mut String) {
    if magnitude < FOURTEEN_DIGITS_END {
        ShortText::of_integer(is_negative, magnitude).append_to(text);
    } else {
        text.push_str(LongText::new(is_negative, magnitude.into(), 0).as_str());
    }
}

lexical_mapping! {
    i8, Byte;
    i16, Short;
    i32, Int;
    i64, Long;
    u8, UnsignedByte;
    u16, UnsignedShort;
    u32, UnsignedInt;
    u64, UnsignedLong;
}

/// A literal may have a leading `+` and leading zeros.
impl XsdType for i8 {
    const DATATYPE: Datatype = Datatype::Byte;

    fn total_cmp(&self, other: &i8) -> Ordering {
        self.cmp(other)
    }

    fn append_to(&self, text: &mut String) {
        append_integer(self.is_negative(), self.unsigned_abs().into(), text);
    }
}

/// A literal may have a leading `+` and leading zeros.
impl XsdType for i16 {
    const DATATYPE: Datatype = Datatype::Short;

    fn total_cmp(&self, other: &i16) -> Ordering {
        self.cmp(other)
    }

    fn append_to(&self, text: &mut String) {
        append_integer(self.is_negative(), self.unsigned_abs().into(), text);
    }
}

/// A literal may have a leading `+` and leading zeros.
impl XsdType for i32 {
    const DATATYPE: Datatype = Datatype::Int;

    fn total_cmp(&self, other: &i32) -> Ordering {
        self.cmp(other)
    }

    fn append_to(&self, text: &mut String) {
        append_integer(self.is_negative(), self.unsigned_abs().into(), text);
    }
}

/// A literal may have a leading `+` and leading zeros.
impl XsdType for i64 {
    const DATATYPE: Datatype = Datatype::Long;

    fn total_cmp(&self, other: &i64) -> Ordering {
        self.cmp(other)
    }

    fn append_to(&self, text: &mut String) {
        append_integer(self.is_negative(), self.unsigned_abs(), text);
    }
}

/// A literal may have a leading `+` and leading zeros, and `-0` is valid too.
impl XsdType for u8 {
    const DATATYPE: Datatype = Datatype::UnsignedByte;

    fn total_cmp(&self, other: &u8) -> Ordering {
        self.cmp(other)
    }

    fn append_to(&self, text: &mut String) {
        append_integer(false, (*self).into(), text);
    }
}

/// A literal may have a leading `+` and leading zeros, and `-0` is valid too.
impl XsdType for u16 {
    const DATATYPE: Datatype = Datatype::UnsignedShort;

    fn total_cmp(&self, other: &u16) -> Ordering {
        self.cmp(other)
    }

    fn append_to(&self, text: &mut String) {
        append_integer(false, (*self).into(), text);
    }
}

/// A literal may have a leading `+` and leading zeros, and `-0` is valid too.
impl XsdType for u32 {
    const DATATYPE: Datatype = Datatype::UnsignedInt;

    fn total_cmp(&self, other: &u32) -> Ordering {
        self.cmp(other)
    }

    fn append_to(&self, text: &mut String) {
        append_integer(false, (*self).into(), text);
    }
}

/// A literal may have a leading `+` and leading zeros, and `-0` is valid too.
impl XsdType for u64 {
    const DATATYPE: Datatype = Datatype::UnsignedLong;

    fn total_cmp(&self, other: &u64) -> Ordering {
        self.cmp(other)
    }

    fn append_to(&self, text: &mut String) {
        append_integer(false, *self, text);
    }
}
