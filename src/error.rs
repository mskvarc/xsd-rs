//! Why a literal, a value or a conversion is refused.
//!
//! The error itself is [`Error`](crate::Error) at the crate root, because every operation of the crate returns it. This
//! module holds what it is made of.
//!
//! # Reasons
//!
//! - [`ErrorKind`]: the class of the fault, from [`Error::kind`](crate::Error::kind).
//! - [`Limit`]: the limit of the crate that a literal or a value exceeds, from [`Error::limit`](crate::Error::limit).
//! - [`Reason`]: the reason as a clause of its own, from [`Error::reason`](crate::Error::reason).
//!
//! # Refused text
//!
//! - [`Rejected`]: a `String` that a conversion refused, given back with the error.
//! - [`UnknownDatatype`]: a text that is not the name of a [`Datatype`](crate::Datatype).

mod broken_rule;
pub(crate) mod cause;
mod excerpt;
#[cfg(feature = "assertions")]
mod failed_test;
mod kind;
mod limit;
mod place;
mod reason;
pub(crate) mod refusal;
mod rejected;
mod unknown_datatype;

pub use kind::ErrorKind;
pub use limit::Limit;
pub use reason::Reason;
pub use rejected::Rejected;
pub use unknown_datatype::UnknownDatatype;
