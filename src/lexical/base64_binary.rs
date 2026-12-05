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

/// XSD 1.1 `base64Binary`: groups of four base64 characters, the last one
/// possibly padded, with single spaces allowed between characters.
///
/// ```abnf
/// base64Binary = [*B64quad B64final]
/// B64quad      = B64 B64 B64 B64
/// B64final     = B64finalquad / Padded16 / Padded8
/// B64finalquad = B64 B64 B64 B64char
/// Padded16     = B64 B64 B16 "="
/// Padded8      = B64 B8 "=" [SP] "="
/// B64          = B64char [SP]
/// B16          = B16char [SP]
/// B8           = B8char [SP]
/// B64char      = ALPHA / DIGIT / "+" / "/"
/// B16char      = "A" / "E" / "I" / "M" / "Q" / "U" / "Y" / "c" / "g" / "k" / "o" / "s" / "w" / "0" / "4" / "8"
/// B8char       = "A" / "Q" / "g" / "w"
/// ```
fn validate(s: &str) -> bool {
    if s.starts_with(' ') || s.ends_with(' ') || s.contains("  ") {
        return false;
    }

    let chars = || s.bytes().filter(|&b| b != b' ');
    let len = chars().count();
    let padding = chars().rev().take_while(|&b| b == b'=').count();
    if !len.is_multiple_of(4) || padding > 2 {
        return false;
    }

    chars().take(len - padding).enumerate().all(|(i, b)| {
        let last = i + 1 == len - padding;
        (b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/'))
            // The bits of the last character past the encoded bytes are zero.
            && match padding {
                1 if last => b"AEIMQUYcgkosw048".contains(&b),
                2 if last => b"AQgw".contains(&b),
                _ => true,
            }
    })
}
