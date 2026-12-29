//! `xs:boolean`.

use std::collections::BTreeSet;
use xsd_rs::{
    Datatype,
    XsdType,
    error::ErrorKind,
    facet::{Cardinality, FacetKind, Ordered, WhiteSpace},
    literal::Lexical,
};

/// Every literal with its value (XSD 1.1 Part 2 section E.4, `booleanLexicalMap`).
const LITERALS: [(&str, bool); 4] = [("true", true), ("1", true), ("false", false), ("0", false)];

/// Asserts that a text is no literal, and at which byte.
fn assert_refused(text: &str, position: usize) {
    let error = xsd_rs::parse::<bool>(text).unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(position)), "{text:?}");
    assert_eq!(*error.simple_type(), Datatype::Boolean);
    assert_eq!(Lexical::<bool>::new(text).unwrap_err(), error);
}

#[test]
fn bool_1_the_values_are_true_and_false() {
    let values = LITERALS.map(|(literal, _)| xsd_rs::parse::<bool>(literal).unwrap());
    assert_eq!(BTreeSet::from(values), BTreeSet::from([false, true]));
    assert_eq!(<bool as XsdType>::DATATYPE, Datatype::Boolean);
}

#[test]
fn bool_2_four_texts_are_literals_and_no_other() {
    for (text, position) in [
        ("", 0),
        ("TRUE", 0),
        ("True", 0),
        ("False", 0),
        ("t", 1),
        ("yes", 0),
        ("2", 0),
        ("00", 1),
        ("01", 1),
        (" true", 0),
        ("true ", 4),
        ("+1", 0),
        ("tRUE", 1),
        ("truefalse", 4),
        ("\u{ff11}", 0),
    ] {
        assert_refused(text, position);
    }
    // Every text of up to five characters from those that the literals hold.
    let mut texts = vec![String::new()];
    let mut accepted = Vec::new();
    for _ in 0..5 {
        texts = texts
            .iter()
            .flat_map(|text| "truefals10".chars().map(move |next| format!("{text}{next}")))
            .collect();
        accepted.extend(texts.iter().filter(|text| Lexical::<bool>::new(text).is_ok()).cloned());
    }
    let accepted = accepted.into_iter().collect::<BTreeSet<_>>();
    assert!(accepted.iter().eq(["0", "1", "false", "true"]), "{accepted:?}");
}

#[test]
fn bool_3_two_literals_stand_for_each_value() {
    for (literal, value) in LITERALS {
        assert_eq!(xsd_rs::parse::<bool>(literal), Ok(value), "{literal}");
        assert_eq!(Lexical::<bool>::new(literal).unwrap().to_value(), Ok(value), "{literal}");
    }
}

#[test]
fn bool_4_a_value_is_written_as_a_word() {
    for (literal, canonical) in [("true", "true"), ("1", "true"), ("false", "false"), ("0", "false")] {
        assert_eq!(xsd_rs::parse::<bool>(literal).unwrap().to_string(), canonical, "{literal}");
        assert_eq!(Datatype::Boolean.canonicalize(literal).as_deref(), Ok(canonical), "{literal}");
    }
}

#[test]
fn bool_5_two_values_are_equal_when_they_are_identical() {
    for (first, value) in LITERALS {
        for (second, other) in LITERALS {
            let values = [first, second].map(|literal| xsd_rs::parse::<bool>(literal).unwrap());
            assert_eq!(values[0] == values[1], value == other, "{first} and {second}");
            assert_eq!(values[0].identical(&values[1]), value == other, "{first} and {second}");
        }
    }
}

#[test]
fn bool_7_whitespace_collapses_and_no_restriction_changes_that() {
    let facets = Datatype::Boolean.facets();
    assert_eq!(
        (facets.white_space(), facets.is_fixed(FacetKind::WhiteSpace)),
        (Some(WhiteSpace::Collapse), true)
    );
    for (text, position) in [("\ttrue", 0), ("1\n", 1)] {
        assert_refused(text, position);
        assert_eq!(xsd_rs::parse::<bool>(&Datatype::Boolean.normalize_white_space(text)), Ok(true));
    }
}

#[test]
fn bool_9_two_values_without_an_order() {
    let datatype = Datatype::Boolean;
    assert_eq!((datatype.ordered(), datatype.bounded()), (Some(Ordered::False), Some(false)));
    assert_eq!((datatype.cardinality(), datatype.numeric()), (Some(Cardinality::Finite), Some(false)));
}
