use crate::macros::str_newtype;

use std::{
    borrow::ToOwned,
    cmp::Ordering,
    hash::{Hash, Hasher},
};

str_newtype! {
    /// Hexadecimal string.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#hexBinary>
    pub struct HexBinary(str);

    /// Owned hexadecimal string.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#hexBinary>
    pub struct HexBinaryBuf(String);

    pub struct InvalidHexBinary;

    datatype: "hexBinary",
    as_ref: as_hex_binary,
    validate: validate,
}

impl HexBinary {
    #[inline(always)]
    fn as_canonical_str(&self) -> &str {
        self.as_str()
    }

    #[inline(always)]
    /// Decodes this lexical form into a byte sequence.
    pub fn value(&self) -> crate::HexBinaryBuf {
        crate::HexBinaryBuf::decode(self.as_bytes()).unwrap()
    }
}

impl PartialEq for HexBinary {
    fn eq(&self, other: &Self) -> bool {
        self.as_canonical_str() == other.as_canonical_str()
    }
}

impl Eq for HexBinary {}

impl Hash for HexBinary {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.as_canonical_str().hash(h)
    }
}

impl Ord for HexBinary {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_canonical_str().cmp(other.as_canonical_str())
    }
}

impl PartialOrd for HexBinary {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Default for HexBinaryBuf {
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
