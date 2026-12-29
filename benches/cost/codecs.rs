//! The two binary codecs in both directions.

use crate::{
    draw::Draw,
    literals::{binary, literals},
    row::Row,
    section::{Column, Section},
};
use xsd_rs::{
    Error,
    XsdType,
    binary::{Base64Binary, HexBinary},
    literal::Lexical,
};

/// The check of a literal.
const CHECK: &str = "`Lexical::new`";
/// From a literal to octets.
const PARSE: &str = "`parse`";
/// From octets to a literal.
const WRITE: &str = "`to_string`";

/// Both directions for 24, 384 and 6,144 octets.
fn rows<T: XsdType + 'static>(literal: fn(&mut Draw, u64) -> String) -> impl Iterator<Item = Row> {
    [24, 384, 6_144].into_iter().flat_map(move |octets| {
        let input = format!("`{}`, {octets} octets", T::DATATYPE.name());
        let name = input.clone();
        let texts = move || literals(&name, |draw| literal(draw, octets));
        let values = texts.clone();
        [
            Row::new(CHECK, input.clone(), texts.clone(), |text| Lexical::<T>::new(text)),
            Row::new(PARSE, input.clone(), texts, |text| xsd_rs::parse::<T>(text)),
            Row::new(
                WRITE,
                input,
                move || values().into_iter().filter_map(|text| xsd_rs::parse::<T>(text).ok()).collect(),
                |value| Ok::<String, Error>(value.to_string()),
            ),
        ]
    })
}

/// The table of the codecs.
pub(crate) fn section() -> Section {
    Section {
        title: "The binary codecs",
        input: "Input",
        columns: [CHECK, PARSE, WRITE].map(Column::Cost).into(),
        rows: rows::<HexBinary>(binary::hex_of).chain(rows::<Base64Binary>(binary::base64_of)).collect(),
    }
}
