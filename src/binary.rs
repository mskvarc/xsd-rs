//! Octets, written in hexadecimal digits or in Base64.
//!
//! Both types hold the octets and deref to `[u8]`. They are two primitive datatypes, so a value of one never equals a
//! value of the other. Neither has an order. The facets `length`, `minLength` and `maxLength` count octets.
//!
//! - [`HexBinary`]: `xs:hexBinary`, two hexadecimal digits for each octet.
//! - [`Base64Binary`]: `xs:base64Binary`, the Base64 of RFC 2045.

mod base64;
mod hex;
mod octets;

pub use base64::Base64Binary;
pub use hex::HexBinary;
