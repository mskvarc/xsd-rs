//! What an error says about a refused literal or value.

use xsd_rs::{
    Context,
    Datatype,
    Error,
    SimpleType,
    TypedValue,
    Value,
    error::{ErrorKind, Limit},
    facet::{ExplicitTimezone, FacetKind, WhiteSpace},
    name::{NcName, QName},
    numeric::{Decimal, Integer},
    temporal::{Date, DateTime, DateTimeStamp, Duration, Time},
    text::{Token, XmlString},
};

/// Texts outside the lexical space with the first byte after which no literal goes on, or the length of a text that
/// ends too early.
const PLACES: &[(Datatype, &str, usize)] = &[
    (Datatype::AnyAtomicType, "a\0", 1),
    (Datatype::String, "\u{e9}\0", 2),
    (Datatype::Boolean, "", 0),
    (Datatype::Boolean, "tru", 3),
    (Datatype::Boolean, "TRUE", 0),
    (Datatype::Boolean, "10", 1),
    (Datatype::Decimal, "", 0),
    (Datatype::Decimal, ".", 1),
    (Datatype::Decimal, "1e3", 1),
    (Datatype::Decimal, "1.2.3", 3),
    (Datatype::Integer, "1.0", 1),
    (Datatype::Integer, " 1", 0),
    (Datatype::Byte, "1x", 1),
    (Datatype::Float, "1e", 2),
    (Datatype::Double, "Inf", 1),
    (Datatype::Double, "+NaN", 1),
    (Datatype::Duration, "P", 1),
    (Datatype::Duration, "P1S", 2),
    (Datatype::Duration, "P1DT", 4),
    (Datatype::Duration, "PT.5S", 2),
    (Datatype::Duration, "PT1.S", 4),
    (Datatype::YearMonthDuration, "P1D", 2),
    (Datatype::DayTimeDuration, "P1M", 2),
    (Datatype::DateTime, "2002-10-10", 10),
    (Datatype::DateTime, "2002-10-10 12:00:00", 10),
    (Datatype::DateTime, "2002-10-10T24:00:01", 18),
    (Datatype::DateTime, "2002-10-10T12:00:60", 17),
    (Datatype::DateTime, "2002-10-10T12:00:00+14:01", 24),
    (Datatype::DateTime, "2002-10-10T12:00:00+15:00", 21),
    (Datatype::DateTimeStamp, "2002-10-10T12:00:00", 19),
    (Datatype::Time, "25:00:00", 1),
    (Datatype::Date, "2002-02-30", 8),
    (Datatype::Date, "2001-02-29", 9),
    (Datatype::Date, "2002-1-10", 6),
    (Datatype::Date, "202-10-10", 3),
    (Datatype::Date, "02002-10-10", 4),
    (Datatype::Date, "+2002-10-10", 0),
    (Datatype::Date, "2002-10-10T00:00:00", 10),
    (Datatype::GMonth, "--13", 3),
    (Datatype::GDay, "---32", 4),
    (Datatype::HexBinary, "0FB", 3),
    (Datatype::HexBinary, "0g", 1),
    (Datatype::Base64Binary, "AQ", 2),
    (Datatype::Base64Binary, "AR==", 2),
    (Datatype::Base64Binary, "AQ\nID", 2),
    (Datatype::NormalizedString, "a\tb", 1),
    (Datatype::Token, " a", 0),
    (Datatype::Token, "a  b", 2),
    (Datatype::Token, "a ", 2),
    (Datatype::Token, "\u{e9}\tb", 2),
    (Datatype::Language, "en_US", 2),
    (Datatype::Language, "abcdefghi", 8),
    (Datatype::Name, "1a", 0),
    (Datatype::NcName, "a:b", 1),
    (Datatype::QName, "a:", 2),
    (Datatype::QName, "a:b:c", 3),
];

/// The kind of an error, its place, and the datatype that it names.
fn facts(error: &Error) -> (ErrorKind, Option<usize>, Datatype) {
    (error.kind(), error.position(), error.simple_type().nearest_built_in())
}

#[test]
fn a_text_outside_the_lexical_space_is_lexical_with_its_place() {
    for (datatype, literal, position) in PLACES {
        let error = datatype.validate(literal).unwrap_err();
        assert_eq!(facts(&error), (ErrorKind::Lexical, Some(*position), *datatype), "{literal:?}");
        assert_eq!((error.facet(), error.limit(), error.is_violation()), (None, None, true));
        assert_eq!(datatype.parse(literal).unwrap_err(), error, "{literal:?} as {datatype}");
    }
}

#[test]
fn a_number_outside_the_range_of_its_datatype_is_lexical_without_a_place() {
    for (datatype, literal) in [
        (Datatype::Byte, "128"),
        (Datatype::UnsignedByte, "-1"),
        (Datatype::Long, "9223372036854775808"),
        (Datatype::UnsignedLong, "18446744073709551616"),
        (Datatype::NonNegativeInteger, "-1"),
        (Datatype::NegativeInteger, "-0"),
        (Datatype::PositiveInteger, "0"),
        (Datatype::NonPositiveInteger, "1"),
    ] {
        let error = datatype.validate(literal).unwrap_err();
        assert_eq!(facts(&error), (ErrorKind::Lexical, None, datatype), "{literal:?}");
    }
}

#[test]
fn a_fault_in_a_list_names_the_item_type_the_item_and_the_place_of_the_fault() {
    for (list, literal, position, item, named) in [
        (Datatype::NmTokens, "a b c,", 5, Some(4..6), Datatype::NmToken),
        (Datatype::IdRefs, "one two 3d", 8, Some(8..10), Datatype::IdRef),
        (Datatype::Entities, "a:b", 1, Some(0..3), Datatype::Entity),
        // No item stands where the list goes on.
        (Datatype::NmTokens, "", 0, None, Datatype::NmTokens),
        (Datatype::NmTokens, "a  b", 2, None, Datatype::NmTokens),
        (Datatype::IdRefs, "one two ", 8, None, Datatype::IdRefs),
    ] {
        let error = list.validate(literal).unwrap_err();
        assert_eq!(facts(&error), (ErrorKind::Lexical, Some(position), named), "{literal:?}");
        assert_eq!(error.item_range(), item, "{literal:?}");
    }
    let numbers = SimpleType::list_of(Datatype::Integer).unwrap();
    let error = numbers.validate("10 4x 3").unwrap_err();
    assert_eq!(
        (facts(&error), error.item_range()),
        ((ErrorKind::Lexical, Some(4), Datatype::Integer), Some(3..5))
    );
    // No single place in the item is at fault.
    let bytes = SimpleType::list_of(Datatype::Byte).unwrap();
    let error = bytes.validate("1 128").unwrap_err();
    assert_eq!((facts(&error), error.item_range()), ((ErrorKind::Lexical, None, Datatype::Byte), Some(2..5)));
}

#[test]
fn a_value_that_a_datatype_does_not_have_is_of_the_kind_value_space() {
    let number = Value::from(300);
    let text = Token::try_from(String::from("New  York")).unwrap_err();
    assert_eq!(text.input(), "New  York");
    for (error, position, datatype) in [
        (Date::new(2001, 2, 29).unwrap_err(), None, Datatype::Date),
        (Time::new(24, 0, 0).unwrap_err(), None, Datatype::Time),
        (Duration::from_months_and_seconds(1, -1).unwrap_err(), None, Datatype::Duration),
        (u8::try_from(&number).unwrap_err(), None, Datatype::UnsignedByte),
        (TypedValue::new(Datatype::Byte, number.clone()).unwrap_err(), None, Datatype::Byte),
        (Datatype::Date.canonical_text(&number).unwrap_err(), None, Datatype::Date),
        (Integer::try_from(Decimal::new(15, 1).unwrap()).unwrap_err(), None, Datatype::Integer),
        (
            DateTimeStamp::try_from(DateTime::new(2002, 10, 10, 12, 0, 0).unwrap()).unwrap_err(),
            None,
            Datatype::DateTimeStamp,
        ),
        (XmlString::try_from("a\0").unwrap_err(), Some(1), Datatype::String),
        (Error::from(text), Some(4), Datatype::Token),
        (QName::new("http://example.org/", "a:b").unwrap_err(), None, Datatype::QName),
    ] {
        assert_eq!(facts(&error), (ErrorKind::ValueSpace, position, datatype), "{error}");
        assert!(error.is_violation(), "{error}");
    }
    assert_eq!(Datatype::Byte.contains(&number), Ok(false));
}

#[test]
fn a_value_beyond_a_limit_is_unsupported_with_that_limit() {
    for (datatype, literal, limit) in [
        (Datatype::Date, "9223372036854775808-01-01", Limit::Year),
        (Datatype::DateTime, "9223372036854775807-12-31T24:00:00", Limit::Year),
        (Datatype::Time, "12:00:00.0123456789", Limit::SecondFraction),
        (Datatype::Duration, "P170141183460469231731687303715884105728M", Limit::DurationMonths),
    ] {
        let error = datatype.parse(literal).unwrap_err();
        assert_eq!(facts(&error), (ErrorKind::Unsupported, None, datatype), "{literal:?}");
        assert_eq!((error.limit(), error.is_violation()), (Some(limit), false), "{literal:?}");
        assert_eq!(datatype.canonicalize(literal).unwrap_err(), error, "{literal:?}");
    }
    let error = Decimal::new(1, u32::MAX).unwrap_err();
    assert_eq!((error.kind(), error.limit()), (ErrorKind::Unsupported, Some(Limit::Exponent)));
}

#[test]
fn an_operation_without_a_result_for_a_valid_literal_says_why() {
    let kind = |outcome: Result<Value, Error>| outcome.map_err(|error| (error.kind(), error.is_violation())).unwrap_err();
    for datatype in [Datatype::AnySimpleType, Datatype::AnyAtomicType] {
        assert_eq!(kind(datatype.parse("1")), (ErrorKind::NoSingleValue, false), "{datatype}");
    }
    for context in [Context::partial(), Context::new()] {
        assert_eq!(kind(Datatype::Notation.parse_in("a", &context)), (ErrorKind::NotationNotEnumerated, false));
    }
    assert_eq!(Datatype::Notation.validate("a").unwrap_err().kind(), ErrorKind::NotationNotEnumerated);
    let error = Datatype::QName.canonicalize("a").unwrap_err();
    assert_eq!((error.kind(), error.is_violation()), (ErrorKind::NoCanonicalForm, false));
    let error = i128::try_from(Decimal::new(15, 1).unwrap()).unwrap_err();
    assert_eq!((error.kind(), error.is_violation()), (ErrorKind::NoCounterpart, false));
}

#[test]
fn an_error_names_the_first_facet_that_refuses_in_a_fixed_order() {
    // Each literal breaks every facet of its datatype. The next datatype leaves the facet out that is named first.
    let text = || Datatype::String.restrict();
    let number = || Datatype::Decimal.restrict();
    let date = || Datatype::Date.restrict().explicit_timezone(ExplicitTimezone::Prohibited);
    let cases = [
        (
            text().max_length(1).pattern("b*").white_space(WhiteSpace::Collapse),
            " aa",
            FacetKind::WhiteSpace,
        ),
        (text().enumeration(["b"]).max_length(1).pattern("b*"), " aa", FacetKind::Pattern),
        (text().enumeration(["b"]).max_length(1), " aa", FacetKind::MaxLength),
        (text().enumeration(["bbbb"]).min_length(4), " aa", FacetKind::MinLength),
        (text().enumeration(["b"]).length(1), " aa", FacetKind::Length),
        (
            number().fraction_digits(0).total_digits(1).max_inclusive(9).enumeration([1]),
            "10.5",
            FacetKind::Enumeration,
        ),
        (number().fraction_digits(0).total_digits(1).max_inclusive(9), "10.5", FacetKind::MaxInclusive),
        (number().fraction_digits(0).total_digits(1).max_exclusive(9), "10.5", FacetKind::MaxExclusive),
        (number().fraction_digits(0).total_digits(1).min_exclusive(-9), "-10.5", FacetKind::MinExclusive),
        (number().fraction_digits(0).total_digits(1).min_inclusive(-9), "-10.5", FacetKind::MinInclusive),
        (number().fraction_digits(0).total_digits(1), "10.5", FacetKind::TotalDigits),
        (number().fraction_digits(0).assertion("$value < 9"), "10.5", FacetKind::FractionDigits),
        (date().assertion("false()"), "2002-10-10Z", FacetKind::ExplicitTimezone),
        (number().assertion("$value < 9"), "10.5", FacetKind::Assertions),
        (number().fraction_digits(0), "10.5", FacetKind::FractionDigits),
        (
            date().max_inclusive("2001-01-01").enumeration(["2001-01-01"]).pattern("[0-9-]*"),
            "2002-10-10Z",
            FacetKind::Pattern,
        ),
        // No value with an offset can be compared with one that has none, and the offset is the fault.
        (date().enumeration(["2002-10-10"]), "2002-10-10Z", FacetKind::ExplicitTimezone),
        (date().max_inclusive("2030-12-31"), "2030-12-31Z", FacetKind::ExplicitTimezone),
        (
            Datatype::DateTime
                .restrict()
                .explicit_timezone(ExplicitTimezone::Required)
                .min_inclusive("2025-01-01T00:00:00Z"),
            "2025-01-01T06:00:00",
            FacetKind::ExplicitTimezone,
        ),
    ];
    for (restriction, literal, facet) in cases {
        let datatype = restriction.build().unwrap();
        let error = datatype.validate(literal).unwrap_err();
        assert_eq!((error.kind(), error.facet()), (ErrorKind::Facet, Some(facet)), "{literal:?}");
        assert_eq!((error.position(), error.simple_type()), (None, &datatype), "{literal:?}");
        assert_eq!(datatype.parse(literal).unwrap_err(), error, "{literal:?}");
    }
    // A text is its only literal, so its value has the same order. Another value can have a literal that matches the pattern.
    let word = text().max_length(1).pattern("b*").build().unwrap();
    let value = Datatype::String.parse("aa").unwrap();
    assert_eq!(TypedValue::new(&word, value).unwrap_err().facet(), Some(FacetKind::Pattern));
    let day = date().max_inclusive("2001-01-01").pattern("[0-9-]*").build().unwrap();
    let value = Datatype::Date.parse("2002-10-10Z").unwrap();
    assert_eq!(TypedValue::new(&day, value).unwrap_err().facet(), Some(FacetKind::ExplicitTimezone));
    let short = Datatype::Integer.restrict().pattern("[0-9]").build().unwrap();
    let error = short.validate("1x").unwrap_err();
    assert_eq!((error.kind(), error.facet(), error.simple_type()), (ErrorKind::Lexical, None, &short));
}

#[test]
fn an_error_gives_the_place_of_the_pattern_or_the_assertion_that_refused() {
    let word = Datatype::NmToken.restrict().pattern("[a-z]+").pattern("[0-9]+").build().unwrap();
    let short = word
        .restrict()
        .pattern(".{3}")
        .assertion("$value ne 'abc'")
        .assertion("$value ne '123'")
        .build()
        .unwrap();
    // The first pattern is the one of `xs:NMTOKEN`, and the two of a step are alternatives.
    let (patterns, assertions) = (Some(FacetKind::Pattern), Some(FacetKind::Assertions));
    for (literal, facet, index) in [
        ("a1", patterns, Some(1)),
        ("ab", patterns, Some(2)),
        ("abc", assertions, Some(0)),
        ("123", assertions, Some(1)),
        ("a b", None, None),
    ] {
        let error = short.validate(literal).unwrap_err();
        assert_eq!((error.facet(), error.facet_index()), (facet, index), "{literal:?}");
    }
    let length = Datatype::Token.restrict().length(1).build().unwrap();
    assert_eq!(length.validate("ab").unwrap_err().facet_index(), None);
}

#[test]
fn a_refused_string_comes_back_with_its_error() {
    let rejected = NcName::try_from(String::from("a:b")).unwrap_err();
    assert_eq!((rejected.input(), rejected.error().position()), ("a:b", Some(1)));
    assert_eq!(rejected.into_input(), "a:b");
}
