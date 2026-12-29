//! `explicitTimezone`.

use crate::facet::{assert_breaks, assert_refused_by, assert_valid, built, refusal};
use xsd_rs::{
    Datatype,
    definition::DefinitionErrorKind::{FacetFixed, FacetTooWide},
    facet::{ExplicitTimezone, FacetKind},
};

/// A literal of each datatype with the facet, without an offset.
const LOCAL: [(Datatype, &str); 8] = [
    (Datatype::DateTime, "2002-10-10T12:00:00"),
    (Datatype::Time, "12:00:00"),
    (Datatype::Date, "2002-10-10"),
    (Datatype::GYearMonth, "2002-10"),
    (Datatype::GYear, "2002"),
    (Datatype::GMonthDay, "--10-10"),
    (Datatype::GDay, "---10"),
    (Datatype::GMonth, "--10"),
];

/// Asserts what each value of the facet accepts and refuses.
fn assert_offsets() {
    for (datatype, local) in LOCAL {
        let with_offset = ["Z", "+00:00", "-05:30", "+14:00"].map(|offset| format!("{local}{offset}"));
        let with_offset = with_offset.each_ref().map(String::as_str);
        let required = built(datatype.restrict().explicit_timezone(ExplicitTimezone::Required));
        assert_valid(&required, &with_offset);
        assert_refused_by(&required, FacetKind::ExplicitTimezone, &[local]);
        let prohibited = built(datatype.restrict().explicit_timezone(ExplicitTimezone::Prohibited));
        assert_valid(&prohibited, &[local]);
        assert_refused_by(&prohibited, FacetKind::ExplicitTimezone, &with_offset);
        let optional = built(datatype.restrict().explicit_timezone(ExplicitTimezone::Optional));
        assert_valid(&optional, &with_offset);
        assert_valid(&optional, &[local]);
    }
}

#[test]
fn etz_1_an_offset_is_required_or_prohibited_or_neither() {
    assert_offsets();
}

#[test]
fn tm_37_an_offset_is_what_the_facet_says() {
    assert_offsets();
}

#[test]
fn etz_2_only_an_optional_offset_can_be_restricted() {
    for (datatype, _) in LOCAL {
        assert_eq!(datatype.facets().explicit_timezone(), Some(ExplicitTimezone::Optional));
        assert!(!datatype.facets().is_fixed(FacetKind::ExplicitTimezone));
        for value in [ExplicitTimezone::Required, ExplicitTimezone::Prohibited] {
            let base = built(datatype.restrict().explicit_timezone(value));
            assert_eq!(built(base.restrict().explicit_timezone(value)).facets().explicit_timezone(), Some(value));
            for other in [ExplicitTimezone::Required, ExplicitTimezone::Prohibited, ExplicitTimezone::Optional] {
                if other != value {
                    let restriction = base.restrict().explicit_timezone(other);
                    assert_breaks("timezone-valid-restriction", FacetTooWide, FacetKind::ExplicitTimezone, restriction);
                }
            }
        }
    }
    let stamp = Datatype::DateTimeStamp.restrict().explicit_timezone(ExplicitTimezone::Optional);
    assert_eq!(refusal(stamp).kind(), FacetFixed);
}

#[test]
fn dts_1_a_stamp_is_a_date_time_with_an_offset() {
    let stamp = Datatype::DateTimeStamp;
    assert_eq!(stamp.base_type(), Some(Datatype::DateTime));
    assert_eq!(stamp.facets().explicit_timezone(), Some(ExplicitTimezone::Required));
    assert!(stamp.facets().is_fixed(FacetKind::ExplicitTimezone));
    let rebuilt = built(Datatype::DateTime.restrict().explicit_timezone(ExplicitTimezone::Required));
    for (literal, is_valid) in [
        ("2002-10-10T12:00:00Z", true),
        ("2002-10-10T12:00:00-14:00", true),
        ("2002-10-10T12:00:00", false),
        ("2002-10-10Z", false),
    ] {
        assert_eq!(stamp.validate(literal).is_ok(), is_valid, "{literal:?}");
        assert_eq!(rebuilt.validate(literal).is_ok(), is_valid, "{literal:?}");
    }
    let local = Datatype::DateTime.parse("2002-10-10T12:00:00").unwrap();
    assert_eq!(stamp.contains(&local), Ok(false));
}
