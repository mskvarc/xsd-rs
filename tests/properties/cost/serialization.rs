//! The way into a format of serde and back.

use crate::cost::{assert_linear, digits};
use serde::{Serialize, de::DeserializeOwned};
use xsd_rs::{List, Value, binary::HexBinary, name::Entities, numeric::Decimal, text::XmlString};

/// Asserts the cost of writing a value in both formats and of reading it back.
fn assert_stored<T: DeserializeOwned + Serialize>(name: &str, value: impl Fn(usize) -> T) {
    let prepare = |length| {
        let value = value(length);
        let (json, bytes) = (serde_json::to_string(&value).unwrap(), postcard::to_allocvec(&value).unwrap());
        (value, json, bytes)
    };
    assert_linear(
        &format!("storing {name}"),
        |(value, json, bytes): &(T, String, Vec<u8>)| {
            assert_eq!(serde_json::to_string(value).unwrap().len(), json.len());
            assert_eq!(postcard::to_allocvec(value).unwrap().len(), bytes.len());
        },
        prepare,
    );
    assert_linear(
        &format!("reading {name}"),
        |(_, json, bytes): &(T, String, Vec<u8>)| {
            assert!(serde_json::from_str::<T>(json).is_ok() && postcard::from_bytes::<T>(bytes).is_ok());
        },
        prepare,
    );
}

#[test]
fn storing_a_value_is_linear() {
    assert_stored("a decimal", |length| xsd_rs::parse::<Decimal>(&digits(length)).unwrap());
    assert_stored("a string", |length| xsd_rs::parse::<XmlString>(&"\"a".repeat(length / 2)).unwrap());
    assert_stored("octets", |length| xsd_rs::parse::<HexBinary>(&digits(length)).unwrap());
    assert_stored("entities", |length| {
        let entities = serde_json::from_str::<Entities>(&format!("\"a{}\"", " a".repeat(length / 2)));
        entities.unwrap()
    });
    assert_stored("a list", |length| Value::from((0..length / 8).map(|_| Value::from(true)).collect::<List>()));
}
