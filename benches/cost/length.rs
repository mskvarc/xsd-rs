//! The cost against the length of a literal.

use crate::{
    draw::Draw,
    literals::{binary, literals, name, number, text},
    row::Row,
    section::{Column, Section},
};
use xsd_rs::Datatype;

/// The value of a literal of 64 characters.
const SHORT: &str = "64 characters";
/// The value of a literal of 512 characters.
const LONG: &str = "512 characters";

/// Makes a literal of about this many characters.
type Scaled = fn(&mut Draw, u64) -> String;

/// The datatypes whose literals have no greatest length, each with its literals.
const DATATYPES: [(Datatype, Scaled); 10] = [
    (Datatype::String, text::words),
    (Datatype::Token, text::words),
    (Datatype::NcName, name::of_length),
    (Datatype::NmTokens, |draw, length| name::list_of(draw, length / 8)),
    (Datatype::AnyUri, |draw, length| text::address(draw, if length < 100 { 64 } else { 512 })),
    (Datatype::Decimal, |draw, length| {
        number::digits(draw, length / 2) + "." + &number::fraction(draw, length / 2 - 1)
    }),
    (Datatype::Integer, number::digits),
    (Datatype::Double, |draw, length| {
        format!("{}.{}e-7", number::digits(draw, 1), number::fraction(draw, length - 5))
    }),
    (Datatype::HexBinary, |draw, length| binary::hex_of(draw, length / 2)),
    (Datatype::Base64Binary, |draw, length| binary::base64_of(draw, length / 4 * 3)),
];

/// The table of the lengths.
pub(crate) fn section() -> Section {
    let rows = DATATYPES.into_iter().flat_map(|(datatype, literal)| {
        [(SHORT, 64), (LONG, 512)].map(|(operation, length)| {
            let texts = move || literals(datatype.name(), |draw| literal(draw, length));
            Row::new(operation, datatype.name(), texts, move |text| datatype.parse(text))
        })
    });
    Section {
        title: "Cost against length",
        input: "`Datatype::parse`",
        columns: vec![Column::Cost(SHORT), Column::Cost(LONG), Column::Ratio(LONG, SHORT)],
        rows: rows.collect(),
    }
}
