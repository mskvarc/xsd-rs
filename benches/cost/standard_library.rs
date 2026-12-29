//! The bounded integers against `str::parse`, which reads the same literals.

use crate::{
    literals::{Generator, Spelling, literals, number},
    row::Row,
    section::{Column, Section},
};
use std::{fmt::Display, str::FromStr};
use xsd_rs::XsdType;

/// The value from this crate.
const PARSE: &str = "`parse`";
/// The value from the standard library.
const STANDARD: &str = "`str::parse`";

/// Both readers of `T`.
fn rows<T: XsdType + FromStr<Err: Display> + 'static>(literal: Generator) -> [Row; 2] {
    let name = T::DATATYPE.name();
    let as_sent = move || literals(name, |draw| literal(draw, Spelling::AsSent));
    [
        Row::new(PARSE, name, as_sent, |text| xsd_rs::parse::<T>(text)),
        Row::new(STANDARD, name, as_sent, |text| text.parse::<T>()),
    ]
}

/// The table of the bounded integers.
pub(crate) fn section() -> Section {
    Section {
        title: "Bounded integers against the standard library",
        input: "Datatype",
        columns: vec![Column::Cost(PARSE), Column::Cost(STANDARD), Column::Ratio(PARSE, STANDARD)],
        rows: [
            rows::<i64>(number::signed::<9_223_372_036_854_775_807>),
            rows::<i32>(number::signed::<2_147_483_647>),
            rows::<i16>(number::signed::<32_767>),
            rows::<i8>(number::signed::<127>),
            rows::<u64>(number::unsigned::<18_446_744_073_709_551_615>),
            rows::<u32>(number::unsigned::<4_294_967_295>),
            rows::<u16>(number::unsigned::<65_535>),
            rows::<u8>(number::unsigned::<255>),
        ]
        .into_iter()
        .flatten()
        .collect(),
    }
}
