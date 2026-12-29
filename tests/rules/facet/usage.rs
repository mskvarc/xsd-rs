//! The facets of the built-in datatypes and their IRIs.

use crate::facet::datatypes;
use std::{collections::BTreeSet, env, fs, path::Path, ptr};
use xsd_rs::{
    Datatype,
    SimpleType,
    Value,
    facet::{ExplicitTimezone, FacetKind, WhiteSpace},
    numeric::Decimal,
};

/// The value of each facet that a built-in datatype can have, as a text.
fn shown(datatype: Datatype) -> Vec<(FacetKind, String, bool)> {
    let facets = datatype.facets();
    let value = |kind: FacetKind| match kind {
        FacetKind::Length => facets.length().map(|length| length.to_string()),
        FacetKind::MinLength => facets.min_length().map(|length| length.to_string()),
        FacetKind::MaxLength => facets.max_length().map(|length| length.to_string()),
        FacetKind::Pattern => {
            let patterns = facets.patterns().iter().map(ToString::to_string).collect::<Vec<_>>();
            (!patterns.is_empty()).then(|| patterns.join(" and "))
        }
        FacetKind::Enumeration => facets.enumeration().map(|values| format!("{values:?}")),
        FacetKind::WhiteSpace => facets.white_space().map(|white_space| format!("{white_space:?}")),
        FacetKind::MaxInclusive => facets.max_inclusive().map(Value::to_string),
        FacetKind::MaxExclusive => facets.max_exclusive().map(Value::to_string),
        FacetKind::MinExclusive => facets.min_exclusive().map(Value::to_string),
        FacetKind::MinInclusive => facets.min_inclusive().map(Value::to_string),
        FacetKind::TotalDigits => facets.total_digits().map(|digits| digits.to_string()),
        FacetKind::FractionDigits => facets.fraction_digits().map(|digits| digits.to_string()),
        FacetKind::Assertions => None,
        FacetKind::ExplicitTimezone => facets.explicit_timezone().map(|value| format!("{value:?}")),
    };
    let given = FacetKind::all()
        .into_iter()
        .filter_map(|kind| Some((kind, value(kind)?, facets.is_fixed(kind))));
    given.collect()
}

/// Asserts the facets of a datatype as its section lists them, each with whether it is fixed.
fn assert_facets(datatype: Datatype, expected: &[(FacetKind, &str, bool)]) {
    let shown = shown(datatype);
    let shown = shown
        .iter()
        .map(|(kind, value, is_fixed)| (*kind, value.as_str(), *is_fixed))
        .collect::<Vec<_>>();
    assert_eq!(shown, expected, "{datatype}");
    assert!(ptr::eq(datatype.facets(), SimpleType::from(datatype).facets()));
}

/// The `whiteSpace` of a datatype that is no text.
const COLLAPSED: (FacetKind, &str, bool) = (FacetKind::WhiteSpace, "Collapse", true);

/// The `whiteSpace` of a datatype below `xs:token`.
const WORDS: (FacetKind, &str, bool) = (FacetKind::WhiteSpace, "Collapse", false);

/// The patterns of `xs:NCName` and the datatypes below it.
const NC_NAME: (FacetKind, &str, bool) = (FacetKind::Pattern, r"\i\c* and [\i-[:]][\c-[:]]*", false);

/// The `explicitTimezone` of the primitive dates and times.
const OPTIONAL: (FacetKind, &str, bool) = (FacetKind::ExplicitTimezone, "Optional", false);

#[test]
fn dec_11_a_decimal_has_a_white_space_alone() {
    assert_facets(Datatype::Decimal, &[COLLAPSED]);
}

#[test]
fn int_15_an_integer_has_a_pattern_no_fraction_and_its_bounds() {
    // The bounds as sections 3.4.13 to 3.4.25 print them.
    let bounds = [
        (Datatype::Integer, None, None),
        (Datatype::NonPositiveInteger, None, Some("0")),
        (Datatype::NegativeInteger, None, Some("-1")),
        (Datatype::Long, Some("-9223372036854775808"), Some("9223372036854775807")),
        (Datatype::Int, Some("-2147483648"), Some("2147483647")),
        (Datatype::Short, Some("-32768"), Some("32767")),
        (Datatype::Byte, Some("-128"), Some("127")),
        (Datatype::NonNegativeInteger, Some("0"), None),
        (Datatype::UnsignedLong, Some("0"), Some("18446744073709551615")),
        (Datatype::UnsignedInt, Some("0"), Some("4294967295")),
        (Datatype::UnsignedShort, Some("0"), Some("65535")),
        (Datatype::UnsignedByte, Some("0"), Some("255")),
        (Datatype::PositiveInteger, Some("1"), None),
    ];
    for (datatype, smallest, largest) in bounds {
        let mut expected = vec![(FacetKind::Pattern, r"[\-+]?[0-9]+", false), COLLAPSED];
        expected.extend(largest.map(|bound| (FacetKind::MaxInclusive, bound, false)));
        expected.extend(smallest.map(|bound| (FacetKind::MinInclusive, bound, false)));
        expected.push((FacetKind::FractionDigits, "0", true));
        assert_facets(datatype, &expected);
        let bound = |literal: Option<&str>| literal.map(|literal| Value::from(literal.parse::<Decimal>().unwrap()));
        let facets = datatype.facets();
        assert_eq!(facets.max_inclusive().cloned(), bound(largest), "{datatype}");
        assert_eq!(facets.min_inclusive().cloned(), bound(smallest), "{datatype}");
    }
}

#[test]
fn flt_20_a_floating_point_datatype_has_a_white_space_alone() {
    assert_facets(Datatype::Float, &[COLLAPSED]);
    assert_facets(Datatype::Double, &[COLLAPSED]);
}

#[test]
fn str_6_a_string_keeps_its_whitespace_until_a_restriction_changes_it() {
    assert_facets(Datatype::String, &[(FacetKind::WhiteSpace, "Preserve", false)]);
}

#[test]
fn nstr_2_a_normalized_string_replaces_line_breaks() {
    assert_facets(Datatype::NormalizedString, &[(FacetKind::WhiteSpace, "Replace", false)]);
}

#[test]
fn tok_2_a_token_collapses_whitespace() {
    assert_facets(Datatype::Token, &[WORDS]);
}

#[test]
fn lang_5_a_language_has_a_pattern_and_the_white_space_of_a_token() {
    let pattern = (FacetKind::Pattern, "[a-zA-Z]{1,8}(-[a-zA-Z0-9]{1,8})*", false);
    assert_facets(Datatype::Language, &[pattern, WORDS]);
}

#[test]
fn names_2_the_names_have_their_patterns_and_the_white_space_of_a_token() {
    assert_facets(Datatype::NmToken, &[(FacetKind::Pattern, r"\c+", false), WORDS]);
    assert_facets(Datatype::Name, &[(FacetKind::Pattern, r"\i\c*", false), WORDS]);
    for datatype in [Datatype::NcName, Datatype::Id, Datatype::IdRef, Datatype::Entity] {
        assert_facets(datatype, &[NC_NAME, WORDS]);
    }
}

#[test]
fn list_13_the_built_in_lists_have_an_item_at_least() {
    for datatype in [Datatype::NmTokens, Datatype::IdRefs, Datatype::Entities] {
        assert_facets(datatype, &[(FacetKind::MinLength, "1", false), COLLAPSED]);
        let base_type = SimpleType::from(datatype).base_type().unwrap();
        assert_eq!(
            (base_type.facets().min_length(), base_type.facets().white_space()),
            (None, Some(WhiteSpace::Collapse))
        );
    }
}

/// Asserts that each datatype has a `whiteSpace` and nothing more.
fn assert_white_space_alone(datatypes: &[Datatype]) {
    for datatype in datatypes {
        assert_facets(*datatype, &[COLLAPSED]);
    }
}

#[test]
fn hex_6_a_hexadecimal_binary_has_a_white_space_alone() {
    assert_white_space_alone(&[Datatype::HexBinary]);
}

#[test]
fn b64_11_a_base64_binary_has_the_facets_of_a_hexadecimal_one() {
    assert_white_space_alone(&[Datatype::Base64Binary]);
}

#[test]
fn uri_7_an_iri_has_a_white_space_alone() {
    assert_white_space_alone(&[Datatype::AnyUri]);
}

#[test]
fn qn_12_a_qualified_name_has_a_white_space_alone() {
    assert_white_space_alone(&[Datatype::QName]);
}

#[test]
fn not_6_a_notation_has_the_facets_of_a_qualified_name() {
    assert_white_space_alone(&[Datatype::Notation]);
}

#[test]
fn a_boolean_has_a_white_space_alone() {
    assert_white_space_alone(&[Datatype::Boolean]);
}

#[test]
fn tm_36_the_primitive_dates_and_times_have_an_optional_offset() {
    for datatype in [
        Datatype::DateTime,
        Datatype::Time,
        Datatype::Date,
        Datatype::GYearMonth,
        Datatype::GYear,
        Datatype::GMonthDay,
        Datatype::GDay,
        Datatype::GMonth,
    ] {
        assert_facets(datatype, &[COLLAPSED, OPTIONAL]);
    }
}

#[test]
fn dt_9_a_date_time_has_the_facets_of_the_model() {
    assert_facets(Datatype::DateTime, &[COLLAPSED, OPTIONAL]);
}

#[test]
fn dts_6_a_stamp_requires_an_offset_for_good() {
    assert_facets(Datatype::DateTimeStamp, &[COLLAPSED, (FacetKind::ExplicitTimezone, "Required", true)]);
}

#[test]
fn date_7_a_date_has_the_facets_of_the_model() {
    assert_facets(Datatype::Date, &[COLLAPSED, OPTIONAL]);
}

#[test]
fn time_8_a_time_has_the_facets_of_the_model() {
    assert_facets(Datatype::Time, &[COLLAPSED, OPTIONAL]);
}

#[test]
fn g_3_the_five_parts_of_a_date_have_the_facets_of_the_model() {
    for datatype in [Datatype::GYearMonth, Datatype::GYear, Datatype::GMonthDay, Datatype::GDay, Datatype::GMonth] {
        assert_facets(datatype, &[COLLAPSED, OPTIONAL]);
        assert_eq!(datatype.facets().explicit_timezone(), Some(ExplicitTimezone::Optional));
    }
}

#[test]
fn dur_16_a_duration_has_a_white_space_alone() {
    assert_white_space_alone(&[Datatype::Duration]);
}

#[test]
fn ymd_7_a_duration_of_months_has_a_pattern() {
    assert_facets(Datatype::YearMonthDuration, &[(FacetKind::Pattern, "[^DT]*", false), COLLAPSED]);
}

#[test]
fn dtd_6_a_duration_of_seconds_has_a_pattern() {
    assert_facets(Datatype::DayTimeDuration, &[(FacetKind::Pattern, "[^YM]*(T.*)?", false), COLLAPSED]);
}

#[test]
fn ds_16_the_use_of_a_facet_has_an_iri() {
    let namespace = "http://www.w3.org/2001/XMLSchema#";
    let mut usages = BTreeSet::new();
    for datatype in datatypes() {
        let facets = shown(datatype);
        for facet in FacetKind::all() {
            let iri = datatype.facet_usage_iri(facet).map(|iri| iri.to_string());
            let has_facet = facets.iter().any(|(kind, ..)| *kind == facet);
            assert_eq!(iri, has_facet.then(|| format!("{namespace}{datatype}.{facet}", datatype = datatype.name())));
            usages.extend(iri);
        }
        assert_eq!(Datatype::from_iri(datatype.iri()), Some(datatype));
    }
    let int = Datatype::Int.facet_usage_iri(FacetKind::MaxInclusive).unwrap();
    assert_eq!(int, "http://www.w3.org/2001/XMLSchema#int.maxInclusive");
    assert_eq!(Datatype::from_iri(int), None);
    // The definitions in section C.2 have an `id` for each facet that they give themselves.
    let Some(corpus) = env::var_os("XSD_CORPUS") else {
        println!("XSD_CORPUS is not set, so the standard is not read");
        return;
    };
    let standard = fs::read_to_string(Path::new(&corpus).join("spec/xmlschema11-2.html")).unwrap();
    let ids = standard.split("id=\"").skip(1).filter_map(|rest| rest.split('"').next());
    let is_usage = |id: &&str| {
        id.split_once('.')
            .is_some_and(|(name, facet)| Datatype::from_name(name).is_some() && facet.chars().all(char::is_alphabetic))
    };
    let printed = ids.filter(is_usage).map(|id| format!("{namespace}{id}")).collect::<BTreeSet<_>>();
    assert!(printed.len() >= 60, "{printed:?}");
    assert!(printed.is_subset(&usages), "{:?}", printed.difference(&usages));
}
