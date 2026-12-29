//! Which facets a restriction may give, by its base type.

use crate::facet::{built, datatypes, refusal};
use xsd_rs::{
    Datatype,
    Primitive,
    SimpleType,
    Value,
    definition::{DefinitionErrorKind, Restriction},
    facet::{ExplicitTimezone, FacetKind, WhiteSpace},
};

/// The facets of a list (section 4.1.5).
const OF_LIST: [FacetKind; 7] = [
    FacetKind::Assertions,
    FacetKind::Length,
    FacetKind::MinLength,
    FacetKind::MaxLength,
    FacetKind::Pattern,
    FacetKind::Enumeration,
    FacetKind::WhiteSpace,
];

/// The facets of a union (section 4.1.5).
const OF_UNION: [FacetKind; 3] = [FacetKind::Pattern, FacetKind::Enumeration, FacetKind::Assertions];

/// The row of the table in section 4.1.5 for a primitive datatype, as it is printed there.
fn row(primitive: Primitive) -> &'static [FacetKind] {
    match primitive {
        Primitive::String | Primitive::HexBinary | Primitive::Base64Binary | Primitive::AnyUri | Primitive::QName | Primitive::Notation => &[
            FacetKind::Length,
            FacetKind::MinLength,
            FacetKind::MaxLength,
            FacetKind::Pattern,
            FacetKind::Enumeration,
            FacetKind::WhiteSpace,
            FacetKind::Assertions,
        ],
        Primitive::Boolean => &[FacetKind::Pattern, FacetKind::WhiteSpace, FacetKind::Assertions],
        Primitive::Float | Primitive::Double | Primitive::Duration => &[
            FacetKind::Pattern,
            FacetKind::Enumeration,
            FacetKind::WhiteSpace,
            FacetKind::MaxInclusive,
            FacetKind::MaxExclusive,
            FacetKind::MinInclusive,
            FacetKind::MinExclusive,
            FacetKind::Assertions,
        ],
        Primitive::Decimal => &[
            FacetKind::TotalDigits,
            FacetKind::FractionDigits,
            FacetKind::Pattern,
            FacetKind::WhiteSpace,
            FacetKind::Enumeration,
            FacetKind::MaxInclusive,
            FacetKind::MaxExclusive,
            FacetKind::MinInclusive,
            FacetKind::MinExclusive,
            FacetKind::Assertions,
        ],
        Primitive::DateTime
        | Primitive::Time
        | Primitive::Date
        | Primitive::GYearMonth
        | Primitive::GYear
        | Primitive::GMonthDay
        | Primitive::GDay
        | Primitive::GMonth => &[
            FacetKind::Pattern,
            FacetKind::Enumeration,
            FacetKind::WhiteSpace,
            FacetKind::MaxInclusive,
            FacetKind::MaxExclusive,
            FacetKind::MinInclusive,
            FacetKind::MinExclusive,
            FacetKind::Assertions,
            FacetKind::ExplicitTimezone,
        ],
    }
}

/// The restriction with one facet, whose value is wrong for no base type that allows the facet.
fn with(base_type: &SimpleType, facet: FacetKind) -> Restriction<'static> {
    let restriction = base_type.restrict();
    let nothing: [Value; 0] = [];
    match facet {
        FacetKind::Length => restriction.length(1),
        FacetKind::MinLength => restriction.min_length(1),
        FacetKind::MaxLength => restriction.max_length(9),
        FacetKind::Pattern => restriction.pattern(".*"),
        FacetKind::Enumeration => restriction.enumeration(nothing),
        FacetKind::WhiteSpace => restriction.white_space(WhiteSpace::Collapse),
        FacetKind::MaxInclusive => restriction.max_inclusive("0"),
        FacetKind::MaxExclusive => restriction.max_exclusive("0"),
        FacetKind::MinExclusive => restriction.min_exclusive("0"),
        FacetKind::MinInclusive => restriction.min_inclusive("0"),
        FacetKind::TotalDigits => restriction.total_digits(9),
        FacetKind::FractionDigits => restriction.fraction_digits(0),
        FacetKind::Assertions => restriction.assertion("true()"),
        FacetKind::ExplicitTimezone => restriction.explicit_timezone(ExplicitTimezone::Required),
    }
}

/// Asserts that a restriction of the base type may give the facets listed and no other.
fn assert_allows(base_type: &SimpleType, facets: &[FacetKind]) {
    for facet in FacetKind::all() {
        let error = with(base_type, facet).build().err();
        let is_refused = error.as_ref().is_some_and(|error| error.kind() == DefinitionErrorKind::FacetNotApplicable);
        assert_eq!(!is_refused, facets.contains(&facet), "{facet} for {base_type}");
        if let Some(error) = error.filter(|_| is_refused) {
            assert_eq!((error.facet(), error.code()), (Some(facet), Some("cos-applicable-facets")));
            let start = format!("the facet {facet} of a restriction of ");
            let message = error.to_string();
            assert!(message.starts_with(&start), "{message}");
            assert!(message.ends_with(" is refused, because the base type does not allow it"), "{message}");
        }
    }
}

#[test]
fn fac_4_only_applicable_facets_may_be_specified() {
    for datatype in datatypes() {
        let facets = datatype.primitive().map_or(&OF_LIST[..], row);
        assert_allows(&SimpleType::from(datatype), facets);
    }
    let list = SimpleType::list_of(Datatype::Integer).unwrap();
    assert_allows(&list, &OF_LIST);
    assert_allows(&built(list.restrict().length(1)), &OF_LIST);
    let union = SimpleType::union_of([Datatype::Integer, Datatype::Date]).unwrap();
    assert_allows(&union, &OF_UNION);
    assert_allows(&built(union.restrict().pattern(".*")), &OF_UNION);
}

/// Asserts what the table says about the datatypes of a primitive one.
fn assert_row(datatypes: &[Datatype], facets: &[FacetKind]) {
    for datatype in datatypes {
        assert_allows(&SimpleType::from(*datatype), facets);
    }
}

#[test]
fn bool_8_a_boolean_has_a_pattern_and_no_enumeration() {
    assert_row(&[Datatype::Boolean], &[FacetKind::Pattern, FacetKind::WhiteSpace, FacetKind::Assertions]);
    let digits = built(Datatype::Boolean.restrict().pattern("[01]"));
    assert!(digits.validate("1").is_ok() && digits.validate("true").is_err());
}

#[test]
fn enum_6_enumeration_does_not_apply_to_boolean() {
    let error = refusal(Datatype::Boolean.restrict().enumeration(["true"]));
    assert_eq!(
        (error.kind(), error.facet()),
        (DefinitionErrorKind::FacetNotApplicable, Some(FacetKind::Enumeration))
    );
    let list = SimpleType::list_of(Datatype::Boolean).unwrap();
    assert!(built(list.restrict().enumeration(["true false"])).validate("1 0").is_ok());
}

#[test]
fn bnd_11_bounds_apply_to_datatypes_with_an_order() {
    for datatype in datatypes() {
        let is_ordered = datatype.primitive().is_some_and(|primitive| row(primitive).contains(&FacetKind::MaxInclusive));
        for facet in [
            FacetKind::MaxInclusive,
            FacetKind::MaxExclusive,
            FacetKind::MinExclusive,
            FacetKind::MinInclusive,
        ] {
            let kind = with(&SimpleType::from(datatype), facet).build().err().map(|error| error.kind());
            assert_eq!(kind != Some(DefinitionErrorKind::FacetNotApplicable), is_ordered, "{facet} for {datatype}");
        }
    }
}

#[test]
fn etz_3_the_facet_applies_to_dates_and_times() {
    for datatype in datatypes() {
        let is_date_or_time = datatype.facets().explicit_timezone().is_some();
        let restriction = datatype.restrict().explicit_timezone(ExplicitTimezone::Required);
        assert_eq!(restriction.build().is_ok(), is_date_or_time, "{datatype}");
    }
    assert!(Datatype::Duration.facets().explicit_timezone().is_none());
}

#[test]
fn ds_15_a_special_datatype_has_no_facet_and_no_restriction() {
    for datatype in [Datatype::AnySimpleType, Datatype::AnyAtomicType] {
        let empty = datatype.restrict();
        let error = refusal(empty.clone());
        assert_eq!(
            (error.kind(), error.facet(), error.code()),
            (DefinitionErrorKind::BaseType, None, Some("cos-st-restricts"))
        );
        assert_eq!(refusal(empty.pattern("a")).kind(), DefinitionErrorKind::BaseType);
        assert!(!FacetKind::all().into_iter().any(|facet| datatype.facet_usage_iri(facet).is_some()));
        let error = SimpleType::union_of([Datatype::String, datatype]).unwrap_err();
        assert_eq!((error.kind(), error.index()), (DefinitionErrorKind::MemberType, Some(1)));
    }
}
