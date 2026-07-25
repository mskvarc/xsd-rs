use super::LexicalFormOf;
use crate::lexical::lexical_form;
use std::{
    borrow::{Borrow, ToOwned},
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
};

fn check_bytes(s: &[u8]) -> bool {
    match std::str::from_utf8(s) {
        Ok(s) => iri_rs::Uri::parse(s).is_ok(),
        Err(_) => false,
    }
}

lexical_form! {
    /// XSD `anyURI` lexical form.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#anyURI>
    ty: AnyUri,

    /// Owned XSD `anyURI` lexical form.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#anyURI>
    buffer: AnyUriBuf,

    /// Creates a new `anyURI` from a string.
    new,

    /// Creates a new `anyURI` from a string without checking it.
    ///
    /// # Safety
    ///
    /// The input string must be a valid XSD `anyURI`.
    new_unchecked,

    value: crate::AnyUriBuf,
    error: InvalidAnyUri,
    as_ref: as_any_uri,
    parent_forms: {}
}

impl AnyUri {
    #[inline]
    /// Borrows this lexical form as a URI.
    pub fn as_uri(&self) -> iri_rs::Uri<&str> {
        iri_rs::Uri::parse(self.as_str()).unwrap()
    }
}

impl AnyUriBuf {
    #[inline]
    /// Borrows this lexical form as a URI.
    pub fn as_uri(&self) -> iri_rs::Uri<&str> {
        iri_rs::Uri::parse(self.as_str()).unwrap()
    }

    #[inline]
    /// Interprets this lexical form as an `xsd:anyURI` value.
    pub fn value(&self) -> Self {
        self.clone()
    }
}

impl PartialEq for AnyUri {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for AnyUri {}

impl Hash for AnyUri {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.as_str().hash(h)
    }
}

impl Ord for AnyUri {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl PartialOrd for AnyUri {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialOrd for AnyUriBuf {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AnyUriBuf {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_any_uri().cmp(other.as_any_uri())
    }
}

impl LexicalFormOf<crate::AnyUriBuf> for AnyUri {
    type ValueError = std::convert::Infallible;

    fn try_as_value(&self) -> Result<crate::AnyUriBuf, Self::ValueError> {
        Ok(self.to_owned())
    }
}
