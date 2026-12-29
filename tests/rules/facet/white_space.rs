//! `whiteSpace`.

use crate::facet::{assert_breaks, assert_refused_by, assert_valid, built, datatypes, refusal};
use xsd_rs::{
    Datatype,
    Primitive,
    SimpleType,
    definition::DefinitionErrorKind::{FacetFixed, FacetTooWide},
    facet::{FacetKind, WhiteSpace},
};

/// The three values from the least to the most restrictive.
const VALUES: [WhiteSpace; 3] = [WhiteSpace::Preserve, WhiteSpace::Replace, WhiteSpace::Collapse];

#[test]
fn wsf_1_the_facet_that_a_step_only_repeats_refuses_nothing() {
    let same = built(Datatype::String.restrict().white_space(WhiteSpace::Preserve));
    assert_valid(&same, &[" a\t", "a  b", "\n"]);
    let iri = built(Datatype::AnyUri.restrict().white_space(WhiteSpace::Collapse));
    assert_valid(&iri, &[" a", "a  b"]);
}

#[test]
fn wsf_2_a_restriction_changes_more_whitespace_and_never_less() {
    for (rank, base) in VALUES.into_iter().enumerate() {
        let base = built(Datatype::String.restrict().white_space(base));
        for (other_rank, value) in VALUES.into_iter().enumerate() {
            let restriction = base.restrict().white_space(value);
            if other_rank < rank {
                assert_breaks("whiteSpace-valid-restriction", FacetTooWide, FacetKind::WhiteSpace, restriction);
            } else {
                assert_eq!(built(restriction).facets().white_space(), Some(value));
            }
        }
    }
    assert_breaks(
        "whiteSpace-valid-restriction",
        FacetTooWide,
        FacetKind::WhiteSpace,
        Datatype::Token.restrict().white_space(WhiteSpace::Replace),
    );
}

#[test]
fn wsf_3_the_facet_collapses_wherever_no_text_is() {
    let list = SimpleType::list_of(Datatype::String).unwrap();
    let others = datatypes().filter(|datatype| datatype.primitive() != Some(Primitive::String));
    for simple_type in others.map(SimpleType::from).chain([list]) {
        assert_eq!(simple_type.facets().white_space(), Some(WhiteSpace::Collapse), "{simple_type}");
        assert!(simple_type.facets().is_fixed(FacetKind::WhiteSpace), "{simple_type}");
        assert!(simple_type.restrict().white_space(WhiteSpace::Collapse).build().is_ok(), "{simple_type}");
        for value in [WhiteSpace::Preserve, WhiteSpace::Replace] {
            assert_eq!(refusal(simple_type.restrict().white_space(value)).kind(), FacetFixed, "{simple_type}");
        }
    }
}

#[test]
fn fac_12_a_step_that_makes_the_facet_stricter_keeps_the_literals_that_stay() {
    let words = built(Datatype::String.restrict().white_space(WhiteSpace::Collapse));
    let texts = ["", "a", "a b", " a", "a ", "a  b", "a\tb", "a\n", " ", "\t", "\u{A0}a", "a\rb c", "é b"];
    for text in texts {
        assert_eq!(words.validate(text).is_ok(), Datatype::Token.validate(text).is_ok(), "{text:?}");
    }
    assert_refused_by(&words, FacetKind::WhiteSpace, &[" a", "a  b", "a\tb"]);
    let line = built(Datatype::String.restrict().white_space(WhiteSpace::Replace));
    for text in texts {
        assert_eq!(line.validate(text).is_ok(), Datatype::NormalizedString.validate(text).is_ok(), "{text:?}");
    }
    // The steps below keep what one step has dropped.
    let short = built(words.restrict().max_length(9));
    assert_refused_by(&short, FacetKind::WhiteSpace, &["a  b"]);
    assert_valid(&built(Datatype::AnyUri.restrict().max_length(10)), &[" a"]);
    // For a list and a union the item type and the member types decide.
    let list = SimpleType::list_of(&words).unwrap();
    assert!(list.validate("a  b").is_err() && list.validate(" a").is_err());
    let union = SimpleType::union_of([&words, &SimpleType::from(Datatype::Integer)]).unwrap();
    assert!(union.validate(" a").is_err());
}

#[test]
fn ws_7_a_definition_drops_what_its_own_facet_would_change() {
    let line = built(Datatype::String.restrict().white_space(WhiteSpace::Replace));
    assert_valid(&line, &["a  b", " a "]);
    assert_refused_by(&line, FacetKind::WhiteSpace, &["a\tb", "\n", "a\r"]);
    let words = built(line.restrict().white_space(WhiteSpace::Collapse));
    assert_refused_by(&words, FacetKind::WhiteSpace, &["a  b", " a", "a\tb"]);
    let text = Datatype::String.parse("a  b").unwrap();
    assert_eq!((line.contains(&text), words.contains(&text)), (Ok(true), Ok(false)));
}
