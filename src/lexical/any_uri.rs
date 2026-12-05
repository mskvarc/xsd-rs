use super::LexicalFormOf;
use crate::macros::str_newtype;
use std::{
    borrow::ToOwned,
    cmp::Ordering,
    hash::{Hash, Hasher},
};

fn validate(s: &str) -> bool {
    iri_rs::Uri::parse(s).is_ok()
}

str_newtype! {
    /// XSD `anyURI` lexical form.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#anyURI>
    pub struct AnyUri(str);

    /// Owned XSD `anyURI` lexical form.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#anyURI>
    pub struct AnyUriBuf(String);

    pub struct InvalidAnyUri;

    datatype: "anyURI",
    as_ref: as_any_uri,
    validate: validate,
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

impl LexicalFormOf<crate::AnyUriBuf> for AnyUri {
    type ValueError = std::convert::Infallible;

    fn try_as_value(&self) -> Result<crate::AnyUriBuf, Self::ValueError> {
        Ok(self.to_owned())
    }
}
