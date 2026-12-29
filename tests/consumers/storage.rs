//! Values in a map, in a file and on a wire.

use crate::Outcome;
use std::collections::HashMap;
use xsd_rs::{Datatype, Error, Value, key::EqualityKey, numeric::Decimal, temporal::DateTimeStamp};

/// The key of a literal in the index.
fn key(datatype: Datatype, literal: &str) -> Result<Option<EqualityKey>, Error> {
    Ok(datatype.parse(literal)?.equality_key())
}

/// Two spellings of equal values lead to one entry.
pub(crate) fn equal_values_meet_in_a_map() -> Outcome {
    let mut index = HashMap::new();
    let entries = [
        (Datatype::Decimal, "1.0"),
        (Datatype::Integer, "1"),
        (Datatype::Time, "12:00:00Z"),
        (Datatype::Time, "13:00:00+01:00"),
        (Datatype::Double, "0"),
        (Datatype::Double, "-0"),
    ];
    for (datatype, literal) in entries {
        if let Some(key) = key(datatype, literal)? {
            index.entry(key).or_insert_with(Vec::new).push(literal);
        }
    }
    assert_eq!(index.len(), 3);
    assert_eq!(key(Datatype::Double, "NaN")?, None);
    Ok(())
}

/// A value reads back as it was, from a text format and from a binary one.
pub(crate) fn a_value_is_stored_with_serde() -> Outcome {
    let price: Decimal = xsd_rs::parse("12.50")?;
    assert_eq!(serde_json::to_string(&price)?, r#""12.5""#);
    assert_eq!(serde_json::from_str::<Decimal>(r#""12.50""#)?, price);

    let value = Value::from(xsd_rs::parse::<DateTimeStamp>("2025-03-01T12:00:00+02:00")?);
    assert_eq!(serde_json::to_string(&value)?, r#"{"dateTime":"2025-03-01T12:00:00+02:00"}"#);
    let bytes = postcard::to_allocvec(&value)?;
    let read: Value = postcard::from_bytes(&bytes)?;
    assert!(read.identical(&value));
    assert!(matches!(read, Value::DateTime(_)));
    Ok(())
}
