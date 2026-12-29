//! XML names, name tokens, qualified names, and lists of them.
//!
//! The grammar is that of XML 1.0 (Fifth Edition) and Namespaces in XML 1.0 (Third Edition). Each type for a single
//! name holds its text and derefs to `str`, and each list derefs to a slice of its items.
//!
//! You can call the methods of `str` on a name. `cmp` orders by code point, although names have no order in XSD. `len`
//! counts bytes, and the length that the facets mean is `chars().count()`.
//!
//! # Names
//!
//! - [`NmToken`]: `xs:NMTOKEN`, any of the characters of a name, in any order.
//! - [`Name`]: `xs:Name`, which starts with a letter, a colon or an underscore.
//! - [`NcName`]: `xs:NCName`, a name without a colon.
//!
//! # Names in a document
//!
//! - [`Id`] and [`IdRef`]: `xs:ID` and `xs:IDREF`, the identifier of an element and a reference to one.
//! - [`Entity`]: `xs:ENTITY`, the name of an unparsed entity, which a [`Context`](crate::Context) declares.
//!
//! # Lists
//!
//! - [`NmTokens`], [`IdRefs`] and [`Entities`]: `xs:NMTOKENS`, `xs:IDREFS` and `xs:ENTITIES`, with one item or more.
//!
//! # Names in a namespace
//!
//! - [`QName`]: `xs:QName`, a namespace name and a local part. A [`Context`](crate::Context) resolves its prefix.
//! - [`Notation`]: `xs:NOTATION`, the qualified name of a declared notation.

mod entity;
mod id;
mod list;
mod nm_token;
mod notation;
mod qname;
mod xml_name;

pub use entity::Entity;
pub use id::{Id, IdRef};
pub use list::{Entities, IdRefs, NmTokens};
pub use nm_token::NmToken;
pub use notation::Notation;
pub use qname::QName;
pub use xml_name::{Name, NcName};
