use std::{
    borrow::Borrow,
    fmt,
    ops::{Deref, DerefMut},
    str::FromStr,
};

use crate::{
    Datatype,
    ParseXsd,
    XsdValue,
    lexical::{self, LexicalFormOf},
};

const CHARS: [char; 16] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F'];

#[derive(Debug, thiserror::Error)]
#[error("invalid hexadecimal")]
/// Error raised when a string is not a valid `xsd:hexBinary` lexical form.
pub struct InvalidHex;

#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
/// Owned value space of the `xsd:hexBinary` datatype: an arbitrary byte
/// sequence.
pub struct HexBinaryBuf(Vec<u8>);

impl HexBinaryBuf {
    /// Creates an empty byte sequence.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a byte sequence from owned bytes.
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// Decodes a hexadecimal string into a byte sequence.
    ///
    /// Returns [`InvalidHex`] if `input` is not valid hexadecimal.
    pub fn decode(input: impl AsRef<[u8]>) -> Result<Self, InvalidHex> {
        let input = input.as_ref();
        if input.len() % 2 != 0 {
            return Err(InvalidHex);
        }
        let mut bytes = vec![0u8; input.len() / 2];
        faster_hex::hex_decode(input, &mut bytes).map_err(|_| InvalidHex)?;
        Ok(Self(bytes))
    }

    /// Consumes this value, returning the underlying bytes.
    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }

    /// Returns the underlying bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Borrows this value as a [`HexBinary`].
    pub fn as_hex_binary(&self) -> &HexBinary {
        HexBinary::new(&self.0)
    }

    /// Mutably borrows this value as a [`HexBinary`].
    pub fn as_hex_binary_mut(&mut self) -> &mut HexBinary {
        HexBinary::new_mut(&mut self.0)
    }
}

impl fmt::Display for HexBinaryBuf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_hex_binary().fmt(f)
    }
}

impl From<Vec<u8>> for HexBinaryBuf {
    fn from(value: Vec<u8>) -> Self {
        HexBinaryBuf::from_bytes(value)
    }
}

impl FromStr for HexBinaryBuf {
    type Err = InvalidHex;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::decode(s)
    }
}

impl AsRef<[u8]> for HexBinaryBuf {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl AsRef<HexBinary> for HexBinaryBuf {
    fn as_ref(&self) -> &HexBinary {
        self.as_hex_binary()
    }
}

impl Borrow<HexBinary> for HexBinaryBuf {
    fn borrow(&self) -> &HexBinary {
        self.as_hex_binary()
    }
}

impl Deref for HexBinaryBuf {
    type Target = HexBinary;

    fn deref(&self) -> &Self::Target {
        self.as_hex_binary()
    }
}

impl DerefMut for HexBinaryBuf {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.as_hex_binary_mut()
    }
}

impl XsdValue for HexBinaryBuf {
    fn datatype(&self) -> Datatype {
        Datatype::HexBinary
    }
}

impl ParseXsd for HexBinaryBuf {
    type LexicalForm = lexical::HexBinary;
}

impl LexicalFormOf<HexBinaryBuf> for lexical::HexBinary {
    type ValueError = std::convert::Infallible;

    fn try_as_value(&self) -> Result<HexBinaryBuf, Self::ValueError> {
        Ok(self.value())
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
/// Borrowed value space of the `xsd:hexBinary` datatype.
pub struct HexBinary([u8]);

impl HexBinary {
    /// Borrows a byte slice as an `xsd:hexBinary` value.
    pub fn new(bytes: &[u8]) -> &Self {
        unsafe { std::mem::transmute(bytes) }
    }

    /// Mutably borrows a byte slice as an `xsd:hexBinary` value.
    pub fn new_mut(bytes: &mut [u8]) -> &mut Self {
        unsafe { std::mem::transmute(bytes) }
    }

    /// Returns an iterator over the hexadecimal digits of the lexical form.
    pub fn chars(&self) -> Chars<'_> {
        Chars {
            pending: None,
            bytes: self.0.iter(),
        }
    }

    /// Returns the underlying bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl<'a> From<&'a [u8]> for &'a HexBinary {
    fn from(value: &'a [u8]) -> Self {
        HexBinary::new(value)
    }
}

impl<'a> From<&'a mut [u8]> for &'a HexBinary {
    fn from(value: &'a mut [u8]) -> Self {
        HexBinary::new(value)
    }
}

impl<'a> From<&'a mut [u8]> for &'a mut HexBinary {
    fn from(value: &'a mut [u8]) -> Self {
        HexBinary::new_mut(value)
    }
}

impl fmt::Display for HexBinary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&faster_hex::hex_string_upper(&self.0))
    }
}

impl ToOwned for HexBinary {
    type Owned = HexBinaryBuf;

    fn to_owned(&self) -> Self::Owned {
        HexBinaryBuf::from_bytes(self.as_bytes().to_vec())
    }
}

impl XsdValue for HexBinary {
    fn datatype(&self) -> Datatype {
        Datatype::HexBinary
    }
}

/// Iterator over the hexadecimal digits of a [`HexBinary`] value.
pub struct Chars<'a> {
    pending: Option<char>,
    bytes: std::slice::Iter<'a, u8>,
}

impl<'a> Iterator for Chars<'a> {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        self.pending.take().or_else(|| {
            self.bytes.next().map(|v| {
                let a = v >> 4;
                let b = v & 0x0f;

                self.pending = Some(CHARS[b as usize]);
                CHARS[a as usize]
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TESTS: [(&[u8], &str); 9] = [
        (b"M", "4D"),
        (b"Ma", "4D61"),
        (b"Man", "4D616E"),
        (b"light w", "6C696768742077"),
        (b"light wo", "6C6967687420776F"),
        (b"light wor", "6C6967687420776F72"),
        (b"light work", "6C6967687420776F726B"),
        (b"light work.", "6C6967687420776F726B2E"),
        (b"Many hands make light work.", "4D616E792068616E6473206D616B65206C6967687420776F726B2E"),
    ];

    #[test]
    fn encoding() {
        for (input, expected) in TESTS {
            let output = HexBinary::new(input).to_string();
            assert_eq!(output, expected)
        }
    }

    #[test]
    fn decoding() {
        for (expected, input) in TESTS {
            let output = HexBinaryBuf::decode(input).unwrap();
            assert_eq!(output.as_bytes(), expected)
        }
    }
}
