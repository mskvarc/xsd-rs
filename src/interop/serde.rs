//! `Serialize` and `Deserialize`.
//!
//! A value has one form in every format, so what one format holds can be copied into another one. It is a string with the
//! canonical representation, which is read through the lexical mapping, so only valid literals are accepted. `bool` and the
//! bounded integers are types of Rust and keep the forms of serde. `QName` and `Notation` have no canonical representation
//! and are written as a structure, always with both fields. A `TypedValue` is written as its datatype and its value.
//!
//! A binary format gets strings too. They are longer than numbers would be, and they hold every value that a later version
//! can read.

mod datatype;
mod identifier;
mod literal;
mod qualified_name;
mod text;
mod typed;
mod value;
