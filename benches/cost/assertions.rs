//! Assertions of different kinds.

use crate::{
    literals::{Generator, Spelling, literals, number, text},
    row::Row,
    section::{Column, Section},
};
use xsd_rs::{Datatype, SimpleType, definition::DefinitionError};

/// The value with the base type, which an assertion needs.
const BASE: &str = "base, `parse`";
/// The check of the definition.
const ASSERTION: &str = "`validate`";

/// The table of the assertions.
pub(crate) fn section() -> Result<Section, DefinitionError> {
    let integer = SimpleType::from(Datatype::Integer);
    let integers = SimpleType::list_of(Datatype::Integer)?;
    let ten: Generator = |draw, spelling| (0..10).map(|_| number::positive(draw, spelling)).collect::<Vec<_>>().join(" ");
    let assertions: [(&SimpleType, &str, Generator); 6] = [
        (&integer, "true()", number::positive),
        (&integer, "$value gt 0", number::positive),
        (&integer, "$value mod 2 = 0", |draw, _| (2 * draw.number(1, 1_000)).to_string()),
        (&integer, "$value div 3 > 1", |draw, _| draw.number(4, 1_000).to_string()),
        (&SimpleType::from(Datatype::String), "string-length($value) le 60", text::sentence),
        (&integers, "every $i in $value satisfies $i gt 0", ten),
    ];
    let mut rows = Vec::new();
    for (base, test, literal) in assertions {
        let input = format!("`{test}`");
        let texts = move || literals(test, |draw| literal(draw, Spelling::AsSent));
        let (base, defined) = (base.clone(), base.restrict().assertion(test).build()?);
        rows.push(Row::new(BASE, input.clone(), texts, move |text| base.parse(text)));
        rows.push(Row::new(ASSERTION, input, texts, move |text| defined.validate(text)));
    }
    Ok(Section {
        title: "Assertions",
        input: "Test",
        columns: vec![Column::Cost(BASE), Column::Cost(ASSERTION)],
        rows,
    })
}
