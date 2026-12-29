//! A broker that reads literals from the network, checks them and stores them.

use crate::Outcome;
use bigdecimal::BigDecimal;
use iri_rs::Iri;
use std::collections::BTreeMap;
use xsd_rs::{Datatype, Error, Value, error::ErrorKind, numeric::Decimal};

/// The datatypes of a time value.
const TIME_VALUES: [Iri<&'static str>; 3] = [Datatype::DateTime.iri(), Datatype::Date.iri(), Datatype::Time.iri()];

/// Why a literal is refused, with the IRI of the datatype.
#[derive(Debug, PartialEq)]
struct Refused {
    /// The datatype that the request names.
    datatype: Iri<&'static str>,
}

/// The IRIs of the datatypes are constants and stand in an error.
pub(crate) fn a_table_of_datatype_iris_is_a_constant() -> Outcome {
    for (iri, name) in TIME_VALUES.iter().zip(["dateTime", "date", "time"]) {
        let written: Iri = format!("http://www.w3.org/2001/XMLSchema#{name}").parse()?;
        assert_eq!(*iri, written);
    }
    let refused = Refused {
        datatype: Datatype::Date.iri(),
    };
    assert!(TIME_VALUES.contains(&refused.datatype));
    Ok(())
}

/// An IRI is looked up as it comes, owned, borrowed or as a text.
pub(crate) fn a_datatype_iri_of_any_storage_is_recognised() -> Outcome {
    let owned: Iri = "http://www.w3.org/2001/XMLSchema#date".parse()?;
    let borrowed: Iri<&str> = owned.as_borrowed();
    assert_eq!(Datatype::from_iri(&owned), Some(Datatype::Date));
    assert_eq!(Datatype::from_iri(borrowed), Some(Datatype::Date));
    assert_eq!(Datatype::from_iri(owned.as_str()), Some(Datatype::Date));
    assert_eq!(Datatype::from_iri(owned.into_inner()), Some(Datatype::Date));
    Ok(())
}

/// A text is checked without its value, even when the value is beyond the crate.
pub(crate) fn a_literal_is_checked_without_its_value() -> Outcome {
    let far = "3000000000-01-01T00:00:00Z";
    Datatype::DateTime.validate(far)?;
    let kind = Datatype::DateTime.parse(far).map_err(|error| error.kind());
    assert_eq!(kind, Err(ErrorKind::Unsupported));
    assert!(Datatype::DateTime.validate("soon").is_err());
    Ok(())
}

/// Whether a number of a JSON document belongs to the datatype.
fn admits(datatype: Datatype, number: &BigDecimal) -> Result<bool, Error> {
    if matches!(datatype, Datatype::Float | Datatype::Double) {
        return Ok(datatype.validate(&number.to_string()).is_ok());
    }
    datatype.contains(&Value::from(Decimal::try_from(number)?))
}

/// A JSON number is held to the range of a datatype.
pub(crate) fn a_json_number_is_checked_against_a_datatype() -> Outcome {
    let number = |text: &str| text.parse::<BigDecimal>().map_err(|error| error.to_string());
    assert!(admits(Datatype::Integer, &number("4.2e1")?)?);
    assert!(!admits(Datatype::Integer, &number("1.5")?)?);
    assert!(!admits(Datatype::Byte, &number("128")?)?);
    assert!(admits(Datatype::Double, &number("1.5")?)?);
    assert!(!admits(Datatype::Date, &number("1")?)?);

    // The text of a number keeps its exponent. In the plain notation this one is 4 GB long.
    assert!(admits(Datatype::Double, &number("1e4000000000")?)?);
    let huge = admits(Datatype::Decimal, &number("1e4000000000")?).map_err(|error| error.kind());
    assert_eq!(huge, Err(ErrorKind::Unsupported));
    Ok(())
}

/// A column of the database.
#[derive(Debug, PartialEq)]
enum Column {
    /// A number.
    Numeric(BigDecimal),
    /// A boolean.
    Boolean(bool),
    /// The canonical text of every other value.
    Text(String),
}

/// The column that a value goes into.
fn column(value: Value) -> Column {
    if let Value::Decimal(number) = value {
        Column::Numeric(number.into())
    } else if let Value::Boolean(truth) = value {
        Column::Boolean(truth)
    } else {
        Column::Text(value.to_string())
    }
}

/// Each kind of value goes into its own column.
pub(crate) fn a_value_is_stored_by_its_kind() -> Outcome {
    assert_eq!(column(Datatype::Integer.parse("+12")?), Column::Numeric(BigDecimal::from(12)));
    assert_eq!(column(Datatype::Boolean.parse("1")?), Column::Boolean(true));
    assert_eq!(column(Datatype::Date.parse("2002-10-10-00:00")?), Column::Text("2002-10-10Z".to_owned()));
    Ok(())
}

/// An index over the text of the keys finds a value in another spelling, and values keep their order.
pub(crate) fn an_index_finds_equal_values() -> Outcome {
    let noon = Datatype::DateTime.parse("2025-03-01T12:00:00Z")?;
    let same = Datatype::DateTime.parse("2025-03-01T14:00:00+02:00")?;
    let later = Datatype::DateTime.parse("2025-03-01T13:00:00Z")?;
    assert!(noon == same && noon < later);

    let mut index = BTreeMap::new();
    index.extend(noon.equality_key().map(|key| (String::from(key), "reading 1")));
    let found = same.equality_key().and_then(|key| index.get(key.as_str()).copied());
    assert_eq!(found, Some("reading 1"));
    Ok(())
}
