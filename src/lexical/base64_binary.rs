use crate::macros::str_newtype;

use std::{
    borrow::ToOwned,
    cmp::Ordering,
    hash::{Hash, Hasher},
};

str_newtype! {
    /// Base 64 string.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#base64Binary>
    pub struct Base64Binary(str);

    /// Owned base 64 string.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#base64Binary>
    pub struct Base64BinaryBuf(String);

    pub struct InvalidBase64Binary;

    datatype: "base64Binary",
    as_ref: as_base64_binary,
    validate: validate,
}

impl Base64Binary {
    #[inline(always)]
    fn as_canonical_str(&self) -> &str {
        self.as_str()
    }

    #[inline(always)]
    /// Decodes this lexical form into a byte sequence.
    pub fn value(&self) -> crate::Base64BinaryBuf {
        crate::Base64BinaryBuf::decode(self.as_bytes()).unwrap()
    }
}

impl PartialEq for Base64Binary {
    fn eq(&self, other: &Self) -> bool {
        self.as_canonical_str() == other.as_canonical_str()
    }
}

impl Eq for Base64Binary {}

impl Hash for Base64Binary {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.as_canonical_str().hash(h)
    }
}

impl Ord for Base64Binary {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_canonical_str().cmp(other.as_canonical_str())
    }
}

impl PartialOrd for Base64Binary {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Default for Base64BinaryBuf {
    fn default() -> Self {
        unsafe { Self::new_unchecked(String::new()) }
    }
}

fn validate(s: &str) -> bool {
    check(s.bytes())
}

fn check<C: Iterator<Item = u8>>(mut chars: C) -> bool {
    enum State {
        Data,
        Padding,
    }

    let mut state = State::Data;

    loop {
        state = match state {
            State::Data => match chars.next() {
                Some(b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'+' | b'/') => State::Data,
                Some(b'=') => State::Padding,
                None => break true,
                _ => break false,
            },
            State::Padding => match chars.next() {
                Some(b'=') => State::Padding,
                None => break true,
                _ => break false,
            },
        }
    }
}
