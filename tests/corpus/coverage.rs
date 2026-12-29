//! Whether every datatype has enough literals from enough sources.

use crate::{collection::Collection, importer::corpus, rulings::Rulings};
use std::collections::BTreeSet;

/// The built-in datatypes apart from the two special ones.
const DATATYPES: [&str; 47] = [
    "string",
    "boolean",
    "decimal",
    "float",
    "double",
    "duration",
    "dateTime",
    "time",
    "date",
    "gYearMonth",
    "gYear",
    "gMonthDay",
    "gDay",
    "gMonth",
    "hexBinary",
    "base64Binary",
    "anyURI",
    "QName",
    "NOTATION",
    "normalizedString",
    "token",
    "language",
    "NMTOKEN",
    "NMTOKENS",
    "Name",
    "NCName",
    "ID",
    "IDREF",
    "IDREFS",
    "ENTITY",
    "ENTITIES",
    "integer",
    "nonPositiveInteger",
    "negativeInteger",
    "long",
    "int",
    "short",
    "byte",
    "nonNegativeInteger",
    "unsignedLong",
    "unsignedInt",
    "unsignedShort",
    "unsignedByte",
    "positiveInteger",
    "yearMonthDuration",
    "dayTimeDuration",
    "dateTimeStamp",
];

/// The datatypes that only two of the stored sources test. The W3C schema suite is the third source for both.
const TWO_SOURCES: [&str; 2] = ["IDREFS", "NOTATION"];

#[test]
fn cor_9_every_datatype_has_200_valid_and_200_invalid_literals_from_three_sources() {
    let rulings = Rulings::load().unwrap();
    let mut faults = Vec::new();
    // The numbers have to hold for what is in the repository, with or without the other sources.
    let collection = Collection::stored().unwrap();
    for datatype in DATATYPES {
        let (mut valid, mut invalid, mut sources) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        for (subject, literal, entry) in collection.literals_of(datatype) {
            let is_valid = rulings.validity(subject, Some(literal)).unwrap_or_else(|| entry.validity.contains_key(&true));
            if is_valid {
                valid.insert(literal)
            } else {
                invalid.insert(literal)
            };
            sources.extend(
                entry
                    .tests()
                    .filter_map(|test| test.split_once(": "))
                    .map(|(source, _)| source)
                    .filter(|source| *source != "xsd-rs"),
            );
        }
        let least_valid = if datatype == "boolean" { 4 } else { 200 };
        let least_sources = if TWO_SOURCES.contains(&datatype) { 2 } else { 3 };
        if valid.len() < least_valid || invalid.len() < 200 || sources.len() < least_sources {
            faults.push(format!("{datatype}: {} valid, {} invalid, sources {sources:?}", valid.len(), invalid.len()));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn the_sources_outside_the_repository_add_literals() {
    if corpus().is_none() {
        println!("XSD_CORPUS is not set, so only the stored vectors are there");
        return;
    }
    let (stored, all) = (Collection::stored().unwrap(), Collection::load().unwrap());
    for (datatype, least) in [("double", 100_000), ("float", 10_000), ("decimal", 1_000), ("language", 9_000), ("Name", 400)] {
        let added = all.literals_of(datatype).count() - stored.literals_of(datatype).count();
        assert!(added >= least, "{datatype} gains {added} literals and not {least}");
    }
}
