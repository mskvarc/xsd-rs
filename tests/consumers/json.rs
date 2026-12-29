//! Values that go into a JSON document.

use crate::Outcome;
use serde_json::{Number, Value as Json, json};
use xsd_rs::{Datatype, TypedValue, Value};

/// A number or a boolean as such, and everything else as a text with its datatype.
fn to_json(typed: &TypedValue) -> serde_json::Result<Json> {
    match (typed.value(), typed.nearest_built_in()) {
        (Value::Boolean(truth), _) => Ok(Json::from(*truth)),
        (Value::Decimal(number), _) => serde_json::from_str::<Number>(&number.to_string()).map(Json::from),
        (Value::String(text), Datatype::String) => Ok(Json::from(text.as_str())),
        (_, datatype) => Ok(json!({
            "@value": typed.to_string(),
            "@type": datatype.iri().as_str(),
        })),
    }
}

/// Values of Rust become JSON.
pub(crate) fn typed_values_become_json() -> Outcome {
    assert_eq!(to_json(&TypedValue::from(true))?, json!(true));
    assert_eq!(to_json(&TypedValue::from(7_u8))?, json!(7));
    Ok(())
}

/// Literals of any datatype become JSON.
pub(crate) fn a_value_of_any_datatype_becomes_json() -> Outcome {
    assert_eq!(to_json(&Datatype::Decimal.parse_typed("+0012.50")?)?.to_string(), "12.5");
    assert_eq!(to_json(&Datatype::String.parse_typed("red")?)?, json!("red"));
    assert_eq!(
        to_json(&Datatype::Date.parse_typed("2002-10-10+00:00")?)?,
        json!({ "@value": "2002-10-10Z", "@type": "http://www.w3.org/2001/XMLSchema#date" })
    );
    Ok(())
}
