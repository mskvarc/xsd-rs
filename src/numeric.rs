//! Decimals and integers of any size, floats and doubles.
//!
//! `xs:decimal` and the integers are exact and have no limit. `xs:float` and `xs:double` are the numbers of IEEE 754.
//!
//! # Exact numbers
//!
//! - [`Decimal`]: `xs:decimal`, a decimal number of any size.
//! - [`Integer`]: `xs:integer`, an integer of any size.
//! - [`NonNegativeInteger`], [`PositiveInteger`], [`NonPositiveInteger`] and [`NegativeInteger`]: the integers with a
//!   bound at zero.
//!
//! The bounded integers are plain Rust types, `i8` to `i64` for `xs:byte` to `xs:long` and `u8` to `u64` for
//! `xs:unsignedByte` to `xs:unsignedLong`.
//!
//! # Floating-point numbers
//!
//! - [`Double`]: `xs:double`, over `f64`.
//! - [`Float`]: `xs:float`, over `f32`.
//!
//! # The text of a number
//!
//! [`parse`](crate::parse) follows the rules of XSD, which aren't those of `str::parse`. Zero may have either sign, so
//! `-0` is a valid `xs:unsignedByte`. Infinity is `INF` and not `inf`. The canonical text of an `xs:double` always has
//! an exponent, so 100 is `1.0E2`. The canonical text of a finite number of any datatype is also a JSON number.
//!
//! # Calculating
//!
//! These types compare numbers and don't calculate. For an approximate result, take the nearest `f64` with
//! `to_f64_nearest`, which [`Decimal`], [`Integer`] and [`Value`](crate::Value) have. For an exact one, convert to
//! `BigDecimal` with the feature `bigdecimal-0_4`, or to `BigInt` with `num-bigint-0_4` or `num-bigint-0_5`. The
//! crate has no conversions for `rust_decimal`, so write the canonical text to go there and use
//! [`parse`](crate::parse) to come back.
//!
//! # An `f64` as a `Decimal`
//!
//! An `f64` holds a binary number, so it becomes a decimal through its text. That is the shortest decimal number that
//! reads as the same `f64`. Infinity and NaN have no `xs:decimal`. [`Decimal::to_f64_nearest`] is the way back, and it
//! rounds.
//!
//! ```
//! use xsd_rs::numeric::Decimal;
//!
//! let price: Decimal = xsd_rs::parse(&0.1_f64.to_string())?;
//! assert_eq!(price, Decimal::new(1, 1)?);
//! assert_eq!(price.to_f64_nearest(), 0.1);
//! assert!(xsd_rs::parse::<Decimal>(&f64::NAN.to_string()).is_err());
//! # Ok::<(), xsd_rs::Error>(())
//! ```

mod bounded;
mod canonical;
pub(crate) mod conversion;
mod decimal;
mod float;
mod integer;
mod sign_restricted;

pub use decimal::Decimal;
pub use float::{Double, Float};
pub use integer::Integer;
pub use sign_restricted::{NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger};
