//! The conversions with the types of other crates, one file for each feature.
//!
//! A conversion never changes the value. It is `From` where every value of the source has an exact counterpart in the
//! target, and `TryFrom` otherwise. The error has the kind [`NoCounterpart`](crate::error::ErrorKind::NoCounterpart) where the
//! target is a type of another crate, and [`ValueSpace`](crate::error::ErrorKind::ValueSpace) where it is one of this crate.
//! Its message gives the reason.
//!
//! The documentation of [`temporal`](crate::temporal) has the table of what `chrono` and `jiff` hold and XSD does not, and the
//! other way round.

#[cfg(feature = "bigdecimal-0_4")]
mod bigdecimal;
#[cfg(feature = "chrono-0_4")]
mod chrono;
#[cfg(feature = "jiff-1")]
mod jiff;
#[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
mod length;
#[cfg(feature = "num-bigint-0_4")]
mod num_bigint;
#[cfg(feature = "num-bigint-0_5")]
mod num_bigint_0_5;
#[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
mod offset;
#[cfg(feature = "serde")]
mod serde;
