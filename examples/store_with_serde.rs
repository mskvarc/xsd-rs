//! How do I store values with serde?
//!
//! With the feature `serde`, every type that holds a value can be a field of yours, in JSON and in binary formats. A value
//! is written as its canonical text, and the text is checked when it is read.
//!
//! A `Decimal` is a string in JSON too, so that no reader rounds it. If another program sends the number `12.5` without
//! quotation marks, reading it is an error. And use `TypedValue` for a field of any built-in datatype. A `Value`
//! doesn't know whether its number was an `xs:byte` or an `xs:decimal`.

use std::error::Error;
use xsd_rs::{Datatype, TypedValue, Value, numeric::Decimal, temporal::DateTimeStamp};

/// The time of a delivery, its price, and a measurement of any datatype.
type Delivery = (DateTimeStamp, Decimal, TypedValue);

fn main() -> Result<(), Box<dyn Error>> {
    let delivery: Delivery = (
        xsd_rs::parse("2025-03-01T12:00:00+02:00")?,
        xsd_rs::parse("+012.50")?,
        Datatype::Byte.parse_typed("7")?,
    );
    let json = serde_json::to_string(&delivery)?;
    assert_eq!(
        json,
        r#"["2025-03-01T12:00:00+02:00","12.5",["http://www.w3.org/2001/XMLSchema#byte",{"decimal":"7"}]]"#
    );
    println!("{json}");

    let (_, price, measurement): Delivery = serde_json::from_str(&json)?;
    assert_eq!(price, delivery.1);
    assert_eq!(measurement.nearest_built_in(), Datatype::Byte);

    // A binary format has the same texts.
    let bytes = postcard::to_allocvec(&delivery)?;
    assert_eq!(postcard::from_bytes::<Delivery>(&bytes)?.1, delivery.1);

    // A `Value` alone keeps the number and not the datatype.
    let value = serde_json::to_string(measurement.value())?;
    assert_eq!(value, r#"{"decimal":"7"}"#);
    assert_eq!(serde_json::from_str::<Value>(&value)?, Value::from(7));

    // The first text has no offset, and the second is a number and not a string.
    assert!(serde_json::from_str::<DateTimeStamp>(r#""2025-03-01T12:00:00""#).is_err());
    assert!(serde_json::from_str::<Decimal>("12.5").is_err());
    Ok(())
}
