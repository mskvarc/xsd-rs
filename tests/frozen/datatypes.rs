//! The built-in datatypes as data (XSD 1.1 Part 2 sections 3.2 to 3.4 and F.1).

use std::iter::successors;
use xsd_rs::{
    Datatype,
    Primitive,
    SimpleType,
    facet::{Cardinality, ExplicitTimezone, FacetKind, Ordered, Pattern, Variety, WhiteSpace},
};

/// The datatypes with their names, in the order of the sections that define them.
const NAMES: &[(Datatype, &str)] = &[
    (Datatype::AnySimpleType, "anySimpleType"),
    (Datatype::AnyAtomicType, "anyAtomicType"),
    (Datatype::String, "string"),
    (Datatype::Boolean, "boolean"),
    (Datatype::Decimal, "decimal"),
    (Datatype::Float, "float"),
    (Datatype::Double, "double"),
    (Datatype::Duration, "duration"),
    (Datatype::DateTime, "dateTime"),
    (Datatype::Time, "time"),
    (Datatype::Date, "date"),
    (Datatype::GYearMonth, "gYearMonth"),
    (Datatype::GYear, "gYear"),
    (Datatype::GMonthDay, "gMonthDay"),
    (Datatype::GDay, "gDay"),
    (Datatype::GMonth, "gMonth"),
    (Datatype::HexBinary, "hexBinary"),
    (Datatype::Base64Binary, "base64Binary"),
    (Datatype::AnyUri, "anyURI"),
    (Datatype::QName, "QName"),
    (Datatype::Notation, "NOTATION"),
    (Datatype::NormalizedString, "normalizedString"),
    (Datatype::Token, "token"),
    (Datatype::Language, "language"),
    (Datatype::NmToken, "NMTOKEN"),
    (Datatype::NmTokens, "NMTOKENS"),
    (Datatype::Name, "Name"),
    (Datatype::NcName, "NCName"),
    (Datatype::Id, "ID"),
    (Datatype::IdRef, "IDREF"),
    (Datatype::IdRefs, "IDREFS"),
    (Datatype::Entity, "ENTITY"),
    (Datatype::Entities, "ENTITIES"),
    (Datatype::Integer, "integer"),
    (Datatype::NonPositiveInteger, "nonPositiveInteger"),
    (Datatype::NegativeInteger, "negativeInteger"),
    (Datatype::Long, "long"),
    (Datatype::Int, "int"),
    (Datatype::Short, "short"),
    (Datatype::Byte, "byte"),
    (Datatype::NonNegativeInteger, "nonNegativeInteger"),
    (Datatype::UnsignedLong, "unsignedLong"),
    (Datatype::UnsignedInt, "unsignedInt"),
    (Datatype::UnsignedShort, "unsignedShort"),
    (Datatype::UnsignedByte, "unsignedByte"),
    (Datatype::PositiveInteger, "positiveInteger"),
    (Datatype::YearMonthDuration, "yearMonthDuration"),
    (Datatype::DayTimeDuration, "dayTimeDuration"),
    (Datatype::DateTimeStamp, "dateTimeStamp"),
];

#[test]
fn all_returns_the_datatypes_in_the_order_of_the_recommendation() {
    assert_eq!(Datatype::all().as_slice(), NAMES.iter().map(|(datatype, _)| *datatype).collect::<Vec<_>>());
    assert!(Datatype::all().is_sorted() && Primitive::all().is_sorted());
}

#[test]
fn every_datatype_has_its_name_and_its_iri() {
    for (datatype, name) in NAMES {
        let iri = format!("http://www.w3.org/2001/XMLSchema#{name}");
        assert_eq!((datatype.name(), datatype.iri().as_str()), (*name, iri.as_str()));
        assert_eq!(datatype.to_string(), format!("xs:{name}"));
        assert_eq!((Datatype::from_name(name), Datatype::from_iri(&iri)), (Some(*datatype), Some(*datatype)));
        for namespace in ["http://www.w3.org/2001/XMLSchema", "http://www.w3.org/2001/XMLSchema-datatypes"] {
            assert_eq!(Datatype::from_expanded_name(namespace, name), Some(*datatype));
        }
    }
    for iri in [
        "",
        "date",
        "http://www.w3.org/2001/XMLSchema",
        "http://www.w3.org/2001/XMLSchema#",
        "http://www.w3.org/2001/XMLSchema#Date",
        "http://www.w3.org/2001/XMLSchema#maxInclusive",
        "http://www.w3.org/2001/XMLSchema-datatypes#date",
        "https://www.w3.org/2001/XMLSchema#date",
    ] {
        assert_eq!(Datatype::from_iri(iri), None, "{iri:?}");
    }
}

#[test]
fn a_datatype_is_read_from_its_name_with_or_without_its_prefix() {
    for (datatype, name) in NAMES {
        assert_eq!((name.parse(), format!("xs:{name}").parse()), (Ok(*datatype), Ok(*datatype)));
    }
    for text in ["", "xs:", "xsd:date", "xs:Date", "http://www.w3.org/2001/XMLSchema#date"] {
        assert!(text.parse::<Datatype>().is_err(), "{text:?}");
    }
}

/// Each datatype that others have as their base type, with those others. The base type of the three lists is a list
/// without a name, and `AnySimpleType` is the base type of that.
const DERIVED: &[(Datatype, &[Datatype])] = &[
    (
        Datatype::AnySimpleType,
        &[Datatype::AnyAtomicType, Datatype::NmTokens, Datatype::IdRefs, Datatype::Entities],
    ),
    (
        Datatype::AnyAtomicType,
        &[
            Datatype::String,
            Datatype::Boolean,
            Datatype::Decimal,
            Datatype::Float,
            Datatype::Double,
            Datatype::Duration,
            Datatype::DateTime,
            Datatype::Time,
            Datatype::Date,
            Datatype::GYearMonth,
            Datatype::GYear,
            Datatype::GMonthDay,
            Datatype::GDay,
            Datatype::GMonth,
            Datatype::HexBinary,
            Datatype::Base64Binary,
            Datatype::AnyUri,
            Datatype::QName,
            Datatype::Notation,
        ],
    ),
    (Datatype::String, &[Datatype::NormalizedString]),
    (Datatype::NormalizedString, &[Datatype::Token]),
    (Datatype::Token, &[Datatype::Language, Datatype::NmToken, Datatype::Name]),
    (Datatype::Name, &[Datatype::NcName]),
    (Datatype::NcName, &[Datatype::Id, Datatype::IdRef, Datatype::Entity]),
    (Datatype::Decimal, &[Datatype::Integer]),
    (Datatype::Integer, &[Datatype::NonPositiveInteger, Datatype::Long, Datatype::NonNegativeInteger]),
    (Datatype::NonPositiveInteger, &[Datatype::NegativeInteger]),
    (Datatype::Long, &[Datatype::Int]),
    (Datatype::Int, &[Datatype::Short]),
    (Datatype::Short, &[Datatype::Byte]),
    (Datatype::NonNegativeInteger, &[Datatype::UnsignedLong, Datatype::PositiveInteger]),
    (Datatype::UnsignedLong, &[Datatype::UnsignedInt]),
    (Datatype::UnsignedInt, &[Datatype::UnsignedShort]),
    (Datatype::UnsignedShort, &[Datatype::UnsignedByte]),
    (Datatype::Duration, &[Datatype::YearMonthDuration, Datatype::DayTimeDuration]),
    (Datatype::DateTime, &[Datatype::DateTimeStamp]),
];

/// The base type by the table.
fn base_type(datatype: Datatype) -> Option<Datatype> {
    let row = DERIVED.iter().find(|(_, derived)| derived.contains(&datatype));
    row.map(|(base_type, _)| *base_type)
}

#[test]
fn every_datatype_has_its_place_in_the_hierarchy() {
    for datatype in Datatype::all() {
        assert_eq!(datatype.base_type(), base_type(datatype), "{datatype}");
        let ancestors = successors(base_type(datatype), |ancestor| base_type(*ancestor)).collect::<Vec<_>>();
        for other in Datatype::all() {
            assert_eq!(datatype.is_derived_from(other), ancestors.contains(&other), "{datatype} and {other}");
        }
        let is_primitive = base_type(datatype) == Some(Datatype::AnyAtomicType);
        assert_eq!(datatype.is_primitive(), is_primitive, "{datatype}");
        let own = is_primitive.then_some(datatype);
        let primitive = own.or_else(|| ancestors.into_iter().find(|ancestor| base_type(*ancestor) == Some(Datatype::AnyAtomicType)));
        assert_eq!(datatype.primitive().map(Datatype::from), primitive, "{datatype}");
    }
    assert_eq!(Primitive::all().len(), 19);
}

/// The lists with the datatypes of their items. Every other datatype but `xs:anySimpleType` is atomic.
const LISTS: &[(Datatype, Datatype)] = &[
    (Datatype::NmTokens, Datatype::NmToken),
    (Datatype::IdRefs, Datatype::IdRef),
    (Datatype::Entities, Datatype::Entity),
];

#[test]
fn every_datatype_has_its_variety_and_its_item_type() {
    for datatype in Datatype::all() {
        let item_type = LISTS.iter().find(|(list, _)| *list == datatype).map(|(_, item_type)| *item_type);
        let variety = if item_type.is_some() { Variety::List } else { Variety::Atomic };
        let variety = (datatype != Datatype::AnySimpleType).then_some(variety);
        assert_eq!((datatype.variety(), datatype.item_type()), (variety, item_type), "{datatype}");
        let simple_type = SimpleType::from(datatype);
        assert_eq!((simple_type.variety(), simple_type.item_type()), (variety, item_type.map(SimpleType::from)));
        assert_eq!(simple_type.member_types().len(), 0);
    }
}

/// `ordered`, `bounded`, `cardinality` and `numeric` with the datatypes that have these values. Every other datatype but
/// the two special ones has the values of `xs:string`.
const FUNDAMENTAL_FACETS: &[(Ordered, bool, Cardinality, bool, &[Datatype])] = &[
    (Ordered::False, false, Cardinality::Finite, false, &[Datatype::Boolean]),
    (Ordered::Partial, true, Cardinality::Finite, true, &[Datatype::Float, Datatype::Double]),
    (
        Ordered::Total,
        false,
        Cardinality::CountablyInfinite,
        true,
        &[
            Datatype::Decimal,
            Datatype::Integer,
            Datatype::NonPositiveInteger,
            Datatype::NegativeInteger,
            Datatype::NonNegativeInteger,
            Datatype::PositiveInteger,
        ],
    ),
    (
        Ordered::Total,
        true,
        Cardinality::Finite,
        true,
        &[
            Datatype::Long,
            Datatype::Int,
            Datatype::Short,
            Datatype::Byte,
            Datatype::UnsignedLong,
            Datatype::UnsignedInt,
            Datatype::UnsignedShort,
            Datatype::UnsignedByte,
        ],
    ),
    (
        Ordered::Partial,
        false,
        Cardinality::CountablyInfinite,
        false,
        &[
            Datatype::Duration,
            Datatype::YearMonthDuration,
            Datatype::DayTimeDuration,
            Datatype::DateTime,
            Datatype::DateTimeStamp,
            Datatype::Time,
            Datatype::Date,
            Datatype::GYearMonth,
            Datatype::GYear,
            Datatype::GMonthDay,
            Datatype::GDay,
            Datatype::GMonth,
        ],
    ),
];

#[test]
fn every_datatype_has_its_fundamental_facets() {
    for datatype in Datatype::all() {
        let row = FUNDAMENTAL_FACETS.iter().find(|(.., datatypes)| datatypes.contains(&datatype));
        let of_string = (Ordered::False, false, Cardinality::CountablyInfinite, false);
        let facets = row.map_or(of_string, |(ordered, bounded, cardinality, numeric, _)| {
            (*ordered, *bounded, *cardinality, *numeric)
        });
        let facets = (!datatype.is_special()).then_some(facets);
        let expected = (
            facets.map(|facets| facets.0),
            facets.map(|facets| facets.1),
            facets.map(|facets| facets.2),
            facets.map(|facets| facets.3),
        );
        assert_eq!(
            (datatype.ordered(), datatype.bounded(), datatype.cardinality(), datatype.numeric()),
            expected,
            "{datatype}"
        );
    }
    assert!(Datatype::AnySimpleType.is_special() && Datatype::AnyAtomicType.is_special());
}

#[test]
fn every_datatype_has_its_white_space() {
    let white_space = |datatype: Datatype| datatype.facets().white_space();
    assert_eq!([Datatype::AnySimpleType, Datatype::AnyAtomicType].map(white_space), [None, None]);
    assert_eq!(white_space(Datatype::String), Some(WhiteSpace::Preserve));
    assert_eq!(white_space(Datatype::NormalizedString), Some(WhiteSpace::Replace));
    let others = [Datatype::String, Datatype::NormalizedString];
    for datatype in Datatype::all()
        .into_iter()
        .filter(|datatype| !datatype.is_special() && !others.contains(datatype))
    {
        assert_eq!(white_space(datatype), Some(WhiteSpace::Collapse), "{datatype}");
    }
}

/// A datatype with its patterns, its smallest and its largest value, and its smallest length, as section 3 of the Recommendation
/// prints them.
type OtherFacets = (Datatype, &'static [&'static str], Option<&'static str>, Option<&'static str>, Option<u64>);

/// The pattern of `xs:integer`.
const INTEGER: &[&str] = &[r"[\-+]?[0-9]+"];

/// The patterns of `xs:NCName`.
const NC_NAME: &[&str] = &[r"\i\c*", r"[\i-[:]][\c-[:]]*"];

/// The datatypes with a pattern, a bound or a length.
const OTHER_FACETS: &[OtherFacets] = &[
    (Datatype::Language, &["[a-zA-Z]{1,8}(-[a-zA-Z0-9]{1,8})*"], None, None, None),
    (Datatype::NmToken, &[r"\c+"], None, None, None),
    (Datatype::NmTokens, &[], None, None, Some(1)),
    (Datatype::Name, &[r"\i\c*"], None, None, None),
    (Datatype::NcName, NC_NAME, None, None, None),
    (Datatype::Id, NC_NAME, None, None, None),
    (Datatype::IdRef, NC_NAME, None, None, None),
    (Datatype::IdRefs, &[], None, None, Some(1)),
    (Datatype::Entity, NC_NAME, None, None, None),
    (Datatype::Entities, &[], None, None, Some(1)),
    (Datatype::Integer, INTEGER, None, None, None),
    (Datatype::NonPositiveInteger, INTEGER, None, Some("0"), None),
    (Datatype::NegativeInteger, INTEGER, None, Some("-1"), None),
    (Datatype::Long, INTEGER, Some("-9223372036854775808"), Some("9223372036854775807"), None),
    (Datatype::Int, INTEGER, Some("-2147483648"), Some("2147483647"), None),
    (Datatype::Short, INTEGER, Some("-32768"), Some("32767"), None),
    (Datatype::Byte, INTEGER, Some("-128"), Some("127"), None),
    (Datatype::NonNegativeInteger, INTEGER, Some("0"), None, None),
    (Datatype::UnsignedLong, INTEGER, Some("0"), Some("18446744073709551615"), None),
    (Datatype::UnsignedInt, INTEGER, Some("0"), Some("4294967295"), None),
    (Datatype::UnsignedShort, INTEGER, Some("0"), Some("65535"), None),
    (Datatype::UnsignedByte, INTEGER, Some("0"), Some("255"), None),
    (Datatype::PositiveInteger, INTEGER, Some("1"), None, None),
    (Datatype::YearMonthDuration, &["[^DT]*"], None, None, None),
    (Datatype::DayTimeDuration, &["[^YM]*(T.*)?"], None, None, None),
];

/// The primitive datatypes whose values can have a time zone offset.
const DATES_AND_TIMES: &[Primitive] = &[
    Primitive::DateTime,
    Primitive::Time,
    Primitive::Date,
    Primitive::GYearMonth,
    Primitive::GYear,
    Primitive::GMonthDay,
    Primitive::GDay,
    Primitive::GMonth,
];

#[test]
fn every_datatype_has_its_constraining_facets() {
    for datatype in Datatype::all() {
        let facets = datatype.facets();
        let row = OTHER_FACETS.iter().find(|(of, ..)| *of == datatype);
        let (_, patterns, smallest, largest, length) = row.copied().unwrap_or((datatype, &[], None, None, None));
        assert_eq!(facets.patterns().iter().map(Pattern::as_str).collect::<Vec<_>>(), patterns, "{datatype}");
        let bounds = [facets.min_inclusive(), facets.max_inclusive()].map(|bound| bound.map(ToString::to_string));
        assert_eq!(bounds, [smallest, largest].map(|bound| bound.map(String::from)), "{datatype}");
        assert_eq!((facets.min_exclusive(), facets.max_exclusive()), (None, None), "{datatype}");
        assert_eq!((facets.length(), facets.min_length(), facets.max_length()), (None, length, None), "{datatype}");
        let is_integer = datatype == Datatype::Integer || datatype.is_derived_from(Datatype::Integer);
        assert_eq!((facets.total_digits(), facets.fraction_digits()), (None, is_integer.then_some(0)), "{datatype}");
        let is_stamp = datatype == Datatype::DateTimeStamp;
        let has_offset = datatype.primitive().is_some_and(|primitive| DATES_AND_TIMES.contains(&primitive));
        let timezone = if is_stamp { ExplicitTimezone::Required } else { ExplicitTimezone::Optional };
        assert_eq!(facets.explicit_timezone(), has_offset.then_some(timezone), "{datatype}");
        assert!(facets.enumeration().is_none() && facets.assertions().is_empty(), "{datatype}");
        // Only a datatype of texts leaves `whiteSpace` to a restriction.
        let is_text = datatype.is_special() || datatype.primitive() == Some(Primitive::String);
        for facet in FacetKind::all() {
            let is_fixed = (facet == FacetKind::WhiteSpace && !is_text)
                || (facet == FacetKind::FractionDigits && is_integer)
                || (facet == FacetKind::ExplicitTimezone && is_stamp);
            assert_eq!(facets.is_fixed(facet), is_fixed, "{facet} of {datatype}");
        }
    }
}

/// The names of the facets in the order of section 4.3 of the Recommendation.
const FACETS: &[&str] = &[
    "length",
    "minLength",
    "maxLength",
    "pattern",
    "enumeration",
    "whiteSpace",
    "maxInclusive",
    "maxExclusive",
    "minExclusive",
    "minInclusive",
    "totalDigits",
    "fractionDigits",
    "assertions",
    "explicitTimezone",
];

#[test]
fn every_facet_has_its_name_and_its_iri() {
    let base = "http://www.w3.org/2001/XMLSchema#";
    assert_eq!(FacetKind::all().map(FacetKind::name), FACETS);
    for facet in FacetKind::all() {
        assert_eq!(
            (facet.to_string().as_str(), facet.iri().to_string()),
            (facet.name(), [base, facet.name()].concat())
        );
    }
    // The use of a facet in a datatype has the names of both.
    let usage = |datatype: Datatype, facet| datatype.facet_usage_iri(facet).map(|iri| iri.to_string());
    assert_eq!(usage(Datatype::Int, FacetKind::MaxInclusive), Some([base, "int.maxInclusive"].concat()));
    assert_eq!(usage(Datatype::NmTokens, FacetKind::MinLength), Some([base, "NMTOKENS.minLength"].concat()));
    assert_eq!(usage(Datatype::Integer, FacetKind::MaxInclusive), None);
}

#[test]
fn a_facet_and_the_values_of_two_are_found_by_their_names() {
    for facet in FacetKind::all() {
        assert_eq!(
            (FacetKind::from_name(facet.name()), FacetKind::from_iri(facet.iri())),
            (Some(facet), Some(facet))
        );
    }
    assert_eq!((FacetKind::from_name("minlength"), FacetKind::from_iri("minLength")), (None, None));
    for (name, value) in [
        ("preserve", WhiteSpace::Preserve),
        ("replace", WhiteSpace::Replace),
        ("collapse", WhiteSpace::Collapse),
    ] {
        assert_eq!((value.name(), WhiteSpace::from_name(name)), (name, Some(value)));
    }
    for (name, value) in [
        ("required", ExplicitTimezone::Required),
        ("prohibited", ExplicitTimezone::Prohibited),
        ("optional", ExplicitTimezone::Optional),
    ] {
        assert_eq!((value.name(), ExplicitTimezone::from_name(name)), (name, Some(value)));
    }
    assert_eq!((WhiteSpace::from_name("Collapse"), ExplicitTimezone::from_name("")), (None, None));
}
