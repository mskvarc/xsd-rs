//! The handle of a definition, its name and the text that names it.

use crate::{
    definition::{list_of, union_of},
    facet::{built, source},
};
use std::{
    collections::HashSet,
    hash::{BuildHasher, BuildHasherDefault, DefaultHasher},
};
use xsd_rs::{Datatype, SimpleType, definition::DefinitionErrorKind, error::ErrorKind, name::QName};

/// A whole number from 0 to 100, which has no name.
fn percentage() -> SimpleType {
    built(Datatype::Integer.restrict().min_inclusive(0).max_inclusive(100))
}

#[test]
fn type_2_a_definition_has_the_name_that_it_is_given() {
    let anonymous = percentage();
    assert_eq!(anonymous.expanded_name(), None);
    let named = anonymous.named("http://example.org/", "percentage").unwrap();
    assert_eq!(named.expanded_name(), QName::new("http://example.org/", "percentage").ok());
    assert_eq!(anonymous.expanded_name(), None);
    // The name makes a new definition with the same base type and the same facets.
    assert_ne!(named, anonymous);
    assert_eq!(named.base_type(), anonymous.base_type());
    assert_eq!(named.facets().max_inclusive(), anonymous.facets().max_inclusive());
    assert!(named.validate("100").is_ok() && named.validate("101").is_err());
    let local = named.named("", "share").unwrap();
    assert_eq!(local.expanded_name(), QName::new("", "share").ok());
    assert_eq!(built(named.restrict()).expanded_name(), None);
    // A built-in datatype under another name is a restriction of it without facets.
    let day = SimpleType::from(Datatype::Date).named("http://example.org/", "day").unwrap();
    assert_eq!(day.base_type(), Some(SimpleType::from(Datatype::Date)));
    assert_ne!(day, Datatype::Date);
    let tokens = SimpleType::from(Datatype::NmTokens).base_type().unwrap();
    let tokens = tokens.named("", "tokens").unwrap();
    assert_eq!((tokens.item_type(), tokens.validate("")), (Some(Datatype::NmToken.into()), Ok(())));

    for (namespace, local_part) in [("", "a b"), ("", ""), ("http://example.org/", "p:a"), ("\u{0}", "a")] {
        let error = anonymous.named(namespace, local_part).unwrap_err();
        assert_eq!((error.kind(), error.facet()), (DefinitionErrorKind::Name, None), "{namespace:?} {local_part:?}");
        assert_eq!(source(&error).kind(), ErrorKind::ValueSpace);
        assert!(error.is_violation());
    }
    let error = SimpleType::from(Datatype::AnySimpleType).named("", "a").unwrap_err();
    assert_eq!(error.kind(), DefinitionErrorKind::BaseType);
}

#[cfg(feature = "patterns")]
#[test]
fn type_4_the_nearest_built_in_datatype_is_above_the_definition() {
    let byte = built(Datatype::Byte.restrict().max_inclusive(100));
    let odd = built(byte.restrict().pattern("[0-9]*[13579]"));
    assert_eq!(odd.nearest_built_in(), Datatype::Byte);
    assert_eq!(built(Datatype::NmTokens.restrict().max_length(2)).nearest_built_in(), Datatype::NmTokens);
    for simple_type in [list_of(Datatype::Date), union_of([Datatype::Date]), built(list_of(&odd).restrict().length(1))] {
        assert_eq!(simple_type.nearest_built_in(), Datatype::AnySimpleType);
    }
    assert_eq!(odd.parse_typed("7").unwrap().nearest_built_in(), Datatype::Byte);
}

#[test]
fn type_5_two_definitions_built_alike_are_two_datatypes() {
    let (one, other) = (percentage(), percentage());
    let again = one.clone();
    assert_eq!((one == again, one == other), (true, false));
    assert_ne!(list_of(&one), list_of(&one));
    assert_ne!(union_of([&one]), union_of([&one]));
    // A map keeps two definitions apart by their hashes too.
    let hash = |simple_type: &SimpleType| BuildHasherDefault::<DefaultHasher>::default().hash_one(simple_type);
    assert_eq!(hash(&one), hash(&again));
    assert_ne!(hash(&one), hash(&other));
    assert_eq!(HashSet::from([one, other.clone(), again, other]).len(), 2);
}

#[cfg(feature = "patterns")]
#[test]
fn type_6_a_definition_is_written_with_its_name_or_a_description() {
    let named = |simple_type: &SimpleType, name| simple_type.named("http://example.org/", name).unwrap();
    let anonymous = percentage();
    let share = named(&anonymous, "share");
    let day_or_year = union_of([Datatype::Date, Datatype::GYear]);
    for (simple_type, text) in [
        (share.clone(), "{http://example.org/}share"),
        (anonymous.named("", "share").unwrap(), "share"),
        (anonymous.clone(), "restriction of xs:integer"),
        (built(anonymous.restrict().pattern("1")), "restriction of xs:integer"),
        (built(share.restrict()), "restriction of {http://example.org/}share"),
        (list_of(&anonymous), "list of a restriction of xs:integer"),
        (
            built(list_of(&share).restrict().length(1)),
            "restriction of a list of {http://example.org/}share",
        ),
        (day_or_year.clone(), "union of xs:date and xs:gYear"),
        (
            union_of([Datatype::Date.into(), Datatype::GYear.into(), share.clone()]),
            "union of xs:date, xs:gYear and {http://example.org/}share",
        ),
        (
            union_of([anonymous.clone(), Datatype::Date.into(), Datatype::GYear.into()]),
            "union of 3 member types",
        ),
        (
            union_of([Datatype::Date.into(), anonymous.clone(), Datatype::GYear.into()]),
            "union of 3 member types",
        ),
        (
            union_of([Datatype::Date.into(), Datatype::GYear.into(), anonymous.clone()]),
            "union of 3 member types",
        ),
        (union_of([&share]), "union of {http://example.org/}share alone"),
        (union_of([&anonymous]), "union of 1 member type"),
        (union_of([&share, &anonymous]), "union of 2 member types"),
        (union_of([Datatype::Date; 4]), "union of 4 member types"),
        (union_of::<Datatype>([]), "union of 0 member types"),
        (built(day_or_year.restrict().pattern("1")), "restriction of a union of xs:date and xs:gYear"),
        (built(list_of(&anonymous).restrict().length(1)), "restriction of a list"),
        (built(built(list_of(Datatype::Date).restrict()).restrict()), "restriction of a list of xs:date"),
        (list_of(built(day_or_year.restrict())), "list of a restriction of a union"),
        (list_of(&day_or_year), "list of a union of xs:date and xs:gYear"),
        (
            built(SimpleType::from(Datatype::NmTokens).base_type().unwrap().restrict()),
            "restriction of a list of xs:NMTOKEN",
        ),
    ] {
        assert_eq!(simple_type.to_string(), text);
    }
}

#[test]
fn an_error_has_the_article_of_the_datatype() {
    let text = |namespace, name| {
        let simple_type = percentage().named(namespace, name).unwrap();
        simple_type.validate("101").unwrap_err().to_string()
    };
    let reason = ", because the largest value is 100";
    assert_eq!(text("http://example.org/", "age"), ["not a {http://example.org/}age", reason].concat());
    assert_eq!(text("", "age"), ["not an age", reason].concat());
    assert_eq!(text("", "Share"), ["not a Share", reason].concat());
}

#[test]
fn an_error_describes_a_datatype_without_a_name() {
    let message = |simple_type: &SimpleType, literal| simple_type.parse(literal).unwrap_err().to_string();
    let day = built(Datatype::Date.restrict());
    for (simple_type, literal, text) in [
        (
            percentage(),
            "101",
            "not allowed by a restriction of xs:integer, because the largest value is 100",
        ),
        (
            day.clone(),
            "2002-02-30",
            "not allowed by a restriction of xs:date at byte 8, because February 2002 has 28 days",
        ),
        (
            day,
            "9999999999-01-01",
            "unsupported by a restriction of xs:date, because the year does not fit 32 bits",
        ),
        (
            union_of([Datatype::Date, Datatype::GYear]),
            "a",
            "not allowed by a union of xs:date and xs:gYear, because no member type of the union accepts the literal",
        ),
        (
            list_of(percentage()),
            "1 101",
            "not allowed by a restriction of xs:integer in the item at byte 2, because the largest value is 100",
        ),
    ] {
        assert_eq!(message(&simple_type, literal), text);
    }
}
