//! The constraining facets of the built-in datatypes (XSD 1.1 Part 2 sections 3.2 to 3.4).

use crate::{
    Primitive,
    Value,
    facet::{
        ExplicitTimezone,
        FacetKind,
        Facets,
        Pattern,
        WhiteSpace,
        bounds::{BoundValue, Bounds},
        checks::Checks,
        digits::Digits,
        facet_set::FacetSet,
        fixable_facets::FixableFacets,
        length::Lengths,
        pattern::Patterns,
    },
    numeric::Decimal,
};

/// A facet of a built-in datatype. Every datatype has `whiteSpace`, which is not among these.
#[derive(Clone, Copy)]
pub(crate) enum BuiltInFacet {
    /// `pattern`, with an expression for each derivation step that has one.
    Pattern(&'static [Pattern]),
    /// `minLength`.
    MinLength(u64),
    /// `fractionDigits`, which is fixed.
    FractionDigits(u64),
    /// `maxInclusive`, an integer.
    MaxInclusive(i128),
    /// `minInclusive`, an integer.
    MinInclusive(i128),
    /// `explicitTimezone`, which is fixed when it is `required`.
    ExplicitTimezone(ExplicitTimezone),
}

/// The pattern of `xs:language`.
pub(crate) static LANGUAGE: [Pattern; 1] = [Pattern::built_in("[a-zA-Z]{1,8}(-[a-zA-Z0-9]{1,8})*")];

/// The pattern of `xs:NMTOKEN`.
pub(crate) static NM_TOKEN: [Pattern; 1] = [Pattern::built_in(r"\c+")];

/// The pattern of `xs:Name`.
pub(crate) static NAME: [Pattern; 1] = [Pattern::built_in(r"\i\c*")];

/// The patterns of `xs:NCName`, of which the first is that of `xs:Name`.
pub(crate) static NC_NAME: [Pattern; 2] = [Pattern::built_in(r"\i\c*"), Pattern::built_in(r"[\i-[:]][\c-[:]]*")];

/// The pattern of `xs:integer`.
pub(crate) static INTEGER: [Pattern; 1] = [Pattern::built_in(r"[\-+]?[0-9]+")];

/// The pattern of `xs:yearMonthDuration`.
pub(crate) static YEAR_MONTH_DURATION: [Pattern; 1] = [Pattern::built_in("[^DT]*")];

/// The pattern of `xs:dayTimeDuration`.
pub(crate) static DAY_TIME_DURATION: [Pattern; 1] = [Pattern::built_in("[^YM]*(T.*)?")];

/// A bound of an integer datatype.
const fn bound(number: Option<i128>) -> Option<BoundValue> {
    match number {
        Some(number) => Some(BoundValue::BuiltIn(Value::Decimal(Decimal::from_integer(number < 0, number.unsigned_abs())))),
        None => None,
    }
}

impl Facets {
    /// The facets of a built-in datatype. `primitive` is `None` for a list.
    pub(crate) const fn built_in(primitive: Option<Primitive>, white_space: WhiteSpace, mut facets: &[BuiltInFacet]) -> Facets {
        // `whiteSpace` is fixed for every datatype but the texts (XSD 1.1 Part 2 section 4.3.6).
        let mut fixed = match primitive {
            Some(Primitive::String) => FacetSet::NONE,
            Some(_) | None => FacetSet::NONE.with(FacetKind::WhiteSpace),
        };
        let mut patterns: &[Pattern] = &[];
        let (mut lengths, mut digits) = (Lengths::NONE, Digits::NONE);
        let (mut max_inclusive, mut min_inclusive) = (None, None);
        let mut explicit_timezone = None;
        while let [facet, rest @ ..] = facets {
            match *facet {
                BuiltInFacet::Pattern(expressions) => patterns = expressions,
                BuiltInFacet::MinLength(length) => lengths.min_length = Some(length),
                BuiltInFacet::FractionDigits(count) => {
                    digits.fraction = Some(count);
                    fixed = fixed.with(FacetKind::FractionDigits);
                }
                BuiltInFacet::MaxInclusive(number) => max_inclusive = Some(number),
                BuiltInFacet::MinInclusive(number) => min_inclusive = Some(number),
                BuiltInFacet::ExplicitTimezone(value) => {
                    explicit_timezone = Some(value);
                    if matches!(value, ExplicitTimezone::Required) {
                        fixed = fixed.with(FacetKind::ExplicitTimezone);
                    }
                }
            }
            facets = rest;
        }
        Facets {
            fixable: FixableFacets {
                white_space: Some(white_space),
                lengths,
                digits,
                bounds: Bounds::inclusive(bound(max_inclusive), bound(min_inclusive)),
                explicit_timezone,
                fixed,
            },
            patterns: Patterns::BuiltIn(patterns),
            checks: Checks::NONE,
        }
    }
}
