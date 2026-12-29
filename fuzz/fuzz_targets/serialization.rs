//! Any bytes as JSON and as `postcard`, read as a value, a name and a datatype.
#![no_main]

use libfuzzer_sys::fuzz_target;
use serde::{Serialize, de::DeserializeOwned};
use std::{error::Error, fmt::Debug};
use xsd_rs::{Datatype, Value, name::QName};

/// Writes a value in both formats, and returns what reads back with the number of the bytes.
fn write<T: DeserializeOwned + Serialize>(value: &T) -> Result<([T; 2], usize), Box<dyn Error>> {
    let (json, binary) = (serde_json::to_vec(value)?, postcard::to_allocvec(value)?);
    let copies = [serde_json::from_slice(&json)?, postcard::from_bytes(&binary)?];
    Ok((copies, json.len() + binary.len()))
}

/// Reads the bytes in both formats, and asserts that what is read is written in both and reads back as one for which
/// `is_same` holds.
fn read<T: Debug + DeserializeOwned + Serialize>(bytes: &[u8], is_same: impl Fn(&T, &T) -> bool) -> Vec<T> {
    let values = [serde_json::from_slice(bytes).ok(), postcard::from_bytes(bytes).ok()];
    let values = values.into_iter().flatten().collect::<Vec<T>>();
    for value in &values {
        let written = write(value);
        let is_right = written.as_ref().is_ok_and(|(copies, length)| {
            // The longest form of a short item is its tag around a canonical text.
            copies.iter().all(|copy| is_same(copy, value)) && *length <= 64 * (bytes.len() + 1)
        });
        assert!(is_right, "{value:?} from {} bytes gives {written:?}", bytes.len());
    }
    values
}

fuzz_target!(|bytes: &[u8]| {
    for value in read::<Value>(bytes, Value::identical) {
        assert!(value.items().len() <= bytes.len());
    }
    read::<QName>(bytes, PartialEq::eq);
    read::<Datatype>(bytes, PartialEq::eq);
});
