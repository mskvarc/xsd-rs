//! What the error of a definition tells its author.

use crate::{
    definition::{list_of, union_of},
    facet::{built, names, refusal},
};
use xsd_rs::{
    Datatype,
    SimpleType,
    facet::{ExplicitTimezone, FacetKind, WhiteSpace},
    numeric::Decimal,
};

#[test]
fn err_10_a_message_has_the_base_type_the_place_and_the_reason() {
    let hundred = built(Datatype::Integer.restrict().min_inclusive(5).max_inclusive(100));
    let named = hundred.named("http://example.org/", "count").unwrap();
    let numbers = list_of(Datatype::Integer);
    let either = union_of([Datatype::Integer, Datatype::Date]);
    for (error, message) in [
        (
            refusal(Datatype::Integer.restrict().max_inclusive("1O0")),
            "the facet maxInclusive of a restriction of xs:integer is refused at byte 1, because an integer is written with digits alone, after an optional sign",
        ),
        (
            refusal(Datatype::Date.restrict().max_inclusive("2025-02-30")),
            "the facet maxInclusive of a restriction of xs:date is refused at byte 8, because February 2025 has 28 days",
        ),
        (
            refusal(Datatype::String.restrict().max_inclusive(5)),
            "the facet maxInclusive of a restriction of xs:string is refused, because the base type does not allow it",
        ),
        (
            refusal(hundred.restrict().enumeration(["7", "101"])),
            "enumerated value 2 of a restriction of xs:integer is refused, because in the base type the largest value is 100",
        ),
        (
            refusal(numbers.restrict().enumeration(["1 2", "1 x"])),
            "enumerated value 2 of a restriction of a list of xs:integer is refused at byte 2, because a digit is expected",
        ),
        (
            refusal(either.restrict().enumeration(["x"])),
            "the facet enumeration of a restriction of a union of xs:integer and xs:date is refused, because no member type of the union accepts the literal",
        ),
        (
            refusal(named.restrict().max_inclusive(200)),
            "the facet maxInclusive of a restriction of {http://example.org/}count is refused, because maxInclusive is 100 in the base type, and a restriction cannot allow more values",
        ),
        (
            refusal(Datatype::QName.restrict().enumeration(["p:a"])),
            "the facet enumeration of a restriction of xs:QName is undecided, because no context says whether the prefix is declared",
        ),
        (
            refusal(Datatype::QName.restrict_in(&names()).enumeration(["q:a"])),
            "the facet enumeration of a restriction of xs:QName is refused, because the prefix is not declared",
        ),
        (
            SimpleType::list_of(Datatype::NmTokens).unwrap_err(),
            "the item type, xs:NMTOKENS, is refused, because the items of a list are values of an atomic datatype or of a union of such",
        ),
        (
            SimpleType::list_of(&numbers).unwrap_err(),
            "the item type, a list of xs:integer, is refused, because the items of a list are values of an atomic datatype or of a union of such",
        ),
    ] {
        assert_eq!(error.to_string(), message);
    }
}

#[test]
fn err_10_a_message_has_the_value_that_the_base_type_gives_to_the_facet() {
    let step = |datatype: Datatype| datatype.restrict();
    let more = "a restriction cannot allow more values";
    let other = "a restriction cannot change that";
    let nothing = "no value would be left";
    let hundred = built(step(Datatype::Decimal).min_exclusive("0.5").max_exclusive(100));
    for (error, clause) in [
        (
            refusal(built(step(Datatype::Token).length(5)).restrict().length(6)),
            format!("length is 5 in the base type, and {other}"),
        ),
        (
            refusal(built(step(Datatype::Token).min_length(5)).restrict().min_length(3)),
            format!("minLength is 5 in the base type, and {more}"),
        ),
        (
            refusal(built(step(Datatype::Token).max_length(5)).restrict().max_length(9)),
            format!("maxLength is 5 in the base type, and {more}"),
        ),
        (
            refusal(step(Datatype::Token).white_space(WhiteSpace::Replace)),
            format!("whiteSpace is collapse in the base type, and {more}"),
        ),
        (
            refusal(step(Datatype::Byte).max_inclusive(300)),
            format!("maxInclusive is 127 in the base type, and {more}"),
        ),
        (
            refusal(hundred.restrict().max_inclusive(100)),
            format!("maxExclusive is 100 in the base type, and {more}"),
        ),
        (
            refusal(hundred.restrict().min_inclusive(0)),
            format!("minExclusive is 0.5 in the base type, and {more}"),
        ),
        (
            refusal(hundred.restrict().max_inclusive(0)),
            format!("minExclusive is 0.5 in the base type, and {nothing}"),
        ),
        (
            refusal(built(step(Datatype::Decimal).total_digits(5)).restrict().total_digits(6)),
            format!("totalDigits is 5 in the base type, and {more}"),
        ),
        (
            refusal(built(step(Datatype::Decimal).fraction_digits(2)).restrict().fraction_digits(3)),
            format!("fractionDigits is 2 in the base type, and {more}"),
        ),
        (
            refusal(
                built(step(Datatype::Date).explicit_timezone(ExplicitTimezone::Required))
                    .restrict()
                    .explicit_timezone(ExplicitTimezone::Optional),
            ),
            format!("explicitTimezone is required in the base type, and {other}"),
        ),
        (
            refusal(
                built(step(Datatype::Decimal).max_inclusive(100).fix(FacetKind::MaxInclusive))
                    .restrict()
                    .max_inclusive(Decimal::from(50)),
            ),
            String::from("the base type fixes the value 100"),
        ),
    ] {
        let message = error.to_string();
        assert_eq!(message.split_once(", because ").map(|(_, clause)| clause), Some(clause.as_str()));
    }
}

#[test]
fn a_message_names_the_limit_of_nesting_that_is_exceeded() {
    let deep = [&"(".repeat(25), "a", &")".repeat(25)].concat();
    let error = refusal(Datatype::Token.restrict().pattern(&deep));
    let message = "the facet pattern of a restriction of xs:token is unsupported, because a regular expression nests at most 24 levels";
    assert_eq!(error.to_string(), message);
    let union = (0..64).fold(SimpleType::from(Datatype::String), |inner, _| SimpleType::union_of([inner]).unwrap());
    let error = refusal(union.restrict().assertion("1"));
    let message = error.to_string();
    let clause = "a test has at most 64 levels, and the lists and unions around the assertion and in its base type count as well";
    assert!(message.ends_with(&format!(" is unsupported, because {clause}")), "{message}");
    assert!(message.starts_with("the facet assertions of a restriction of "), "{message}");
    let mut datatype = SimpleType::from(Datatype::Integer);
    for _ in 0..256 {
        datatype = built(datatype.restrict());
    }
    let message = "the definition is unsupported, because a definition can stand on at most 256 others, and an assertion has at most 64 levels with the lists and unions around it";
    assert_eq!(refusal(datatype.restrict()).to_string(), message);
    assert_eq!(SimpleType::list_of(&datatype).unwrap_err().to_string(), message);
}
