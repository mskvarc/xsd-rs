//! How every type looks through serde, in JSON and in the binary format of `postcard`.
//!
//! `postcard` writes a text as its length and its bytes, a variant as its index, and an absent field as a zero.

use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;
use xsd_rs::{
    Datatype,
    List,
    TypedValue,
    Value,
    XsdType,
    binary::{Base64Binary, HexBinary},
    literal::{Lexical, LexicalBuf},
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, Notation, QName},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// Asserts that a value is written as this JSON and as these bytes, and that both read back as the same value.
fn assert_forms<T: Debug + DeserializeOwned + Serialize>(value: &T, json: &str, bytes: &[u8], is_same: impl Fn(&T, &T) -> bool) {
    assert_eq!(serde_json::to_string(value).unwrap(), json);
    assert_eq!(postcard::to_allocvec(value).unwrap(), bytes, "{json}");
    assert!(is_same(&serde_json::from_str(json).unwrap(), value), "{json}");
    assert!(is_same(&postcard::from_bytes(bytes).unwrap(), value), "{json}");
}

/// The bytes of a short text.
fn text_bytes(text: &str) -> Vec<u8> {
    let length = u8::try_from(text.len()).ok().filter(u8::is_ascii).unwrap();
    [&[length], text.as_bytes()].concat()
}

/// Asserts that a value is a string with this text.
fn assert_string<T: XsdType + DeserializeOwned + Serialize>(value: &T, text: &str) {
    assert_forms(value, &format!("\"{text}\""), &text_bytes(text), T::identical);
}

/// The value of a literal.
fn read<T: XsdType>(literal: &str) -> T {
    xsd_rs::parse(literal).unwrap()
}

#[test]
fn a_value_is_a_string_with_its_canonical_text() {
    assert_string::<XmlString>(&read(" a  b "), " a  b ");
    assert_string::<Decimal>(&read("+012.50"), "12.5");
    assert_string::<Float>(&read("-0"), "-0.0E0");
    assert_string::<Double>(&read("NaN"), "NaN");
    assert_string::<Double>(&read("15e-1"), "1.5E0");
    assert_string::<Duration>(&read("-PT36H"), "-P1DT12H");
    assert_string::<DateTime>(&read("2002-10-10T24:00:00"), "2002-10-11T00:00:00");
    assert_string::<Time>(&read("12:00:00-00:00"), "12:00:00Z");
    assert_string::<Date>(&read("2002-10-10"), "2002-10-10");
    assert_string::<GYearMonth>(&read("2002-10+14:00"), "2002-10+14:00");
    assert_string::<GYear>(&read("-0044"), "-0044");
    assert_string::<GMonthDay>(&read("--02-29"), "--02-29");
    assert_string::<GDay>(&read("---31Z"), "---31Z");
    assert_string::<GMonth>(&read("--12"), "--12");
    assert_string::<HexBinary>(&read("0fb7"), "0FB7");
    assert_string::<Base64Binary>(&read("D 7 c ="), "D7c=");
    assert_string::<AnyUri>(&read("http://example.org/a b"), "http://example.org/a b");
    assert_string::<NormalizedString>(&read(" a  b "), " a  b ");
    assert_string::<Token>(&read("a b"), "a b");
    assert_string::<Language>(&read("en-US"), "en-US");
    assert_string::<NmToken>(&read("-1.x"), "-1.x");
    assert_string::<NmTokens>(&read("a -1 b"), "a -1 b");
    assert_string::<Name>(&read("ex:a"), "ex:a");
    assert_string::<NcName>(&read("a-1"), "a-1");
    assert_string::<Id>(&read("a1"), "a1");
    assert_string::<IdRef>(&read("a1"), "a1");
    assert_string::<IdRefs>(&read("a1 b2"), "a1 b2");
    let entities = ["a", "b"].map(|name| Entity::assume_declared(read(name)));
    assert_string::<Entity>(&entities[0], "a");
    assert_string::<Entities>(&Entities::try_from(entities.to_vec()).unwrap(), "a b");
    assert_string::<Integer>(&read("007"), "7");
    assert_string::<NonPositiveInteger>(&read("-0"), "0");
    assert_string::<NegativeInteger>(&read("-01"), "-1");
    assert_string::<NonNegativeInteger>(&read("+0"), "0");
    assert_string::<PositiveInteger>(&read("+01"), "1");
    assert_string::<YearMonthDuration>(&read("P0Y"), "P0M");
    assert_string::<DayTimeDuration>(&read("PT90.50S"), "PT1M30.5S");
    assert_string::<DateTimeStamp>(&read("2002-10-10T12:00:00+02:00"), "2002-10-10T12:00:00+02:00");
}

#[test]
fn a_qualified_name_is_a_structure_of_its_namespace_and_its_local_part() {
    let name = QName::new("http://example.org/", "a").unwrap();
    let (json, bytes) = (r#"{"namespace":"http://example.org/","local":"a"}"#, b"\x01\x13http://example.org/\x01a");
    assert_forms(&name, json, bytes, PartialEq::eq);
    assert_forms(&Notation::assume_declared(name), json, bytes, PartialEq::eq);
    let name = QName::new("", "a").unwrap();
    assert_forms(&name, r#"{"namespace":null,"local":"a"}"#, b"\x00\x01a", PartialEq::eq);
    assert_eq!(serde_json::from_str::<QName>(r#"{"local":"a"}"#).unwrap(), name);
    assert!(serde_json::from_str::<QName>(r#"{"namespaces":"http://example.org/","local":"a"}"#).is_err());
}

/// An atomic value by the name of its primitive datatype, with its text in JSON and its index in a binary format.
const VARIANTS: &[(Datatype, &str, &str, u8)] = &[
    (Datatype::Token, "string", "a b", 0),
    (Datatype::UnsignedByte, "decimal", "7", 2),
    (Datatype::Float, "float", "NaN", 3),
    (Datatype::Double, "double", "-0.0E0", 4),
    (Datatype::YearMonthDuration, "duration", "P1Y2M", 5),
    (Datatype::DateTimeStamp, "dateTime", "2002-10-10T12:00:00+02:00", 6),
    (Datatype::Time, "time", "12:00:00", 7),
    (Datatype::Date, "date", "2002-10-10Z", 8),
    (Datatype::GYearMonth, "gYearMonth", "2002-10", 9),
    (Datatype::GYear, "gYear", "-0044", 10),
    (Datatype::GMonthDay, "gMonthDay", "--02-29", 11),
    (Datatype::GDay, "gDay", "---31", 12),
    (Datatype::GMonth, "gMonth", "--12", 13),
    (Datatype::HexBinary, "hexBinary", "0FB7", 14),
    (Datatype::Base64Binary, "base64Binary", "D7c=", 15),
    (Datatype::AnyUri, "anyURI", "http://example.org/", 16),
];

#[test]
fn a_value_of_any_datatype_has_the_name_of_its_primitive_datatype_as_a_tag() {
    for (datatype, tag, text, index) in VARIANTS {
        let value = datatype.parse(text).unwrap();
        let (json, bytes) = (format!("{{\"{tag}\":\"{text}\"}}"), [&[*index], text_bytes(text).as_slice()].concat());
        assert_forms(&value, &json, &bytes, Value::identical);
    }
    assert_forms(&Value::from(true), r#"{"boolean":true}"#, b"\x01\x01", Value::identical);
    let name = QName::new("http://example.org/", "a").unwrap();
    let (json, bytes) = (r#"{"namespace":"http://example.org/","local":"a"}"#, b"\x01\x13http://example.org/\x01a");
    let tagged = |tag: &str, index: u8| (format!("{{\"{tag}\":{json}}}"), [&[index], bytes.as_slice()].concat());
    let (json, bytes) = tagged("QName", 17);
    assert_forms(&Value::from(name.clone()), &json, &bytes, Value::identical);
    let (json, bytes) = tagged("NOTATION", 18);
    assert_forms(&Value::from(Notation::assume_declared(name)), &json, &bytes, Value::identical);
}

#[test]
fn a_list_of_values_is_a_sequence_and_has_the_tag_list() {
    let list = [Value::from(Decimal::from(1)), Value::from(false)].into_iter().collect::<List>();
    let (json, bytes) = (r#"[{"decimal":"1"},{"boolean":false}]"#, b"\x02\x02\x011\x01\x00");
    assert_forms(&list, json, bytes, PartialEq::eq);
    assert_forms(
        &Value::from(list),
        &format!("{{\"list\":{json}}}"),
        &[b"\x13", bytes.as_slice()].concat(),
        Value::identical,
    );
    assert_forms(&Value::from([].into_iter().collect::<List>()), r#"{"list":[]}"#, b"\x13\x00", Value::identical);
}

#[test]
fn a_datatype_is_a_string_with_its_iri() {
    for datatype in Datatype::all() {
        let iri = datatype.iri();
        assert_forms(&datatype, &format!("\"{iri}\""), &text_bytes(iri.as_str()), PartialEq::eq);
    }
}

#[test]
fn a_checked_literal_is_a_string_with_its_spelling() {
    let literal = Lexical::<Decimal>::new("+012.50").unwrap();
    assert_eq!(serde_json::to_string(&literal).unwrap(), r#""+012.50""#);
    assert_eq!(serde_json::from_str::<Lexical<'_, Decimal>>(r#""+012.50""#).unwrap(), literal);
    assert_forms::<LexicalBuf<Decimal>>(&literal.into_owned(), r#""+012.50""#, b"\x07+012.50", PartialEq::eq);
}

#[test]
fn what_is_read_is_checked_as_a_raw_literal() {
    assert_eq!(serde_json::from_str::<Decimal>(r#""+012.50""#).unwrap(), read("12.5"));
    for json in [r#"" 1""#, r#""1e3""#] {
        assert!(serde_json::from_str::<Decimal>(json).is_err(), "{json}");
        assert!(serde_json::from_str::<LexicalBuf<Decimal>>(json).is_err(), "{json}");
    }
    for json in [r#"{"decimal":"1e3"}"#, r#"{"integer":"1"}"#, r#"{"list":[{"list":[]}]}"#] {
        assert!(serde_json::from_str::<Value>(json).is_err(), "{json}");
    }
    assert!(serde_json::from_str::<Datatype>(r#""date""#).is_err());
}

#[test]
fn a_typed_value_is_the_pair_of_its_datatype_and_its_value() {
    let iri = |name: &str| ["http://www.w3.org/2001/XMLSchema#", name].concat();
    let is_same = |one: &TypedValue, other: &TypedValue| one.nearest_built_in() == other.nearest_built_in() && one.value().identical(other.value());
    let rows: &[(Datatype, &str, &str, &[u8])] = &[
        (Datatype::UnsignedByte, "+042", r#"{"decimal":"42"}"#, b"\x02\x0242"),
        (Datatype::Token, "a b", r#"{"string":"a b"}"#, b"\x00\x03a b"),
        (
            Datatype::IdRefs,
            "a b",
            r#"{"list":[{"string":"a"},{"string":"b"}]}"#,
            b"\x13\x02\x00\x01a\x00\x01b",
        ),
    ];
    for (datatype, text, value, bytes) in rows {
        let name = iri(datatype.name());
        let (json, bytes) = (format!("[\"{name}\",{value}]"), [text_bytes(&name).as_slice(), *bytes].concat());
        assert_forms(&datatype.parse_typed(text).unwrap(), &json, &bytes, is_same);
    }
    // The pair of a value that the datatype does not have is refused, and so is a value of a definition.
    let json = format!("[\"{}\",{{\"decimal\":\"300\"}}]", iri("unsignedByte"));
    assert!(serde_json::from_str::<TypedValue>(&json).is_err());
    let percentage = Datatype::Byte.restrict().max_inclusive(100).build().unwrap();
    let typed = percentage.parse_typed("40").unwrap();
    assert!(serde_json::to_string(&typed).is_err() && postcard::to_allocvec(&typed).is_err());
}
