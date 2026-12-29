//! Checked literals that keep their spelling.
//!
//! A value doesn't keep the spelling of its literal, so `01` and `1` give the same `xs:integer`. Use one of these types
//! for a field that has to keep the text as it was written and still give you the value.
//!
//! - [`Lexical`]: a literal that borrows its text.
//! - [`LexicalBuf`]: a literal that owns its text.
//!
//! Both take the datatype as a Rust type. If you only learn the datatype at run time, keep the text and the
//! [`Datatype`](crate::Datatype) in two fields, and check them with [`Datatype::validate`](crate::Datatype::validate).

mod lexical;

pub use lexical::{Lexical, LexicalBuf};
