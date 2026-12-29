//! A text that a format gives as bytes.

use core::str;
use serde::de::{self, Expected, Unexpected};

/// The text of the bytes. Bytes that are no UTF-8 are refused with what the reader `expected`.
pub(super) fn from_bytes<'a, E: de::Error>(bytes: &'a [u8], expected: &impl Expected) -> Result<&'a str, E> {
    str::from_utf8(bytes).map_err(|_| E::invalid_value(Unexpected::Bytes(bytes), expected))
}
