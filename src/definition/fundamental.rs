//! The fundamental facets of a new definition (XSD 1.1 Part 2 sections 4.2.1 to 4.2.4).

use crate::{
    Datatype,
    Primitive,
    SimpleType,
    facet::{Cardinality, Facets, Ordered, Variety, fundamental::FundamentalFacets},
};

/// Those of a restriction with these facets, whose base type has the fundamental facets `base`.
///
/// A restriction of a union has those of its base type, because they follow from the member types alone.
pub(super) fn of_restriction(base_type: &SimpleType, base: FundamentalFacets, facets: &Facets) -> FundamentalFacets {
    let cardinality = |is_finite| if is_finite { Cardinality::Finite } else { Cardinality::CountablyInfinite };
    match base_type.variety() {
        Some(Variety::Atomic) => {
            let has_lower_bound = facets.min_inclusive().or(facets.min_exclusive()).is_some();
            let has_upper_bound = facets.max_inclusive().or(facets.max_exclusive()).is_some();
            let bounded = has_lower_bound && has_upper_bound;
            let limits_length = facets.length().or(facets.max_length()).or(facets.total_digits()).is_some();
            let has_steps = facets.fraction_digits().is_some() || base_type.primitive().is_some_and(counts_days);
            FundamentalFacets {
                bounded,
                cardinality: cardinality(base.cardinality == Cardinality::Finite || limits_length || bounded && has_steps),
                ..base
            }
        }
        Some(Variety::List) => {
            let limits_length = facets.length().is_some() || facets.min_length().and(facets.max_length()).is_some();
            let has_finite_items = base_type.item_type().and_then(|item_type| item_type.cardinality()) == Some(Cardinality::Finite);
            FundamentalFacets {
                cardinality: cardinality(limits_length && has_finite_items),
                ..base
            }
        }
        Some(Variety::Union) | None => base,
    }
}

/// Those of a union of these member types.
///
/// Without a member type every statement about each of them is true, which gives an empty union the values here.
pub(super) fn of_union(member_types: &[SimpleType]) -> FundamentalFacets {
    let every = |holds: fn(&SimpleType) -> bool| member_types.iter().all(holds);
    let basic_members = BasicMembers::of(member_types);
    FundamentalFacets {
        ordered: match basic_members {
            BasicMembers::Of(primitive) => Datatype::from(primitive).ordered().unwrap_or(Ordered::Partial),
            BasicMembers::None | BasicMembers::Mixed if every(|member_type| member_type.ordered() == Some(Ordered::False)) => Ordered::False,
            BasicMembers::None | BasicMembers::Mixed => Ordered::Partial,
        },
        bounded: basic_members != BasicMembers::Mixed && every(|member_type| member_type.bounded() == Some(true)),
        cardinality: if every(|member_type| member_type.cardinality() == Some(Cardinality::Finite)) {
            Cardinality::Finite
        } else {
            Cardinality::CountablyInfinite
        },
        numeric: every(|member_type| member_type.numeric() == Some(true)),
    }
}

/// Whether two bounds leave finitely many values of the primitive datatype, because the smallest step in it is a day or
/// longer.
fn counts_days(primitive: Primitive) -> bool {
    match primitive {
        Primitive::Date | Primitive::GYearMonth | Primitive::GYear | Primitive::GMonthDay | Primitive::GDay | Primitive::GMonth => true,
        Primitive::String
        | Primitive::Boolean
        | Primitive::Decimal
        | Primitive::Float
        | Primitive::Double
        | Primitive::Duration
        | Primitive::DateTime
        | Primitive::Time
        | Primitive::HexBinary
        | Primitive::Base64Binary
        | Primitive::AnyUri
        | Primitive::QName
        | Primitive::Notation => false,
    }
}

/// The primitive datatypes of the basic members of a union (XSD 1.1 Part 2 section 2.4.1.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BasicMembers {
    /// There is no basic member.
    None,
    /// Each is atomic and has this primitive datatype.
    Of(Primitive),
    /// One is a list, or two have different primitive datatypes.
    Mixed,
}

impl BasicMembers {
    /// Those of a union of these member types.
    fn of(member_types: &[SimpleType]) -> BasicMembers {
        member_types.iter().fold(BasicMembers::None, |before, member_type| {
            let these = match member_type.variety() {
                Some(Variety::Union) => BasicMembers::of(member_type.member_types()),
                Some(Variety::Atomic | Variety::List) | None => member_type.primitive().map_or(BasicMembers::Mixed, BasicMembers::Of),
            };
            match (before, these) {
                (BasicMembers::None, members) | (members, BasicMembers::None) => members,
                (BasicMembers::Of(one), BasicMembers::Of(other)) if one == other => these,
                (BasicMembers::Of(_) | BasicMembers::Mixed, BasicMembers::Of(_) | BasicMembers::Mixed) => BasicMembers::Mixed,
            }
        })
    }
}
