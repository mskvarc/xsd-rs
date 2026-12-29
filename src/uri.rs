//! References to resources.
//!
//! - [`AnyUri`]: `xs:anyURI`, a text that is meant as an IRI reference and doesn't have to be a legal one.
//!
//! [`AnyUri::to_iri_ref`] returns the text as an [`IriRef`](iri_rs::IriRef) of `iri-rs`, if it is one.

mod any_uri;
mod legacy_extended;
pub(crate) mod percent_encoding;

pub use any_uri::AnyUri;
