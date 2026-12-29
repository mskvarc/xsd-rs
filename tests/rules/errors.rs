//! How a refusal is reported.

use xsd_rs::{
    Context,
    Datatype,
    TypedValue,
    Value,
    XsdType,
    error::{ErrorKind, Limit},
    literal::Lexical,
    name::{IdRefs, NcName, NmTokens, Notation, QName},
    numeric::{Decimal, Double, NegativeInteger, NonNegativeInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, YearMonthDuration},
    text::{Language, Token, XmlString},
};

/// The kind, the place and the datatype of the refusal of a literal of `T`.
fn refusal<T: XsdType>(literal: &str) -> (ErrorKind, Option<usize>, Datatype) {
    let Err(error) = Lexical::<T>::new(literal) else {
        panic!("{literal:?} is a literal of {}", T::DATATYPE)
    };
    assert_eq!(
        xsd_rs::parse::<T>(literal).map_err(|error| error.kind()).err(),
        Some(error.kind()),
        "{literal:?}"
    );
    (error.kind(), error.position(), error.simple_type().nearest_built_in())
}

#[test]
fn err_1_a_number_beyond_the_bounds_is_no_literal() {
    assert_eq!(refusal::<i8>("128"), (ErrorKind::Lexical, None, Datatype::Byte));
    assert_eq!(refusal::<i8>("-129"), (ErrorKind::Lexical, None, Datatype::Byte));
    assert_eq!(refusal::<u64>("18446744073709551616"), (ErrorKind::Lexical, None, Datatype::UnsignedLong));
    assert_eq!(refusal::<u8>("-1"), (ErrorKind::Lexical, None, Datatype::UnsignedByte));
    assert_eq!(refusal::<NonNegativeInteger>("-1").1, None);
    assert_eq!(refusal::<NegativeInteger>("-0").1, None);
    assert_eq!(refusal::<XmlString>("\u{0}"), (ErrorKind::Lexical, Some(0), Datatype::String));
}

#[test]
fn err_8_no_text_is_a_literal_of_notation() {
    for literal in ["", "gif", "p:gif", "1"] {
        assert_eq!(refusal::<Notation>(literal), (ErrorKind::NotationNotEnumerated, None, Datatype::Notation));
        let error = xsd_rs::parse_in::<Notation>(literal, &Context::new()).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::NotationNotEnumerated);
    }
}

#[test]
fn err_9_the_place_is_the_first_byte_that_no_literal_goes_on_with() {
    let place = [
        (refusal::<Date>("2002-02-30"), 8),
        (refusal::<Date>("2001-02-29"), 9),
        (refusal::<Date>("2002-10-1"), 9),
        (refusal::<Date>("2002-10-10T00:00:00"), 10),
        (refusal::<DateTimeStamp>("2002-10-10T12:00:00"), 19),
        (refusal::<YearMonthDuration>("P1Y2D"), 4),
        (refusal::<Decimal>("1e3"), 1),
        (refusal::<Double>("1e"), 2),
        (refusal::<i32>(" 1"), 0),
        (refusal::<Language>("en_US"), 2),
        (refusal::<Token>("New  York"), 4),
        (refusal::<Token>("é\tb"), 2),
        (refusal::<QName>("a:b:c"), 3),
        (refusal::<NmTokens>("a  b"), 2),
        (refusal::<NmTokens>(""), 0),
    ];
    for ((kind, position, datatype), expected) in place {
        assert_eq!((kind, position), (ErrorKind::Lexical, Some(expected)), "{datatype}");
    }
    assert_eq!(refusal::<IdRefs>("one two 3d"), (ErrorKind::Lexical, Some(8), Datatype::IdRef));
    assert_eq!(refusal::<IdRefs>("one two "), (ErrorKind::Lexical, Some(8), Datatype::IdRefs));
}

#[test]
fn err_2_a_value_beyond_a_limit_is_unsupported_and_its_literal_is_valid() {
    let (months, seconds) = ("P18446744073709551616M", "PT340282366920938463463374607431768211456S");
    for (datatype, literal, limit) in [
        (Datatype::Date, "2147483648-01-01", Limit::Year),
        (Datatype::GYear, "-2147483649", Limit::Year),
        (Datatype::DateTime, "2147483647-12-31T24:00:00", Limit::Year),
        (Datatype::Time, "12:00:00.0000000001", Limit::SecondFraction),
        (Datatype::DateTimeStamp, "2002-10-10T12:00:00.0123456789Z", Limit::SecondFraction),
        (Datatype::Duration, months, Limit::DurationMonths),
        (Datatype::YearMonthDuration, months, Limit::DurationMonths),
        (Datatype::DayTimeDuration, seconds, Limit::DurationSeconds),
    ] {
        assert_eq!(datatype.validate(literal), Ok(()), "{literal:?}");
        let errors = [
            datatype.parse(literal).err(),
            datatype.parse_typed(literal).err(),
            datatype.canonicalize(literal).err(),
        ];
        for error in errors {
            let error = error.unwrap_or_else(|| panic!("{literal:?} has a value as {datatype}"));
            assert_eq!(
                (error.kind(), error.limit(), error.is_violation()),
                (ErrorKind::Unsupported, Some(limit), false),
                "{literal:?}"
            );
            assert_eq!(*error.simple_type(), datatype);
        }
    }
    // Zeros that change nothing are no part of the value.
    for (datatype, literal, canonical) in [
        (Datatype::Time, "12:00:00.1234567890000", "12:00:00.123456789"),
        (Datatype::Duration, "P00000000000000000000000000000000000000000001M", "P1M"),
        (Datatype::DayTimeDuration, "PT1.00000000000000000000000000000000000000000S", "PT1S"),
    ] {
        assert_eq!(datatype.canonicalize(literal).as_deref(), Ok(canonical), "{literal:?}");
    }
}

/// The least that a processor has to support (XSD 1.1 Part 2 section 5.4).
#[test]
fn err_3_every_limit_is_at_least_that_of_the_recommendation() {
    for (datatype, literal) in [
        (Datatype::Decimal, "9999999999999999"),
        (Datatype::Decimal, "-0.9999999999999999"),
        (Datatype::DateTime, "0000-01-01T00:00:00.001"),
        (Datatype::DateTime, "9999-12-31T23:59:59.999"),
        (Datatype::GYear, "0000"),
        (Datatype::GYear, "9999"),
        (Datatype::Duration, "P9999Y11M"),
        (Datatype::Duration, "-P9999Y11M"),
        (Datatype::DayTimeDuration, "PT31622400S"),
        (Datatype::DayTimeDuration, "-PT31622399.999S"),
    ] {
        assert!(datatype.parse(literal).is_ok(), "{literal:?} as {datatype}");
    }
    assert_eq!(
        xsd_rs::parse::<YearMonthDuration>("P9999Y11M").map(YearMonthDuration::total_months),
        Ok(119_999)
    );
    assert!(xsd_rs::parse::<DayTimeDuration>("-PT31622400S").is_ok_and(|duration| duration.total_seconds() == Decimal::from(-31_622_400)));
}

#[test]
fn err_6_what_is_no_value_is_told_from_what_is_no_literal() {
    let number = Value::from(Decimal::from(300));
    let text = Token::try_from(String::from("New  York")).unwrap_err();
    assert_eq!(text.input(), "New  York");
    let instant = DateTime::new(2002, 10, 10, 12, 0, 0);
    for (error, position) in [
        (Date::new(2001, 2, 29).unwrap_err(), None),
        (u8::try_from(&number).unwrap_err(), None),
        (TypedValue::new(Datatype::Byte, number.clone()).unwrap_err(), None),
        (Datatype::Date.canonical_text(&number).unwrap_err(), None),
        (XmlString::try_from("a\u{0}").unwrap_err(), Some(1)),
        (text.into(), Some(4)),
        (NcName::try_from(xsd_rs::parse::<Token>("a:b").unwrap()).unwrap_err().into(), Some(1)),
        (DateTimeStamp::try_from(instant.unwrap()).unwrap_err(), None),
    ] {
        assert_eq!(
            (error.kind(), error.position(), error.is_violation()),
            (ErrorKind::ValueSpace, position, true),
            "{error}"
        );
    }
}

#[test]
fn err_10_the_reason_is_what_the_message_says_after_the_datatype_and_the_place() {
    let context = Context::new();
    let numbers = Value::from(Decimal::from(300));
    for (error, before) in [
        (Datatype::Date.validate("2002-02-30").unwrap_err(), "not an xs:date at byte 8"),
        (Datatype::NmTokens.validate("a ,").unwrap_err(), "not an xs:NMTOKEN at byte 2"),
        (
            Datatype::Entities.parse_in("a b", &context.clone().unparsed_entity("a")).unwrap_err(),
            "not an xs:ENTITY in the item at byte 2",
        ),
        (Datatype::Byte.validate("128").unwrap_err(), "not an xs:byte"),
        (Datatype::Date.parse("2147483648-01-01").unwrap_err(), "unsupported xs:date"),
        (Datatype::QName.parse("ex:colour").unwrap_err(), "undecided xs:QName"),
        (Datatype::QName.parse_in("ex:colour", &context).unwrap_err(), "not an xs:QName"),
        (Datatype::Notation.validate("gif").unwrap_err(), "no literal of xs:NOTATION"),
        (TypedValue::new(Datatype::Boolean, numbers).unwrap_err(), "not an xs:boolean"),
    ] {
        let reason = error.reason().to_string();
        assert_eq!(error.to_string(), format!("{before}, because {reason}"));
        assert!(!reason.contains(&error.simple_type().to_string()), "{reason}");
    }
}

#[test]
fn err_10_a_reason_ends_a_sentence_of_the_caller() {
    let context = Context::new().namespace("p", "http://example.org/");
    let name = Datatype::QName.parse_in("p:a", &context).unwrap();
    let text = Datatype::Token.parse("a").unwrap();
    let no_form = "XML Schema defines no canonical representation for the datatype";
    for (error, reason) in [
        (Datatype::QName.canonical_text(&name).unwrap_err(), no_form),
        (Datatype::QName.canonicalize("p:a").unwrap_err(), no_form),
        (Datatype::Notation.canonicalize("p:a").unwrap_err(), no_form),
        (Datatype::AnySimpleType.canonical_text(&text).unwrap_err(), no_form),
        (Datatype::AnyAtomicType.canonicalize("a").unwrap_err(), no_form),
        (Datatype::AnySimpleType.parse("a").unwrap_err(), "the literal stands for several values"),
        (
            Datatype::Notation.validate("a").unwrap_err(),
            "only a restriction with an enumeration has literals",
        ),
        (Datatype::Date.parse("2147483648-01-01").unwrap_err(), "the year does not fit 32 bits"),
        (Datatype::QName.parse("p:a").unwrap_err(), "no context says whether the prefix is declared"),
        (Datatype::QName.parse_in("q:a", &context).unwrap_err(), "the prefix is not declared"),
    ] {
        assert_eq!(format!("name: {}", error.reason()), format!("name: {reason}"));
    }
}

#[test]
fn err_10_a_reason_outlives_its_error() {
    let reason = Datatype::Byte.validate("128").map_err(|error| error.reason()).unwrap_err();
    assert_eq!(reason.to_string(), "the number is not an integer from -128 to 127");
}

#[test]
fn err_7_an_error_of_a_list_names_the_datatype_of_the_item() {
    for (list, item) in [
        (Datatype::NmTokens, Datatype::NmToken),
        (Datatype::IdRefs, Datatype::IdRef),
        (Datatype::Entities, Datatype::Entity),
    ] {
        let named = |text| list.validate(text).map_err(|error| error.simple_type().nearest_built_in());
        assert_eq!((named("a ,"), named("a  b"), named("")), (Err(item), Err(list), Err(list)));
    }
}
