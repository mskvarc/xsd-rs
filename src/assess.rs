//! What a datatype says about a literal and about a value. There is one path for built-in and user-defined datatypes.
//!
//! - [`literal`] checks a literal and reads its value.
//! - [`value`] checks whether a value belongs to a datatype.
//! - [`canonical`] writes the canonical representation of both.
//! - [`normalization`] does what the facet `whiteSpace` asks before the check.
//!
//! The other files help these four. [`union`] looks for the member type that accepts a literal, and [`text`] says what the text of
//! a value tells about it. [`call`] and [`entity`] hold what a caller knows.

pub(crate) mod call;
pub(crate) mod canonical;
pub(crate) mod entity;
pub(crate) mod literal;
pub(crate) mod normalization;
mod text;
mod union;
pub(crate) mod value;
