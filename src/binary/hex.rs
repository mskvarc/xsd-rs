//! `xs:hexBinary`.

use crate::{
    binary::octets::{BLOCK, octets, write_text},
    canonical_text::debug_as_text,
    kernel::{
        byte_class::ByteClass,
        class_run::{class_run, is_run},
        hex::{self, HexDigits},
    },
    scan::fault::{Expected, Fault},
    xsd_type::{read_from_str, total_cmp},
};
use alloc::vec::Vec;
use core::fmt;

/// A value of `xs:hexBinary`, a sequence of octets (XSD 1.1 Part 2 section 3.3.15).
///
/// A literal may use upper or lower case digits. The canonical representation uses upper case.
///
/// ```
/// use xsd_rs::binary::HexBinary;
///
/// let digest: HexBinary = xsd_rs::parse("0fb7")?;
/// assert_eq!(digest[..], [0x0F, 0xB7]);
/// assert_eq!(HexBinary::from([0x0F, 0xB7]).to_string(), "0FB7");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[doc(alias = "bytes")]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct HexBinary(Vec<u8>);

/// The hexadecimal digits of the canonical representation.
struct UpperCaseHexDigits;

impl ByteClass for UpperCaseHexDigits {
    const RANGES: &'static [(u8, u8)] = &[(b'0', b'9'), (b'A', b'F')];
}

/// Checks a literal, two hexadecimal digits for each octet (productions 24 to 26).
fn check(literal: &str) -> Result<(), Fault> {
    if literal.len().is_multiple_of(2) && is_run::<HexDigits>(literal.as_bytes()) {
        Ok(())
    } else {
        Err(fault(literal))
    }
}

/// The octets of a literal (`hexBinaryMap` in section E.4.1), which the codec checks while it reads them.
fn octets_of(literal: &str) -> Result<Vec<u8>, Fault> {
    hex::decode(literal.as_bytes()).ok_or_else(|| fault(literal))
}

/// Whether the text is a literal without digits of lower case.
fn is_canonical(text: &str) -> bool {
    text.len().is_multiple_of(2) && is_run::<UpperCaseHexDigits>(text.as_bytes())
}

/// The fault of a text that is not a literal. It is at the end when a second digit is missing there.
#[cold]
fn fault(text: &str) -> Fault {
    Fault {
        position: class_run::<HexDigits>(text.as_bytes()),
        reason: Expected::HexDigit,
    }
    .within(text)
}

octets! {
    HexBinary, check, octets_of, is_canonical, hex::append;
}

read_from_str!(HexBinary);
debug_as_text!(HexBinary);

total_cmp! {
    binary::HexBinary: "FF", "0A";
}

/// Writes the canonical representation, with upper case digits. A width and a fill apply, and a precision has no
/// effect.
impl fmt::Display for HexBinary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_text(self, f, BLOCK / 2, hex::encode)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        binary::hex::check,
        scan::fault::{Expected, Fault},
    };

    #[test]
    fn a_fault_is_at_the_first_digit_that_is_missing() {
        assert_eq!((check(""), check("0fB7")), (Ok(()), Ok(())));
        for (literal, position) in [("0", 1), ("0FB", 3), ("0x0F", 1), ("0F B7", 2), ("GG", 0), ("0Fg", 2), ("é0", 0)] {
            let reason = Expected::HexDigit;
            assert_eq!(check(literal), Err(Fault { position, reason }), "{literal:?}");
        }
    }
}
