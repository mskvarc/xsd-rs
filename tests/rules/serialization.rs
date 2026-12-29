//! How every type looks through serde, in a text format and in a binary one.

mod literal;
mod qualified_name;
mod typed;
mod value;

use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;

/// Asserts that a value is written as this JSON and as these bytes of `postcard`, and that both read back as one for which
/// `is_same` holds.
fn assert_forms<T: Debug + DeserializeOwned + Serialize>(value: &T, json: &str, bytes: &[u8], is_same: impl Fn(&T, &T) -> bool) {
    assert_eq!(serde_json::to_string(value).unwrap(), json);
    assert_eq!(postcard::to_allocvec(value).unwrap(), bytes, "{json}");
    let read = [serde_json::from_str(json).unwrap(), postcard::from_bytes(bytes).unwrap()];
    for read in read {
        assert!(is_same(&read, value), "{json} reads back as {read:?}");
    }
}

/// A text as `postcard` writes one of fewer than 128 bytes, the length and the text.
fn short_text(text: &str) -> Vec<u8> {
    let length = u8::try_from(text.len()).ok().filter(u8::is_ascii).unwrap();
    [&[length], text.as_bytes()].concat()
}

/// The message of the refusal of a JSON text as a `T`.
fn json_refusal<T: Debug + DeserializeOwned>(json: &str) -> String {
    serde_json::from_str::<T>(json).unwrap_err().to_string()
}
