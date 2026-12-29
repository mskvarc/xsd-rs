//! The four integers without a limit on one side of zero.

use crate::{
    Context,
    Datatype,
    Error,
    XsdType,
    canonical_text::debug_as_text,
    kernel::number::whole::{self, Whole},
    numeric::{
        Integer,
        canonical::{canonical_integer, is_canonical_integer},
    },
    scan::numeral::{self, IntegerNumeral},
    xsd_type::{
        read_from_str,
        sealed::{Internal, LexicalMapping},
        total_cmp,
    },
};
use alloc::string::String;
use core::{cmp::Ordering, fmt};

/// The integer with this sign and these digits, when it compares with zero in an allowed way.
#[inline]
fn with_side(number: Whole, is_allowed: impl Fn(Ordering) -> bool) -> Option<Integer> {
    let side = if number.digits == 0 {
        Ordering::Equal
    } else if number.is_negative {
        Ordering::Less
    } else {
        Ordering::Greater
    };
    is_allowed(side).then(|| Integer::from_short(number))
}

/// Reads an integer of `datatype`, whose integers are those that compare with zero in an allowed way. `value` makes the
/// result from the numeral.
#[inline]
fn read<T>(literal: &str, datatype: Datatype, is_allowed: impl Fn(Ordering) -> bool, value: impl FnOnce(&IntegerNumeral<'_>) -> T) -> Result<T, Error> {
    // Nearly every literal that comes here has a fault.
    if let Some(fault) = numeral::fault_of_integer(literal) {
        return Err(Error::lexical(datatype, fault));
    }
    match numeral::integer(literal) {
        Ok(numeral) if numeral.has_side(is_allowed) => Ok(value(&numeral)),
        Ok(_) => Err(Error::out_of_range(datatype)),
        Err(fault) => Err(Error::lexical(datatype, fault)),
    }
}

/// Writes a type over `Integer` with the traits that the four types share.
macro_rules! sign_restricted {
    ($($(#[$documentation:meta])* $name:ident, $is_allowed:expr;)*) => {
        $(
            $(#[$documentation])*
            #[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
            pub struct $name(pub(super) Integer);

            impl $name {
                /// Whether the integers that compare so with zero are in the value space.
                pub(super) fn has_side(side: Ordering) -> bool {
                    $is_allowed(side)
                }
            }

            impl LexicalMapping for $name {
                #[inline]
                fn check(literal: &str, internal: Internal) -> Result<(), Error> {
                    if $name::read_common(literal, internal, |_| ()).is_some() {
                        return Ok(());
                    }
                    read(literal, Datatype::$name, $is_allowed, |_| ())
                }

                #[inline]
                fn read_common<R>(literal: &str, _: Internal, then: impl FnOnce($name) -> R) -> Option<R> {
                    let number = whole::integer(literal.as_bytes()).and_then(|number| with_side(number, $is_allowed));
                    number.map($name).map(then)
                }

                #[inline]
                fn read(literal: &str, _: &Context<'_>, _: Internal) -> Result<$name, Error> {
                    read(literal, Datatype::$name, $is_allowed, |numeral| $name(Integer::from_numeral(numeral)))
                }

                #[inline]
                fn is_canonical(literal: &str, internal: Internal) -> bool {
                    match canonical_integer(literal) {
                        Some(number) => with_side(number, $is_allowed).is_some(),
                        None => is_canonical_integer(literal) && $name::check(literal, internal).is_ok(),
                    }
                }
            }

            impl XsdType for $name {
                const DATATYPE: Datatype = Datatype::$name;

                fn total_cmp(&self, other: &$name) -> Ordering {
                    self.cmp(other)
                }

                fn append_to(&self, text: &mut String) {
                    self.0.append_to(text);
                }
            }

            read_from_str!($name);

            /// Writes the canonical representation, with no `+` and no leading zeros.
            ///
            /// A width, a fill, `+` and `0` in the format work as they do for Rust integers. A precision has no effect,
            /// because the text is always the exact value.
            impl fmt::Display for $name {
                #[inline]
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    fmt::Display::fmt(&self.0, f)
                }
            }

            debug_as_text!($name);
        )*
    };
}

sign_restricted! {
    /// A value of `xs:nonPositiveInteger`, an integer of at most 0 (XSD 1.1 Part 2 section 3.4.14).
    ///
    /// Zero may have either sign or none. Every other literal starts with `-`.
    ///
    /// ```
    /// use xsd_rs::numeric::NonPositiveInteger;
    ///
    /// let debt: NonPositiveInteger = xsd_rs::parse("-250")?;
    /// assert_eq!(debt.to_string(), "-250");
    /// assert!(NonPositiveInteger::try_from(1).is_err());
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    NonPositiveInteger, Ordering::is_le;
    /// A value of `xs:negativeInteger`, an integer of at most −1 (XSD 1.1 Part 2 section 3.4.15).
    ///
    /// ```
    /// use xsd_rs::numeric::NegativeInteger;
    ///
    /// let below: NegativeInteger = xsd_rs::parse("-1")?;
    /// assert_eq!(below, NegativeInteger::try_from(-1)?);
    /// assert!(xsd_rs::parse::<NegativeInteger>("-0").is_err());
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    NegativeInteger, Ordering::is_lt;
    /// A value of `xs:nonNegativeInteger`, an integer of at least 0 (XSD 1.1 Part 2 section 3.4.20).
    ///
    /// A literal may start with `+`, and zero may start with `-`.
    ///
    /// ```
    /// use xsd_rs::numeric::NonNegativeInteger;
    ///
    /// let count: NonNegativeInteger = xsd_rs::parse("+20")?;
    /// assert_eq!(count, NonNegativeInteger::from(20_u8));
    /// assert_eq!(usize::try_from(&count)?, 20);
    /// assert!(u8::try_from(NonNegativeInteger::from(300_u16)).is_err());
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    NonNegativeInteger, Ordering::is_ge;
    /// A value of `xs:positiveInteger`, an integer of at least 1 (XSD 1.1 Part 2 section 3.4.25).
    ///
    /// ```
    /// use xsd_rs::numeric::PositiveInteger;
    ///
    /// let page: PositiveInteger = xsd_rs::parse("1")?;
    /// assert_eq!(u64::try_from(page)?, 1);
    /// assert!(xsd_rs::parse::<PositiveInteger>("0").is_err());
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    PositiveInteger, Ordering::is_gt;
}

total_cmp! {
    numeric::NonPositiveInteger: "0", "-5";
    numeric::NegativeInteger: "-1", "-5";
    numeric::NonNegativeInteger: "10", "9";
    numeric::PositiveInteger: "10", "9";
}
