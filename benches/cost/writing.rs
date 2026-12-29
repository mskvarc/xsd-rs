//! The text of a value, and the texts of its keys.

use crate::{
    literals::{Generator, Spelling, date_time, duration, literals, name, number, text},
    row::Row,
    section::{Column, Section},
};
use xsd_rs::{
    Error,
    Value,
    XsdType,
    key::{EqualityKey, IdentityKey},
    name::{IdRefs, NmTokens},
    numeric::{Decimal, Double},
    temporal::{DateTime, DayTimeDuration, Duration, YearMonthDuration},
    text::XmlString,
};

/// The canonical representation.
const WRITE: &str = "`to_string`";
/// The key that identical values share.
const IDENTITY: &str = "`Value::identity_key`";
/// The key that equal values share.
const EQUALITY: &str = "`Value::equality_key`";

/// The values of `T` for these literals. A literal without a value would be missing, and a table asks for all of them.
fn values<T: XsdType, V>(literal: Generator, as_value: fn(T) -> V) -> Vec<V> {
    let texts = literals(T::DATATYPE.name(), |draw| literal(draw, Spelling::AsSent));
    texts.into_iter().filter_map(|text| xsd_rs::parse::<T>(text).ok()).map(as_value).collect()
}

/// The writing of a value of `T`.
fn writer<T: XsdType + 'static>(literal: Generator) -> Row {
    let make = move || values::<T, T>(literal, |value| value);
    Row::new(WRITE, T::DATATYPE.name(), make, |value| Ok::<String, Error>(value.to_string()))
}

/// Both keys of a value of `T`.
fn keys<T: XsdType + 'static>(literal: Generator) -> [Row; 2] {
    let make = move || values::<T, Value>(literal, T::into);
    [
        Row::new(IDENTITY, T::DATATYPE.name(), make, |value| Ok::<IdentityKey, Error>(value.identity_key())),
        Row::new(EQUALITY, T::DATATYPE.name(), make, |value| {
            Ok::<Option<EqualityKey>, Error>(value.equality_key())
        }),
    ]
}

/// The table of the lists and the durations, whose texts are written in parts.
pub(crate) fn texts() -> Section {
    Section {
        title: "Writing lists and durations",
        input: "Datatype",
        columns: vec![Column::Cost(WRITE)],
        rows: vec![
            writer::<IdRefs>(name::list),
            writer::<NmTokens>(name::list),
            writer::<Duration>(duration::duration),
            writer::<YearMonthDuration>(duration::year_month),
            writer::<DayTimeDuration>(duration::day_time),
        ],
    }
}

/// The table of the keys.
pub(crate) fn of_keys() -> Section {
    Section {
        title: "Keys",
        input: "Datatype",
        columns: [IDENTITY, EQUALITY].map(Column::Cost).into(),
        rows: [
            keys::<XmlString>(text::sentence),
            keys::<Decimal>(number::decimal),
            keys::<Double>(number::floating),
            keys::<DateTime>(date_time::date_time),
            keys::<Duration>(duration::duration),
            keys::<NmTokens>(name::list),
        ]
        .into_iter()
        .flatten()
        .collect(),
    }
}
