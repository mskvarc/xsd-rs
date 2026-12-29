//! Unions that a caller defines.

#[cfg(feature = "patterns")]
use crate::facet::{assert_refused_by, assert_valid, refusal};
use crate::{
    definition::{list_of, union_of},
    facet::built,
};
#[cfg(feature = "patterns")]
use xsd_rs::facet::{FacetKind, Variety, WhiteSpace};
use xsd_rs::{Datatype, SimpleType, definition::DefinitionErrorKind, error::ErrorKind};

#[test]
fn uni_1_every_datatype_but_a_special_one_is_a_member_type() {
    let parts = [
        SimpleType::from(Datatype::Date),
        Datatype::NmTokens.into(),
        list_of(Datatype::Date),
        union_of([Datatype::Time]),
        built(Datatype::Date.restrict().max_inclusive("2002-10-10")),
    ];
    assert_eq!(union_of(&parts).member_types(), parts);
    for special in [Datatype::AnySimpleType, Datatype::AnyAtomicType] {
        let error = SimpleType::union_of([Datatype::Date, Datatype::Time, special]).unwrap_err();
        assert_eq!((error.kind(), error.index()), (DefinitionErrorKind::MemberType, Some(2)));
        assert_eq!((error.code(), error.is_violation()), (Some("cos-st-restricts"), true));
        assert_eq!(
            error.to_string(),
            format!("member type 3, {special}, is refused, because xs:anySimpleType and xs:anyAtomicType are no member types")
        );
    }
    let empty = union_of::<Datatype>([]);
    assert_eq!(empty.member_types().len(), 0);
    for text in ["", "a", "1"] {
        assert_eq!(empty.validate(text).unwrap_err().kind(), ErrorKind::Lexical);
    }
}

#[test]
fn uni_2_no_union_is_a_member_of_itself() {
    // A definition is complete when it is made, so its member types can only be older ones.
    let first = union_of([Datatype::Date]);
    let second = union_of([&first]);
    let mut open = vec![second.clone()];
    while let Some(simple_type) = open.pop() {
        for member_type in simple_type.member_types() {
            assert_ne!(*member_type, second);
            open.push(member_type.clone());
        }
    }
}

#[cfg(feature = "patterns")]
#[test]
fn uni_4_the_first_member_type_that_has_a_value_writes_it() {
    let german = built(Datatype::Token.restrict().pattern("[0-9]{5}"));
    let dutch = built(Datatype::Token.restrict().pattern("[0-9]{4} [A-Z]{2}"));
    let postcode = union_of([&german, &dutch]);
    assert_eq!(postcode.canonicalize("1234 AB").as_deref(), Ok("1234 AB"));
    let span = union_of([Datatype::YearMonthDuration, Datatype::Duration]);
    assert_eq!(span.canonicalize("PT0S").as_deref(), Ok("P0M"));
    assert_eq!(*span.assess("PT0S").unwrap().member_type(), Datatype::Duration);
    // A pattern keeps the first member type from telling whether it has the number.
    let price = built(Datatype::Decimal.restrict().pattern(r"[0-9]+\.[0-9]{2}"));
    let price_or_number = union_of([price.clone(), Datatype::Decimal.into()]);
    let error = price_or_number.canonicalize("12.5").unwrap_err();
    assert_eq!((error.kind(), error.simple_type()), (ErrorKind::NoCanonicalForm, &price));
    let number_or_price = union_of([Datatype::Decimal.into(), price]);
    assert_eq!(number_or_price.canonicalize("12.50").as_deref(), Ok("12.5"));
    // The text of a value can read back as another one, and it is a literal in any case.
    let text_or_number = union_of([built(Datatype::Token.restrict().pattern("[0-9]")), Datatype::Integer.into()]);
    let canonical = text_or_number.canonicalize("+1").unwrap();
    assert_eq!(canonical, "1");
    assert_ne!(text_or_number.parse(&canonical).unwrap(), text_or_number.parse("+1").unwrap());
}

#[cfg(feature = "patterns")]
#[test]
fn uni_5_a_union_has_no_facet_and_a_restriction_keeps_its_member_types() {
    let union = union_of([Datatype::Date, Datatype::Integer]);
    assert_eq!(union.base_type(), Some(SimpleType::from(Datatype::AnySimpleType)));
    assert_eq!((union.variety(), union.facets().white_space()), (Some(Variety::Union), None));
    assert!(!FacetKind::all().into_iter().any(|facet| union.facets().is_fixed(facet)));
    assert_eq!(format!("{:?}", union.facets()), "Facets");
    let restricted = built(union.restrict().pattern("[0-9]*"));
    assert_eq!(restricted.base_type(), Some(union.clone()));
    assert_eq!((restricted.variety(), restricted.member_types()), (Some(Variety::Union), union.member_types()));
}

#[cfg(feature = "patterns")]
#[test]
fn uni_6_a_union_takes_a_pattern_and_an_enumeration() {
    let union = union_of([Datatype::Integer, Datatype::Date]);
    let narrow = built(union.restrict().pattern("[^+]*").enumeration(["7", "2002-10-10"]));
    assert_valid(&narrow, &["7", "007", "2002-10-10"]);
    assert_refused_by(&narrow, FacetKind::Pattern, &["+7"]);
    assert_refused_by(&narrow, FacetKind::Enumeration, &["8", "2002-10-11"]);
    for restriction in [
        union.restrict().length(1),
        union.restrict().min_inclusive(1),
        union.restrict().white_space(WhiteSpace::Collapse),
        union.restrict().total_digits(1),
    ] {
        assert_eq!(refusal(restriction).kind(), DefinitionErrorKind::FacetNotApplicable);
    }
}

#[test]
fn uni_7_a_literal_can_have_a_value_under_several_member_types() {
    let union = union_of([Datatype::Integer, Datatype::Token]);
    let assessment = union.assess("1").unwrap();
    assert_eq!(*assessment.member_type(), Datatype::Integer);
    assert_eq!(assessment.value(), &union.parse("1").unwrap());
    let other = union.member_types()[1].parse("1").unwrap();
    assert_ne!(*assessment.value(), other);
    assert_eq!(union.contains(&other), Ok(true));
}
