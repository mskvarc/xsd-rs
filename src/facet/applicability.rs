//! The facets that a restriction may give, by its base type.

use crate::{
    Primitive,
    SimpleType,
    facet::{FacetKind, Variety},
};

/// Whether a restriction of `base_type` may give the facet (XSD 1.1 Part 2 section 4.1.5, Applicable Facets).
///
/// The first three arms are the conditions on `{variety}` there. The inner `match` is the table by the primitive datatype, and
/// each arm has the rows with the same facets.
pub(crate) fn applies_to(facet: FacetKind, base_type: &SimpleType) -> bool {
    let is_common = matches!(
        facet,
        FacetKind::Pattern | FacetKind::Enumeration | FacetKind::WhiteSpace | FacetKind::Assertions
    );
    let is_length = matches!(facet, FacetKind::Length | FacetKind::MinLength | FacetKind::MaxLength);
    let is_digits = matches!(facet, FacetKind::TotalDigits | FacetKind::FractionDigits);
    let is_bound = matches!(
        facet,
        FacetKind::MaxInclusive | FacetKind::MaxExclusive | FacetKind::MinInclusive | FacetKind::MinExclusive
    );
    match (base_type.variety(), base_type.primitive()) {
        (None, _) | (Some(Variety::Atomic), None) => false,
        (Some(Variety::List), _) => is_common || is_length,
        (Some(Variety::Union), _) => matches!(facet, FacetKind::Pattern | FacetKind::Enumeration | FacetKind::Assertions),
        (Some(Variety::Atomic), Some(primitive)) => match primitive {
            Primitive::String | Primitive::HexBinary | Primitive::Base64Binary | Primitive::AnyUri | Primitive::QName | Primitive::Notation => {
                is_common || is_length
            }
            Primitive::Boolean => matches!(facet, FacetKind::Pattern | FacetKind::WhiteSpace | FacetKind::Assertions),
            Primitive::Float | Primitive::Double | Primitive::Duration => is_common || is_bound,
            Primitive::Decimal => is_common || is_bound || is_digits,
            Primitive::DateTime
            | Primitive::Time
            | Primitive::Date
            | Primitive::GYearMonth
            | Primitive::GYear
            | Primitive::GMonthDay
            | Primitive::GDay
            | Primitive::GMonth => is_common || is_bound || facet == FacetKind::ExplicitTimezone,
        },
    }
}
