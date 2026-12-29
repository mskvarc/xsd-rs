//! The table of the 49 built-in datatypes. Everything else that the crate says about them comes from it.

use crate::{
    Datatype,
    Primitive,
    facet::{
        Cardinality,
        ExplicitTimezone,
        FacetKind,
        Facets,
        Ordered,
        Variety,
        WhiteSpace,
        built_in::{BuiltInFacet, DAY_TIME_DURATION, INTEGER, LANGUAGE, NAME, NC_NAME, NM_TOKEN, YEAR_MONTH_DURATION},
        fundamental::FundamentalFacets,
    },
};
use iri_rs::{Iri, iri};

/// What the Recommendation says about one built-in datatype, without its constraining facets.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Entry {
    /// The local name.
    pub(super) name: &'static str,
    /// The IRI, which ends in the local name.
    pub(super) iri: Iri<&'static str>,
    /// The nearest base type that is built in. `None` for `xs:anySimpleType`.
    pub(super) base_type: Option<Datatype>,
    /// What the values are made of.
    shape: Shape,
    /// The fundamental facets. `None` for the two special datatypes.
    pub(crate) fundamental: Option<FundamentalFacets>,
}

/// The constraining facets of one built-in datatype, those that it inherits included.
pub(super) struct ConstrainingFacets {
    /// The facets.
    pub(super) facets: Facets,
    /// The IRI for the use of each facet in the datatype (XSD 1.1 Part 2 section 3).
    pub(super) usages: &'static [(FacetKind, Iri<&'static str>)],
}

/// What the values of a built-in datatype are made of (XSD 1.1 Part 2 section 4.1.1).
#[derive(Clone, Copy, Debug)]
enum Shape {
    /// The atomic values and the lists of `xs:anySimpleType`, which has no variety.
    Any,
    /// The values of every primitive datatype, as in `xs:anyAtomicType`.
    AnyAtomic,
    /// Values of this primitive datatype.
    Atomic(Primitive),
    /// Sequences of values of this datatype.
    List(Datatype),
}

/// The facets of the texts, the octets and the names.
const UNORDERED: FundamentalFacets = FundamentalFacets {
    ordered: Ordered::False,
    bounded: false,
    cardinality: Cardinality::CountablyInfinite,
    numeric: false,
};

/// The facets of the lists without a facet that makes them finite.
pub(crate) const LIST: FundamentalFacets = UNORDERED;

/// The facets of `xs:boolean`.
const TWO_VALUES: FundamentalFacets = FundamentalFacets {
    cardinality: Cardinality::Finite,
    ..UNORDERED
};

/// The facets of the dates, the times and the durations.
const TEMPORAL: FundamentalFacets = FundamentalFacets {
    ordered: Ordered::Partial,
    ..UNORDERED
};

/// The facets of `xs:float` and `xs:double`.
const FLOATING_POINT: FundamentalFacets = FundamentalFacets {
    ordered: Ordered::Partial,
    bounded: true,
    cardinality: Cardinality::Finite,
    numeric: true,
};

/// The facets of the decimals and of the integers without two bounds.
const NUMBER: FundamentalFacets = FundamentalFacets {
    ordered: Ordered::Total,
    bounded: false,
    cardinality: Cardinality::CountablyInfinite,
    numeric: true,
};

/// The facets of the integers with two bounds.
const BOUNDED: FundamentalFacets = FundamentalFacets {
    bounded: true,
    cardinality: Cardinality::Finite,
    ..NUMBER
};

/// Writes [`entry`] and [`constraining_facets`] from one row for each datatype.
///
/// The row of an atomic datatype has its name, its base type, its primitive datatype, its fundamental facets, its `whiteSpace`
/// and then its other constraining facets, those that it inherits included. The row of a list has its name and the datatype of its
/// items, because the rest is the same for all lists.
macro_rules! registry {
    (
        special { $($special:ident $special_name:literal $special_base:expr, $shape:ident;)* }
        atomic {
            $($atomic:ident $atomic_name:literal from $base:ident, $primitive:ident, $fundamental:ident, $white_space:ident
                $(, $facet:ident($value:expr))*;)*
        }
        list { $($list:ident $list_name:literal of $item:ident;)* }
    ) => {
        /// The entry of a datatype.
        #[inline]
        pub(crate) const fn entry(datatype: Datatype) -> &'static Entry {
            match datatype {
                $(Datatype::$special => const {
                    &Entry {
                        name: $special_name,
                        iri: registry!(iri $special_name),
                        base_type: $special_base,
                        shape: Shape::$shape,
                        fundamental: None,
                    }
                },)*
                $(Datatype::$atomic => const {
                    &Entry {
                        name: $atomic_name,
                        iri: registry!(iri $atomic_name),
                        base_type: Some(Datatype::$base),
                        shape: Shape::Atomic(Primitive::$primitive),
                        fundamental: Some($fundamental),
                    }
                },)*
                $(Datatype::$list => const {
                    &Entry {
                        name: $list_name,
                        iri: registry!(iri $list_name),
                        base_type: Some(Datatype::AnySimpleType),
                        shape: Shape::List(Datatype::$item),
                        fundamental: Some(LIST),
                    }
                },)*
            }
        }

        /// The constraining facets of a datatype. The function is not `#[inline]`, so a program holds each [`Facets`] once.
        pub(super) fn constraining_facets(datatype: Datatype) -> &'static ConstrainingFacets {
            match datatype {
                $(Datatype::$special => const { &ConstrainingFacets { facets: Facets::NONE, usages: &[] } },)*
                $(Datatype::$atomic => const {
                    &ConstrainingFacets {
                        facets: Facets::built_in(Some(Primitive::$primitive), WhiteSpace::$white_space, &[$(BuiltInFacet::$facet($value)),*]),
                        usages: &[registry!(usage $atomic_name WhiteSpace), $(registry!(usage $atomic_name $facet)),*],
                    }
                },)*
                $(Datatype::$list => const {
                    &ConstrainingFacets {
                        facets: Facets::built_in(None, WhiteSpace::Collapse, &[BuiltInFacet::MinLength(1)]),
                        usages: &[registry!(usage $list_name WhiteSpace), registry!(usage $list_name MinLength)],
                    }
                },)*
            }
        }
    };
    (iri $name:literal) => {
        iri!(concat!("http://www.w3.org/2001/XMLSchema#", $name))
    };
    (usage $datatype:literal $facet:ident) => {
        (FacetKind::$facet, iri!(concat!("http://www.w3.org/2001/XMLSchema#", $datatype, ".", registry!(name $facet))))
    };
    (name WhiteSpace) => { "whiteSpace" };
    (name Pattern) => { "pattern" };
    (name MinLength) => { "minLength" };
    (name FractionDigits) => { "fractionDigits" };
    (name MaxInclusive) => { "maxInclusive" };
    (name MinInclusive) => { "minInclusive" };
    (name ExplicitTimezone) => { "explicitTimezone" };
}

registry! {
    special {
        AnySimpleType "anySimpleType" None, Any;
        AnyAtomicType "anyAtomicType" Some(Datatype::AnySimpleType), AnyAtomic;
    }
    atomic {
        String "string" from AnyAtomicType, String, UNORDERED, Preserve;
        Boolean "boolean" from AnyAtomicType, Boolean, TWO_VALUES, Collapse;
        Decimal "decimal" from AnyAtomicType, Decimal, NUMBER, Collapse;
        Float "float" from AnyAtomicType, Float, FLOATING_POINT, Collapse;
        Double "double" from AnyAtomicType, Double, FLOATING_POINT, Collapse;
        Duration "duration" from AnyAtomicType, Duration, TEMPORAL, Collapse;
        DateTime "dateTime" from AnyAtomicType, DateTime, TEMPORAL, Collapse, ExplicitTimezone(ExplicitTimezone::Optional);
        Time "time" from AnyAtomicType, Time, TEMPORAL, Collapse, ExplicitTimezone(ExplicitTimezone::Optional);
        Date "date" from AnyAtomicType, Date, TEMPORAL, Collapse, ExplicitTimezone(ExplicitTimezone::Optional);
        GYearMonth "gYearMonth" from AnyAtomicType, GYearMonth, TEMPORAL, Collapse, ExplicitTimezone(ExplicitTimezone::Optional);
        GYear "gYear" from AnyAtomicType, GYear, TEMPORAL, Collapse, ExplicitTimezone(ExplicitTimezone::Optional);
        GMonthDay "gMonthDay" from AnyAtomicType, GMonthDay, TEMPORAL, Collapse, ExplicitTimezone(ExplicitTimezone::Optional);
        GDay "gDay" from AnyAtomicType, GDay, TEMPORAL, Collapse, ExplicitTimezone(ExplicitTimezone::Optional);
        GMonth "gMonth" from AnyAtomicType, GMonth, TEMPORAL, Collapse, ExplicitTimezone(ExplicitTimezone::Optional);
        HexBinary "hexBinary" from AnyAtomicType, HexBinary, UNORDERED, Collapse;
        Base64Binary "base64Binary" from AnyAtomicType, Base64Binary, UNORDERED, Collapse;
        AnyUri "anyURI" from AnyAtomicType, AnyUri, UNORDERED, Collapse;
        QName "QName" from AnyAtomicType, QName, UNORDERED, Collapse;
        Notation "NOTATION" from AnyAtomicType, Notation, UNORDERED, Collapse;
        NormalizedString "normalizedString" from String, String, UNORDERED, Replace;
        Token "token" from NormalizedString, String, UNORDERED, Collapse;
        Language "language" from Token, String, UNORDERED, Collapse, Pattern(&LANGUAGE);
        NmToken "NMTOKEN" from Token, String, UNORDERED, Collapse, Pattern(&NM_TOKEN);
        Name "Name" from Token, String, UNORDERED, Collapse, Pattern(&NAME);
        NcName "NCName" from Name, String, UNORDERED, Collapse, Pattern(&NC_NAME);
        Id "ID" from NcName, String, UNORDERED, Collapse, Pattern(&NC_NAME);
        IdRef "IDREF" from NcName, String, UNORDERED, Collapse, Pattern(&NC_NAME);
        Entity "ENTITY" from NcName, String, UNORDERED, Collapse, Pattern(&NC_NAME);
        Integer "integer" from Decimal, Decimal, NUMBER, Collapse, Pattern(&INTEGER), FractionDigits(0);
        NonPositiveInteger "nonPositiveInteger" from Integer, Decimal, NUMBER, Collapse,
            Pattern(&INTEGER), FractionDigits(0), MaxInclusive(0);
        NegativeInteger "negativeInteger" from NonPositiveInteger, Decimal, NUMBER, Collapse,
            Pattern(&INTEGER), FractionDigits(0), MaxInclusive(-1);
        Long "long" from Integer, Decimal, BOUNDED, Collapse,
            Pattern(&INTEGER), FractionDigits(0), MaxInclusive(i64::MAX as i128), MinInclusive(i64::MIN as i128);
        Int "int" from Long, Decimal, BOUNDED, Collapse,
            Pattern(&INTEGER), FractionDigits(0), MaxInclusive(i32::MAX as i128), MinInclusive(i32::MIN as i128);
        Short "short" from Int, Decimal, BOUNDED, Collapse,
            Pattern(&INTEGER), FractionDigits(0), MaxInclusive(i16::MAX as i128), MinInclusive(i16::MIN as i128);
        Byte "byte" from Short, Decimal, BOUNDED, Collapse,
            Pattern(&INTEGER), FractionDigits(0), MaxInclusive(i8::MAX as i128), MinInclusive(i8::MIN as i128);
        NonNegativeInteger "nonNegativeInteger" from Integer, Decimal, NUMBER, Collapse,
            Pattern(&INTEGER), FractionDigits(0), MinInclusive(0);
        UnsignedLong "unsignedLong" from NonNegativeInteger, Decimal, BOUNDED, Collapse,
            Pattern(&INTEGER), FractionDigits(0), MaxInclusive(u64::MAX as i128), MinInclusive(0);
        UnsignedInt "unsignedInt" from UnsignedLong, Decimal, BOUNDED, Collapse,
            Pattern(&INTEGER), FractionDigits(0), MaxInclusive(u32::MAX as i128), MinInclusive(0);
        UnsignedShort "unsignedShort" from UnsignedInt, Decimal, BOUNDED, Collapse,
            Pattern(&INTEGER), FractionDigits(0), MaxInclusive(u16::MAX as i128), MinInclusive(0);
        UnsignedByte "unsignedByte" from UnsignedShort, Decimal, BOUNDED, Collapse,
            Pattern(&INTEGER), FractionDigits(0), MaxInclusive(u8::MAX as i128), MinInclusive(0);
        PositiveInteger "positiveInteger" from NonNegativeInteger, Decimal, NUMBER, Collapse,
            Pattern(&INTEGER), FractionDigits(0), MinInclusive(1);
        YearMonthDuration "yearMonthDuration" from Duration, Duration, TEMPORAL, Collapse, Pattern(&YEAR_MONTH_DURATION);
        DayTimeDuration "dayTimeDuration" from Duration, Duration, TEMPORAL, Collapse, Pattern(&DAY_TIME_DURATION);
        DateTimeStamp "dateTimeStamp" from DateTime, DateTime, TEMPORAL, Collapse, ExplicitTimezone(ExplicitTimezone::Required);
    }
    list {
        NmTokens "NMTOKENS" of NmToken;
        IdRefs "IDREFS" of IdRef;
        Entities "ENTITIES" of Entity;
    }
}

impl Entry {
    /// The primitive datatype of the values. `None` for the special datatypes and the lists.
    pub(super) const fn primitive(&self) -> Option<Primitive> {
        match self.shape {
            Shape::Atomic(primitive) => Some(primitive),
            Shape::Any | Shape::AnyAtomic | Shape::List(_) => None,
        }
    }

    /// The variety. `None` for `xs:anySimpleType`.
    pub(super) const fn variety(&self) -> Option<Variety> {
        match self.shape {
            Shape::Any => None,
            Shape::AnyAtomic | Shape::Atomic(_) => Some(Variety::Atomic),
            Shape::List(_) => Some(Variety::List),
        }
    }

    /// The datatype of the items of a list. `None` for every other datatype.
    pub(super) const fn item_type(&self) -> Option<Datatype> {
        match self.shape {
            Shape::List(item_type) => Some(item_type),
            Shape::Any | Shape::AnyAtomic | Shape::Atomic(_) => None,
        }
    }
}
