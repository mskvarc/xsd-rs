//! Chains of restrictions, compared with a model that has one facet at a time.

use crate::generator::Random;
use xsd_rs::{
    Datatype,
    SimpleType,
    definition::Restriction,
    error::ErrorKind,
    facet::{ExplicitTimezone, FacetKind, WhiteSpace},
};

/// The order in which an error names the facets.
const ORDER: [FacetKind; 13] = [
    FacetKind::WhiteSpace,
    FacetKind::Pattern,
    FacetKind::ExplicitTimezone,
    FacetKind::Length,
    FacetKind::MinLength,
    FacetKind::MaxLength,
    FacetKind::Enumeration,
    FacetKind::MaxInclusive,
    FacetKind::MaxExclusive,
    FacetKind::MinExclusive,
    FacetKind::MinInclusive,
    FacetKind::TotalDigits,
    FacetKind::FractionDigits,
];

/// The primitive datatypes, and literals of each that its facets tell apart.
const LITERALS: [(Datatype, &[&str]); 7] = [
    (Datatype::String, &["", "a", "ab", "abc", " ab", "a  b", "a\tb", "abcd", "0", "12"]),
    (Datatype::AnyUri, &["", "a", "ab", "a b", " a", "abcd", "%41", "0"]),
    (Datatype::HexBinary, &["", "0F", "0f", "0F0F", "00", "0F0F0F", "0f0f0f0f"]),
    (
        Datatype::Decimal,
        &["0", "-0.0", "1", "+1", "01.50", "1.5", "-1.25", "12", "99.99", "-100", "1000"],
    ),
    (Datatype::Double, &["0", "-0", "NaN", "INF", "-INF", "1", "1e0", "-1.5", "1E300"]),
    (Datatype::Duration, &["P1M", "P30D", "P31D", "P0D", "P1Y", "P12M", "-P1D", "PT24H"]),
    (
        Datatype::Date,
        &["2002-10-10", "2002-10-10Z", "2002-10-11", "2002-10-11+14:00", "2001-01-01", "2010-12-31Z"],
    ),
];

/// The expressions of the patterns.
const PATTERNS: [&str; 6] = ["[^ ]*", "[0-9.]*", ".{0,4}", "[^+]*", ".*[^0]", "[a-c]*"];

/// One facet with its value.
#[derive(Clone, Debug)]
enum Given {
    /// `length`, `minLength`, `maxLength`, `totalDigits` or `fractionDigits`.
    Number(FacetKind, u64),
    /// One of the four bounds.
    Bound(FacetKind, &'static str),
    /// One pattern.
    Pattern(&'static str),
    /// The enumerated values.
    Enumeration(Vec<&'static str>),
    /// `whiteSpace`.
    WhiteSpace(WhiteSpace),
    /// `explicitTimezone`.
    ExplicitTimezone(ExplicitTimezone),
}

impl Given {
    /// Any facet with a value of the datatype.
    fn new(random: &mut Random, literals: &[&'static str]) -> Given {
        let mut literal = || literals[random.below(literals.len())];
        let (first, second) = (literal(), literal());
        let number = random.below(5) as u64;
        match random.below(13) {
            0 => Given::Number(FacetKind::Length, number),
            1 => Given::Number(FacetKind::MinLength, number),
            2 => Given::Number(FacetKind::MaxLength, number),
            3 => Given::Number(FacetKind::TotalDigits, 1 + number),
            4 => Given::Number(FacetKind::FractionDigits, number),
            5 => Given::Bound(FacetKind::MaxInclusive, first),
            6 => Given::Bound(FacetKind::MaxExclusive, first),
            7 => Given::Bound(FacetKind::MinExclusive, first),
            8 => Given::Bound(FacetKind::MinInclusive, first),
            9 => Given::Enumeration(vec![first, second]),
            10 => Given::WhiteSpace([WhiteSpace::Preserve, WhiteSpace::Replace, WhiteSpace::Collapse][random.below(3)]),
            11 => Given::ExplicitTimezone([ExplicitTimezone::Optional, ExplicitTimezone::Required, ExplicitTimezone::Prohibited][random.below(3)]),
            _ => Given::Pattern(PATTERNS[random.below(PATTERNS.len())]),
        }
    }

    /// The facet.
    fn kind(&self) -> FacetKind {
        match self {
            Given::Number(kind, _) | Given::Bound(kind, _) => *kind,
            Given::Pattern(_) => FacetKind::Pattern,
            Given::Enumeration(_) => FacetKind::Enumeration,
            Given::WhiteSpace(_) => FacetKind::WhiteSpace,
            Given::ExplicitTimezone(_) => FacetKind::ExplicitTimezone,
        }
    }

    /// The step with this facet.
    fn give(&self, step: Restriction<'static>) -> Restriction<'static> {
        match self {
            Given::Number(FacetKind::Length, number) => step.length(*number),
            Given::Number(FacetKind::MinLength, number) => step.min_length(*number),
            Given::Number(FacetKind::MaxLength, number) => step.max_length(*number),
            Given::Number(FacetKind::TotalDigits, number) => step.total_digits(*number),
            Given::Number(FacetKind::FractionDigits, number) => step.fraction_digits(*number),
            Given::Bound(FacetKind::MaxInclusive, bound) => step.max_inclusive(*bound),
            Given::Bound(FacetKind::MaxExclusive, bound) => step.max_exclusive(*bound),
            Given::Bound(FacetKind::MinExclusive, bound) => step.min_exclusive(*bound),
            Given::Bound(FacetKind::MinInclusive, bound) => step.min_inclusive(*bound),
            Given::Number(kind, _) | Given::Bound(kind, _) => panic!("{kind} has another value"),
            Given::Pattern(pattern) => step.pattern(pattern),
            Given::Enumeration(values) => step.enumeration(values),
            Given::WhiteSpace(white_space) => step.white_space(*white_space),
            Given::ExplicitTimezone(explicit_timezone) => step.explicit_timezone(*explicit_timezone),
        }
    }
}

/// A chain of up to four restrictions of a primitive datatype, and each of its facets as a restriction of its own.
///
/// A facet that the datatype so far does not take is left out, so every chain can be made. Two patterns of one step are
/// alternatives, so each step has one at most.
fn chain(random: &mut Random, datatype: Datatype, literals: &[&'static str]) -> (SimpleType, Vec<(FacetKind, SimpleType)>) {
    let (mut simple_type, mut alone) = (SimpleType::from(datatype), Vec::new());
    for _ in 0..=random.below(4) {
        let (mut step, mut given) = (simple_type.restrict(), Vec::new());
        for _ in 0..=random.below(3) {
            let facet = Given::new(random, literals);
            let next = facet.give(step.clone());
            if given.iter().all(|other: &Given| other.kind() != facet.kind()) && next.clone().build().is_ok() {
                step = next;
                given.push(facet);
            }
        }
        simple_type = step.build().unwrap();
        alone.extend(given.iter().map(|facet| (facet.kind(), facet.give(datatype.restrict()).build().unwrap())));
    }
    (simple_type, alone)
}

#[test]
fn fac_7_a_chain_of_restrictions_accepts_what_each_facet_accepts() {
    let mut random = Random::new(0x2545_f491_4f6c_dd1d);
    let (mut accepted, mut refused) = (0, [0; ORDER.len()]);
    for _ in 0..4_000 {
        let (datatype, literals) = LITERALS[random.below(LITERALS.len())];
        let (simple_type, alone) = chain(&mut random, datatype, literals);
        for literal in literals {
            let refusing = |kind: &FacetKind| alone.iter().any(|(facet, single)| facet == kind && single.validate(literal).is_err());
            let expected = ORDER.iter().position(refusing);
            let answer = simple_type.validate(literal);
            let place = |error: &xsd_rs::Error| ORDER.iter().position(|kind| Some(*kind) == error.facet());
            assert_eq!(answer.as_ref().err().and_then(place), expected, "{literal:?} under {:?}", simple_type.facets());
            assert_eq!(answer.is_ok(), expected.is_none(), "{literal:?} under {:?}", simple_type.facets());
            let value = datatype.parse(literal).unwrap();
            match expected {
                None => {
                    accepted += 1;
                    assert!(simple_type.parse(literal).unwrap().identical(&value));
                    assert_ne!(simple_type.contains(&value), Ok(false), "{literal:?} under {:?}", simple_type.facets());
                }
                Some(place) => {
                    refused[place] += 1;
                    assert_eq!(simple_type.parse(literal).unwrap_err().kind(), ErrorKind::Facet);
                    // A facet of values refuses the value too, unless a pattern refuses the literal before it.
                    if place > 1 {
                        assert_eq!(simple_type.contains(&value), Ok(false), "{literal:?} under {:?}", simple_type.facets());
                    }
                }
            }
        }
    }
    assert!(
        accepted > 5_000 && refused.iter().all(|count| *count > 50),
        "{accepted} accepted and {refused:?} refused"
    );
}
