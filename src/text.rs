//! Strings, tokens and language tags.
//!
//! These are the types of `xs:string` and of the datatypes derived from it that aren't names. The names of XML, which
//! also derive from `xs:token`, are in [`name`](crate::name).
//!
//! Each type holds its text and derefs to `str`. The Recommendation gives strings no order, so these types have none.
//! To compare two of them as Rust strings, use `as_str`. The facets `length`, `minLength` and `maxLength` count
//! characters, while [`str::len`] counts bytes.
//!
//! Make one from a literal with [`parse`](crate::parse), or from a `&str` or a `String` with `try_from`. A refused
//! `String` comes back in [`Rejected`](crate::error::Rejected).
//!
//! # Whitespace
//!
//! - [`XmlString`]: `xs:string`, any characters that XML allows.
//! - [`NormalizedString`]: `xs:normalizedString`, a string without a tab, a line feed or a carriage return.
//! - [`Token`]: `xs:token`, words with one space between them.
//!
//! # Languages
//!
//! - [`Language`]: `xs:language`, a language tag such as `en-US`.

mod language;
mod string;

pub use language::Language;
pub use string::{NormalizedString, Token, XmlString};
