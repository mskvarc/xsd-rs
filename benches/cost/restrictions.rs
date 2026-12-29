//! A definition against its base type, on literals that both accept.

use crate::{
    literals::{Generator, Spelling, date_time, duration, literals, number, text},
    row::Row,
    section::{Column, Section},
};
use xsd_rs::{
    Datatype,
    SimpleType,
    definition::{DefinitionError, Restriction},
    facet::{ExplicitTimezone, WhiteSpace},
};

/// The check with the base type.
const BASE_CHECK: &str = "base, `validate`";
/// The check with the definition.
const CHECK: &str = "`validate`";
/// The value with the base type.
const BASE_PARSE: &str = "base, `parse`";
/// The value with the definition.
const PARSE: &str = "`parse`";

/// The four calls for one definition.
fn rows(name: &str, defined: &SimpleType, literal: Generator) -> [Row; 4] {
    let (base, input) = (defined.nearest_built_in(), format!("{name} on `{}`", defined.nearest_built_in().name()));
    let seed = input.clone();
    let texts = move || literals(&seed, |draw| literal(draw, Spelling::AsSent));
    let (check, parse) = (defined.clone(), defined.clone());
    [
        Row::new(BASE_CHECK, input.clone(), texts.clone(), move |text| base.validate(text)),
        Row::new(CHECK, input.clone(), texts.clone(), move |text| check.validate(text)),
        Row::new(BASE_PARSE, input.clone(), texts.clone(), move |text| base.parse(text)),
        Row::new(PARSE, input, texts, move |text| parse.parse(text)),
    ]
}

/// The table with this title.
fn table(title: &'static str, input: &'static str, rows: Vec<Row>) -> Section {
    Section {
        title,
        input,
        columns: vec![
            Column::Cost(BASE_CHECK),
            Column::Cost(CHECK),
            Column::Ratio(CHECK, BASE_CHECK),
            Column::Cost(BASE_PARSE),
            Column::Cost(PARSE),
            Column::Ratio(PARSE, BASE_PARSE),
        ],
        rows,
    }
}

/// One definition for each of the fourteen facets.
pub(crate) fn facets() -> Result<Section, DefinitionError> {
    let string = || Datatype::String.restrict();
    let integer = || Datatype::Integer.restrict();
    let sizes = ["XS", "S", "M", "L", "XL", "XXL", "3XL", "4XL", "5XL", "6XL"];
    let ten: Generator = |draw, _| text::words(draw, 10);
    let size: Generator = |draw, _| draw.pick(&["XS", "S", "M", "L", "XL", "XXL", "3XL", "4XL", "5XL", "6XL"]).to_owned();
    let plate: Generator = |draw, _| draw.text("ABCDEFGHIJKLMNOPQRSTUVWXYZ", 2) + &number::digits(draw, 5);
    let even: Generator = |draw, _| (2 * draw.number(1, 100_000)).to_string();
    let facets: [(&str, Restriction<'static>, Generator); 14] = [
        ("`length`", string().length(10), ten),
        ("`minLength`", string().min_length(1), text::sentence),
        ("`maxLength`", string().max_length(60), text::sentence),
        ("`pattern`", string().pattern("[A-Z]{2}[0-9]{5}"), plate),
        ("`enumeration` of ten", string().enumeration(sizes), size),
        ("`whiteSpace`", string().white_space(WhiteSpace::Collapse), text::sentence),
        ("`maxInclusive`", integer().max_inclusive("999999999"), number::integer),
        ("`maxExclusive`", integer().max_exclusive("1000000000"), number::integer),
        ("`minExclusive`", integer().min_exclusive("-1000000000"), number::integer),
        ("`minInclusive`", integer().min_inclusive("-999999999"), number::integer),
        ("`totalDigits`", Datatype::Decimal.restrict().total_digits(10), number::decimal),
        ("`fractionDigits`", Datatype::Decimal.restrict().fraction_digits(4), number::decimal),
        ("`assertions`", integer().assertion("$value mod 2 = 0"), even),
        (
            "`explicitTimezone`",
            Datatype::DateTime.restrict().explicit_timezone(ExplicitTimezone::Required),
            date_time::stamp,
        ),
    ];
    let mut all = Vec::new();
    for (name, restriction, literal) in facets {
        all.extend(rows(name, &restriction.build()?, literal));
    }
    Ok(table("One definition for each facet", "Facet", all))
}

/// Three bounds, the last one in a second step, because one step takes a single upper bound.
pub(crate) fn bounds() -> Result<Section, DefinitionError> {
    let definitions: [(Datatype, [&str; 3], Generator); 4] = [
        (Datatype::Integer, ["-999999999", "2000000000", "1000000000"], number::integer),
        (Datatype::Decimal, ["-1000000", "2000000", "1000000"], number::decimal),
        (
            Datatype::DateTime,
            ["1969-01-01T00:00:00Z", "2100-01-01T00:00:00Z", "2052-01-01T00:00:00Z"],
            date_time::stamp,
        ),
        (Datatype::Duration, ["-P30Y", "P40Y", "P30Y"], duration::duration),
    ];
    let mut all = Vec::new();
    for (datatype, [low, high, below], literal) in definitions {
        let two = datatype.restrict().min_inclusive(low).max_inclusive(high).build()?;
        all.extend(rows("three bounds", &two.restrict().max_exclusive(below).build()?, literal));
    }
    Ok(table("Three bounds", "Definition", all))
}
