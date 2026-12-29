//! How do I turn values into JSON without losing digits?
//!
//! JSON has numbers, booleans and strings, so some values fit as they are. Everything else becomes a string with the IRI
//! of its datatype, here in the form of JSON-LD.
//!
//! `serde_json` rounds a decimal that has more digits than an `f64`, unless you turn on its feature
//! `arbitrary_precision`. So check that the number is still the same, and write a string if it isn't. `INF`, `-INF` and
//! `NaN` have no number in JSON at all.
//!
//! A number in JSON doesn't say which datatype it had. If a program has to read the same RDF literals again, write the
//! numbers as strings too.

use serde_json::{Number, Value as Json, json};
use xsd_rs::{Datatype, Error, TypedValue, Value, numeric::Decimal};

/// Returns the number in JSON, or `None` if `serde_json` would round it.
fn exact(decimal: &Decimal) -> Option<Number> {
    let number: Number = decimal.to_string().parse().ok()?;
    let same = xsd_rs::parse::<Decimal>(&number.to_string()).is_ok_and(|back| back == *decimal);
    same.then_some(number)
}

/// Returns the value in JSON.
fn to_json(typed: &TypedValue) -> Json {
    let datatype = typed.nearest_built_in();
    let with_datatype = || json!({"@type": datatype.iri().as_str(), "@value": typed.to_string()});
    match (typed.value(), datatype) {
        (Value::Boolean(truth), _) => Json::from(*truth),
        (Value::Decimal(decimal), _) => exact(decimal).map_or_else(with_datatype, Json::from),
        (Value::Double(double), _) => Number::from_f64(double.get()).map_or_else(with_datatype, Json::from),
        (Value::String(text), Datatype::String) => Json::from(text.as_str()),
        (_, _) => with_datatype(),
    }
}

fn main() -> Result<(), Error> {
    for (datatype, text, expected) in [
        (Datatype::Boolean, "1", json!(true)),
        (Datatype::Decimal, "+0012.50", json!(12.5)),
        (Datatype::Double, "1E2", json!(100.0)),
        (Datatype::String, "red", json!("red")),
        (
            Datatype::Decimal,
            "0.1234567890123456789",
            json!({"@type": "http://www.w3.org/2001/XMLSchema#decimal", "@value": "0.1234567890123456789"}),
        ),
        (
            Datatype::Double,
            "INF",
            json!({"@type": "http://www.w3.org/2001/XMLSchema#double", "@value": "INF"}),
        ),
        (
            Datatype::Date,
            "2002-10-10",
            json!({"@type": "http://www.w3.org/2001/XMLSchema#date", "@value": "2002-10-10"}),
        ),
    ] {
        let json = to_json(&datatype.parse_typed(text)?);
        assert_eq!(json, expected);
        println!("{json}");
    }
    Ok(())
}
