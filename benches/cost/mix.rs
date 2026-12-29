//! The literals of a stream of measurements and records, each with a datatype that is known at run time.

use crate::{
    draw::Draw,
    literals::{COUNT, Generator, Spelling, date_time, duration, literals, number, text},
    row::Row,
    section::{Column, Section},
};
use xsd_rs::Datatype;

/// The datatypes of the mix, each with its share in percent.
const SHARES: [(Datatype, u64, Generator); 13] = [
    (Datatype::DateTime, 40, date_time::date_time),
    (Datatype::Double, 20, number::floating),
    (Datatype::Decimal, 10, number::decimal),
    (Datatype::Boolean, 5, number::boolean),
    (Datatype::Integer, 5, number::integer),
    (Datatype::String, 5, text::sentence),
    (Datatype::Int, 4, number::signed::<2_147_483_647>),
    (Datatype::AnyUri, 3, text::uri),
    (Datatype::Long, 3, number::signed::<9_223_372_036_854_775_807>),
    (Datatype::Duration, 2, duration::duration),
    (Datatype::NonNegativeInteger, 1, number::positive),
    (Datatype::Short, 1, number::signed::<32_767>),
    (Datatype::UnsignedByte, 1, number::unsigned::<255>),
];

/// The check.
const CHECK: &str = "`Datatype::validate`";
/// The value.
const PARSE: &str = "`Datatype::parse`";
/// The value and its datatype.
const PARSE_TYPED: &str = "`Datatype::parse_typed`";
/// The canonical spelling.
const CANONICALIZE: &str = "`Datatype::canonicalize`";

/// The literals in an order without a pattern.
fn mixed() -> Vec<(Datatype, &'static str)> {
    let mut mixed = Vec::new();
    for (datatype, percent, literal) in SHARES {
        let part = literals(datatype.name(), |draw| literal(draw, Spelling::AsSent));
        mixed.extend(part.into_iter().zip(0..COUNT * percent / 100).map(|(text, _)| (datatype, text)));
    }
    Draw::of("mix").shuffle(&mut mixed);
    mixed
}

/// The table of the mix.
pub(crate) fn section() -> Section {
    let input = "mix of 13 datatypes";
    Section {
        title: "A mix of datatypes",
        input: "Input",
        columns: [CHECK, PARSE, PARSE_TYPED, CANONICALIZE].map(Column::Cost).into(),
        rows: vec![
            Row::new(CHECK, input, mixed, |(datatype, text)| datatype.validate(text)),
            Row::new(PARSE, input, mixed, |(datatype, text)| datatype.parse(text)),
            Row::new(PARSE_TYPED, input, mixed, |(datatype, text)| datatype.parse_typed(text)),
            Row::new(CANONICALIZE, input, mixed, |(datatype, text)| datatype.canonicalize(text)),
        ],
    }
}
