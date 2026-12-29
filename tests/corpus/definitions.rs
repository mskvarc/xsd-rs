//! Whether the definitions of the vectors are possible, as far as the names and the values of their facets tell.
//!
//! A source for another language can measure the text of any literal, and one for a single library can have escapes of its own.
//! Neither is a definition of XSD, so no literal is valid or invalid because of it.

use crate::{
    collection::Collection,
    definition::{Definition, Facet},
    rulings::Rulings,
};

/// The primitive datatypes whose values have a length, and the built-in lists.
const WITH_LENGTH: [&str; 9] = [
    "string",
    "anyURI",
    "QName",
    "NOTATION",
    "hexBinary",
    "base64Binary",
    "NMTOKENS",
    "IDREFS",
    "ENTITIES",
];

/// The datatypes below each primitive datatype that has some.
const DERIVED: [(&str, &[&str]); 4] = [
    (
        "string",
        &["normalizedString", "token", "language", "NMTOKEN", "Name", "NCName", "ID", "IDREF", "ENTITY"],
    ),
    (
        "decimal",
        &[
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
        ],
    ),
    ("duration", &["yearMonthDuration", "dayTimeDuration"]),
    ("dateTime", &["dateTimeStamp"]),
];

/// The built-in datatype that a restriction starts from, or nothing for a list and a union.
fn built_in(definition: &Definition) -> Option<&str> {
    match definition {
        Definition::BuiltIn(name) => Some(name),
        Definition::Restriction { base, .. } => built_in(base),
        Definition::List(_) | Definition::Union(_) => None,
    }
}

/// The primitive datatype that a built-in one is derived from, or the datatype itself.
fn primitive(name: &str) -> &str {
    let above = DERIVED.iter().find(|(_, names)| names.contains(&name));
    above.map_or(name, |(primitive, _)| primitive)
}

/// Whether a pattern has a backslash that starts no escape of XSD 1.1 Part 2 section G.4.2.
fn has_other_escape(pattern: &str) -> bool {
    let mut characters = pattern.chars();
    while let Some(character) = characters.next() {
        if character == '\\' && !characters.next().is_some_and(|next| "nrt\\|.?*+(){}-[]^sSiIcCdDwWpP".contains(next)) {
            return true;
        }
    }
    false
}

/// What is wrong with a facet of a restriction, if its name and its value tell. The base is nothing for a list and a union.
fn fault(base: &Definition, facet: &Facet) -> Option<&'static str> {
    let datatype = built_in(base);
    let primitive = datatype.map(primitive);
    let is_number = |value: &str| !value.is_empty() && value.trim_start_matches('+').chars().all(|character| character.is_ascii_digit());
    match facet.name.as_str() {
        // Section 4.3.1.3 gives a list a length, and a union has none.
        "length" | "minLength" | "maxLength" if primitive.is_some_and(|name| !WITH_LENGTH.contains(&name)) => Some("the values have no length"),
        "length" | "minLength" | "maxLength" | "fractionDigits" if !is_number(&facet.value) => Some("no nonNegativeInteger"),
        "totalDigits" if !is_number(&facet.value) || facet.value.trim_matches('0').is_empty() => Some("no positiveInteger"),
        "totalDigits" | "fractionDigits" if primitive != Some("decimal") => Some("the values have no digits"),
        "fractionDigits" if datatype != Some("decimal") && facet.value != "0" => Some("integers have no fraction digits"),
        "minInclusive" | "minExclusive" | "maxInclusive" | "maxExclusive" if primitive.is_none_or(|name| name == "boolean" || WITH_LENGTH.contains(&name)) => {
            Some("the values have no order")
        }
        "explicitTimezone" if !["required", "prohibited", "optional"].contains(&facet.value.as_str()) => Some("none of the three values"),
        "pattern" if has_other_escape(&facet.value) => Some("no regular expression"),
        _other => None,
    }
}

/// The first fault in a definition or in one that it is made from.
fn first_fault(definition: &Definition) -> Option<&'static str> {
    match definition {
        Definition::BuiltIn(_) => None,
        Definition::Restriction { base, facets } => first_fault(base).or_else(|| facets.iter().find_map(|facet| fault(base, facet))),
        Definition::List(item) => first_fault(item),
        Definition::Union(members) => members.iter().find_map(first_fault),
    }
}

#[test]
fn a_definition_with_a_fault_is_invalid_and_has_no_literal() {
    let rulings = Rulings::load().unwrap();
    let mut faults = 0;
    for ((subject, literal), entry) in &Collection::load().unwrap().entries {
        let Some(fault) = first_fault(&subject.datatype) else { continue };
        faults += 1;
        let is_valid = rulings
            .validity(subject, literal.as_deref())
            .unwrap_or_else(|| entry.validity.contains_key(&true));
        assert!(literal.is_none() && !is_valid, "{literal:?} of {subject}, but {fault}: {:?}", entry.validity);
    }
    assert!(faults >= 10, "only {faults} definitions have a fault");
}

#[test]
fn a_name_that_depends_on_a_notation_says_which_ones_are_declared() {
    let collection = Collection::stored().unwrap();
    let mut names = 0;
    for ((subject, literal), entry) in &collection.entries {
        let is_valid_name = literal.is_some() && entry.validity.contains_key(&true) && subject.context.namespaces.is_some();
        let has_names = matches!(&subject.datatype, Definition::Restriction { facets, .. } if facets.iter().any(|facet| facet.name == "enumeration"));
        if built_in(&subject.datatype) == Some("NOTATION") && (is_valid_name || has_names) {
            names += 1;
            assert!(subject.context.notations.is_some(), "{literal:?} of {subject}");
        }
    }
    assert_eq!(names, 4);
}

#[test]
fn literals_are_tested_against_both_facets_for_digits() {
    let collection = Collection::stored().unwrap();
    for name in ["totalDigits", "fractionDigits"] {
        let mut answers = [0, 0];
        for ((subject, literal), entry) in &collection.entries {
            let has_facet = matches!(&subject.datatype, Definition::Restriction { facets, .. } if facets.iter().any(|facet| facet.name == name));
            if literal.is_some() && has_facet {
                answers[usize::from(entry.validity.contains_key(&true))] += 1;
            }
        }
        assert!(answers.iter().all(|count| *count >= 5), "{name} has {answers:?} invalid and valid literals");
    }
}
