//! The types that are written as a literal, and `Datatype`.

use crate::{
    expectations::read,
    serialization::{assert_forms, json_refusal, short_text},
};
use serde::{
    Deserialize,
    Serialize,
    de::{
        DeserializeOwned,
        value::{BorrowedBytesDeserializer, BorrowedStrDeserializer, Error},
    },
};
use std::{collections::BTreeSet, fmt::Debug};
use xsd_rs::{
    Context,
    Datatype,
    XsdType,
    binary::{Base64Binary, HexBinary},
    literal::{Lexical, LexicalBuf},
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// Asserts that the value of each literal is written as the string with the text beside it. Returns the datatype.
fn assert_strings<T: DeserializeOwned + Serialize + XsdType>(cases: &[(&str, &str)]) -> Datatype {
    for (literal, text) in cases {
        assert_forms(&read::<T>(literal), &format!("\"{text}\""), &short_text(text), T::identical);
    }
    T::DATATYPE
}

/// Asserts the forms of a number or a boolean of Rust, which are those of serde. Returns the datatype.
fn assert_native<T: DeserializeOwned + Serialize + XsdType>(literal: &str, json: &str, bytes: &[u8]) -> Datatype {
    assert_forms(&read::<T>(literal), json, bytes, T::identical);
    T::DATATYPE
}

#[test]
fn ser_1_a_value_is_its_canonical_representation_in_a_string() {
    let strings = [
        assert_strings::<Decimal>(&[("+012.50", "12.5"), ("-0", "0"), ("-.5", "-0.5")]),
        assert_strings::<Integer>(&[
            ("007", "7"),
            ("-340282366920938463463374607431768211456", "-340282366920938463463374607431768211456"),
        ]),
        assert_strings::<NonPositiveInteger>(&[("-0", "0"), ("-01", "-1")]),
        assert_strings::<NegativeInteger>(&[("-018446744073709551616", "-18446744073709551616")]),
        assert_strings::<NonNegativeInteger>(&[("+0", "0")]),
        assert_strings::<PositiveInteger>(&[("+01", "1")]),
        assert_strings::<Float>(&[
            ("1", "1.0E0"),
            ("NaN", "NaN"),
            ("-0", "-0.0E0"),
            ("0", "0.0E0"),
            ("+INF", "INF"),
            ("-INF", "-INF"),
        ]),
        assert_strings::<Double>(&[
            ("15e-1", "1.5E0"),
            ("NaN", "NaN"),
            ("-0", "-0.0E0"),
            ("0", "0.0E0"),
            ("INF", "INF"),
            ("-INF", "-INF"),
        ]),
        assert_strings::<Duration>(&[("P12M", "P1Y"), ("-PT36H", "-P1DT12H"), ("P0M", "PT0S")]),
        assert_strings::<YearMonthDuration>(&[("P14M", "P1Y2M"), ("P0Y", "P0M")]),
        assert_strings::<DayTimeDuration>(&[("PT90.50S", "PT1M30.5S")]),
        assert_strings::<DateTime>(&[
            ("2002-10-10T24:00:00", "2002-10-11T00:00:00"),
            ("-0001-01-01T00:00:00.10-05:00", "-0001-01-01T00:00:00.1-05:00"),
        ]),
        assert_strings::<DateTimeStamp>(&[
            ("2002-10-10T12:00:00+00:00", "2002-10-10T12:00:00Z"),
            ("2002-10-10T12:00:00+02:00", "2002-10-10T12:00:00+02:00"),
        ]),
        assert_strings::<Time>(&[("24:00:00.0", "00:00:00"), ("12:00:00-00:00", "12:00:00Z")]),
        assert_strings::<Date>(&[("2002-10-10", "2002-10-10"), ("2002-10-10-00:00", "2002-10-10Z")]),
        assert_strings::<GYearMonth>(&[("2002-10+14:00", "2002-10+14:00")]),
        assert_strings::<GYear>(&[("-0044", "-0044"), ("12002", "12002")]),
        assert_strings::<GMonthDay>(&[("--02-29", "--02-29")]),
        assert_strings::<GDay>(&[("---31Z", "---31Z")]),
        assert_strings::<GMonth>(&[("--12", "--12")]),
        assert_strings::<HexBinary>(&[("0fb7", "0FB7"), ("", "")]),
        assert_strings::<Base64Binary>(&[("D 7 c =", "D7c="), ("", "")]),
        assert_strings::<XmlString>(&[(" a  b ", " a  b "), ("", "")]),
        assert_strings::<NormalizedString>(&[(" a  b ", " a  b ")]),
        assert_strings::<Token>(&[("a b", "a b")]),
        assert_strings::<Language>(&[("en-US", "en-US")]),
        assert_strings::<NmToken>(&[("-1.x", "-1.x")]),
        assert_strings::<NmTokens>(&[("a -1 b", "a -1 b")]),
        assert_strings::<Name>(&[("ex:a", "ex:a")]),
        assert_strings::<NcName>(&[("a-1", "a-1")]),
        assert_strings::<Id>(&[("a1", "a1")]),
        assert_strings::<IdRef>(&[("a1", "a1")]),
        assert_strings::<IdRefs>(&[("a1 b2", "a1 b2")]),
        assert_strings::<AnyUri>(&[("http://example.org/a b", "http://example.org/a b"), ("", "")]),
    ];
    let native = [
        assert_native::<bool>("1", "true", b"\x01"),
        assert_native::<i8>("-1", "-1", b"\xFF"),
        assert_native::<i16>("-1", "-1", b"\x01"),
        assert_native::<i32>("300", "300", b"\xD8\x04"),
        assert_native::<i64>("-2", "-2", b"\x03"),
        assert_native::<u8>("255", "255", b"\xFF"),
        assert_native::<u16>("300", "300", b"\xAC\x02"),
        assert_native::<u32>("7", "7", b"\x07"),
        assert_native::<u64>("18446744073709551615", "18446744073709551615", b"\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x01"),
    ];
    // The other rules have the types that are left.
    let elsewhere = [Datatype::Entity, Datatype::Entities, Datatype::QName, Datatype::Notation];
    let tested = strings.into_iter().chain(native).chain(elsewhere).map(Datatype::name).collect::<BTreeSet<_>>();
    let typed = Datatype::all().into_iter().filter(|datatype| !datatype.is_special());
    assert_eq!(tested, typed.map(Datatype::name).collect());
}

#[test]
fn ser_1_a_text_has_the_escapes_of_its_format() {
    let value = read::<XmlString>("\"\t\u{E9}");
    assert_forms(&value, r#""\"\té""#, b"\x04\"\t\xC3\xA9", XmlString::identical);
    assert_eq!(serde_json::from_str::<XmlString>(r#""\u00e9""#).unwrap(), "\u{E9}");
}

#[test]
fn ser_1_only_a_literal_in_a_string_is_read() {
    assert_eq!(serde_json::from_str::<Decimal>(r#""+012.50""#).unwrap(), read("12.5"));
    // Whitespace is not changed, although a schema processor would remove it before the check.
    let refusal = json_refusal::<Decimal>(r#"" 1""#);
    assert!(refusal.starts_with("not an xs:decimal at byte 0, because "), "{refusal}");
    assert!(json_refusal::<Decimal>(r#""1e3""#).starts_with("not an xs:decimal at byte 1, because "));
    assert!(json_refusal::<Date>(r#""2002-02-30""#).starts_with("not an xs:date at byte 8, because February 2002 has 28 days"));
    assert!(json_refusal::<Date>(r#""2147483648-01-01""#).starts_with("unsupported xs:date, because "));
    for json in ["12.5", "1", "null", "true", "[]", "{}"] {
        let refusal = json_refusal::<Decimal>(json);
        assert!(refusal.contains("expected a string with a literal of xs:decimal"), "{refusal}");
    }
    assert!(postcard::from_bytes::<Decimal>(&short_text("1e3")).is_err());
    assert!(postcard::from_bytes::<Decimal>(b"\x05").is_err());
    // A datatype with a bound is held to it.
    assert!(json_refusal::<PositiveInteger>(r#""0""#).contains("xs:positiveInteger"));
}

/// Asserts that the bytes of a text read as the text does, and that bytes that are no UTF-8 are refused.
fn assert_bytes<'de, T: Debug + Deserialize<'de> + PartialEq>(text: &'de str) {
    let from_text = T::deserialize(BorrowedStrDeserializer::<Error>::new(text)).unwrap();
    let from_bytes = T::deserialize(BorrowedBytesDeserializer::<Error>::new(text.as_bytes())).unwrap();
    assert_eq!(from_bytes, from_text);
    let refusal = T::deserialize(BorrowedBytesDeserializer::<Error>::new(b"\xFF")).unwrap_err().to_string();
    assert!(refusal.starts_with("invalid value: byte array, expected "), "{refusal}");
}

#[test]
fn ser_1_a_text_can_come_as_bytes() {
    assert_bytes::<Decimal>("+01.50");
    assert_bytes::<Entities>("logo photo");
    assert_bytes::<XmlString>("\u{E9}");
    assert_bytes::<LexicalBuf<Decimal>>("+01.50");
    assert_bytes::<Lexical<'_, Decimal>>("+01.50");
    assert_bytes::<Datatype>("http://www.w3.org/2001/XMLSchema#date");
}

#[test]
fn ser_3_an_entity_is_read_without_a_context() {
    let context = Context::new().unparsed_entity("logo").unparsed_entity("photo");
    let logo = xsd_rs::parse_in::<Entity>("logo", &context).unwrap();
    assert_forms(&logo, r#""logo""#, b"\x04logo", PartialEq::eq);
    let both = xsd_rs::parse_in::<Entities>("logo photo", &context).unwrap();
    assert_forms(&both, r#""logo photo""#, b"\x0Alogo photo", PartialEq::eq);

    // Everything but the declaration is checked.
    assert!(json_refusal::<Entity>(r#""ex:logo""#).starts_with("not an xs:ENTITY at byte 2, because "));
    assert!(json_refusal::<Entities>(r#""logo 1""#).starts_with("not an xs:ENTITY at byte 5, because "));
    for json in [r#""""#, r#"" logo""#, r#""logo  photo""#] {
        assert!(json_refusal::<Entities>(json).starts_with("not an xs:ENTITIES"), "{json}");
    }
}

#[test]
fn ser_6_a_datatype_is_its_iri() {
    for datatype in Datatype::all() {
        let iri = datatype.iri();
        assert_forms(&datatype, &format!("\"{iri}\""), &short_text(iri.as_str()), PartialEq::eq);
    }
    let date = b"\x25http://www.w3.org/2001/XMLSchema#date";
    assert_forms(&Datatype::Date, r#""http://www.w3.org/2001/XMLSchema#date""#, date, PartialEq::eq);
    for json in [r#""date""#, r#""xs:date""#, r#""http://www.w3.org/2001/XMLSchema#length""#, "8"] {
        let refusal = json_refusal::<Datatype>(json);
        assert!(
            refusal.contains("expected the IRI of a built-in datatype of XML Schema in a string"),
            "{refusal}"
        );
    }
}

/// The message of the refusal of a JSON text as a borrowed literal.
fn json_refusal_of_borrowed(json: &str) -> String {
    serde_json::from_str::<Lexical<'_, Decimal>>(json).unwrap_err().to_string()
}

#[test]
fn ser_6_a_literal_keeps_its_spelling_and_is_checked() {
    let literal = Lexical::<Decimal>::new("+012.50").unwrap();
    assert_eq!(serde_json::to_string(&literal).unwrap(), r#""+012.50""#);
    assert_eq!(postcard::to_allocvec(&literal).unwrap(), b"\x07+012.50");
    assert_eq!(serde_json::from_str::<Lexical<'_, Decimal>>(r#""+012.50""#).unwrap(), literal);
    assert_eq!(postcard::from_bytes::<Lexical<'_, Decimal>>(b"\x07+012.50").unwrap(), literal);
    assert_forms(&literal.into_owned(), r#""+012.50""#, b"\x07+012.50", PartialEq::eq);

    // A text with an escape cannot be borrowed.
    let refusal = json_refusal_of_borrowed(r#""\u0031""#);
    assert!(
        refusal.starts_with(r#"invalid type: string "1", expected a string to borrow with a literal of xs:decimal, because only `LexicalBuf` copies one"#),
        "{refusal}"
    );
    assert_eq!(serde_json::from_str::<LexicalBuf<Decimal>>(r#""\u0031""#).unwrap().as_str(), "1");
    assert!(json_refusal_of_borrowed(r#"" 1""#).starts_with("not an xs:decimal at byte 0, because "));
    let refusal = json_refusal::<LexicalBuf<Decimal>>("7");
    assert!(
        refusal.starts_with("invalid type: integer `7`, expected a string with a literal of xs:decimal"),
        "{refusal}"
    );
    assert!(json_refusal::<LexicalBuf<Decimal>>(r#"" 1""#).starts_with("not an xs:decimal at byte 0, because "));
}
