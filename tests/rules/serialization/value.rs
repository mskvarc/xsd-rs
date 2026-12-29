//! `Value` and `List`.

use crate::serialization::{assert_forms, json_refusal, short_text};
use serde::{
    Deserialize,
    de::value::{BoolDeserializer, Error, SeqDeserializer},
};
use std::collections::BTreeSet;
use xsd_rs::{
    Context,
    Datatype,
    List,
    Primitive,
    TypedValue,
    Value,
    error::ErrorKind,
    name::{Entities, Entity, Notation, QName},
};

/// A name in the namespace of the examples.
fn example(local_part: &str) -> QName {
    QName::new("http://example.org/", local_part).unwrap()
}

/// The atomic value of a literal.
fn atomic(datatype: Datatype, literal: &str) -> Value {
    let value = datatype.parse(literal).unwrap();
    assert!(value.primitive().is_some(), "{value} is a list");
    value
}

/// Asserts that an atomic value has this tag and this content in JSON, and this index in front of these bytes in `postcard`.
fn assert_variant(atomic: &Value, tag: &str, content: &str, index: u8, bytes: &[u8]) {
    let (json, bytes) = (format!("{{\"{tag}\":{content}}}"), [&[index], bytes].concat());
    assert_forms(atomic, &json, &bytes, Value::identical);
}

#[test]
fn ser_4_the_tag_of_an_atomic_value_is_its_primitive_datatype() {
    let literals = [
        (Datatype::Token, "string", 0, "a b"),
        (Datatype::Decimal, "decimal", 2, "1.5"),
        (Datatype::Float, "float", 3, "NaN"),
        (Datatype::Double, "double", 4, "-0.0E0"),
        (Datatype::YearMonthDuration, "duration", 5, "P1Y2M"),
        (Datatype::DateTimeStamp, "dateTime", 6, "2002-10-10T12:00:00+02:00"),
        (Datatype::Time, "time", 7, "12:00:00"),
        (Datatype::Date, "date", 8, "2002-10-10Z"),
        (Datatype::GYearMonth, "gYearMonth", 9, "2002-10"),
        (Datatype::GYear, "gYear", 10, "-0044"),
        (Datatype::GMonthDay, "gMonthDay", 11, "--02-29"),
        (Datatype::GDay, "gDay", 12, "---31"),
        (Datatype::GMonth, "gMonth", 13, "--12"),
        (Datatype::HexBinary, "hexBinary", 14, "0FB7"),
        (Datatype::Base64Binary, "base64Binary", 15, "D7c="),
        (Datatype::AnyUri, "anyURI", 16, "http://example.org/"),
    ];
    for (datatype, tag, index, text) in literals {
        assert_variant(&atomic(datatype, text), tag, &format!("\"{text}\""), index, &short_text(text));
    }
    assert_variant(&Value::from(true), "boolean", "true", 1, b"\x01");
    let (json, bytes) = (r#"{"namespace":"http://example.org/","local":"a"}"#, b"\x01\x13http://example.org/\x01a");
    assert_variant(&Value::from(example("a")), "QName", json, 17, bytes);
    assert_variant(&Value::from(Notation::assume_declared(example("a"))), "NOTATION", json, 18, bytes);

    let tags = literals.map(|(_, tag, _, _)| tag).into_iter().chain(["boolean", "QName", "NOTATION"]);
    assert_eq!(tags.collect::<BTreeSet<_>>(), Primitive::all().into_iter().map(Primitive::name).collect());
}

#[test]
fn ser_4_a_list_has_a_tag_of_its_own() {
    let list = List::from(vec![atomic(Datatype::Integer, "1"), Value::from(false), Value::from(example("a"))]);
    let json = r#"[{"decimal":"1"},{"boolean":false},{"QName":{"namespace":"http://example.org/","local":"a"}}]"#;
    let bytes = b"\x03\x02\x011\x01\x00\x11\x01\x13http://example.org/\x01a";
    assert_forms(&list, json, bytes, PartialEq::eq);
    let value = Value::from(list);
    assert_forms(&value, &format!("{{\"list\":{json}}}"), &[b"\x13", bytes.as_slice()].concat(), Value::identical);
    assert_forms(&Value::from(List::from(Vec::new())), r#"{"list":[]}"#, b"\x13\x00", Value::identical);
}

#[test]
fn ser_4_an_entity_is_a_string_value() {
    let entity = |name: &str| Entity::assume_declared(name.parse().unwrap());
    assert_variant(&Value::from(entity("logo")), "string", r#""logo""#, 0, b"\x04logo");
    let entities = Entities::try_from(vec![entity("logo"), entity("photo")]).unwrap();
    let json = r#"{"list":[{"string":"logo"},{"string":"photo"}]}"#;
    assert_forms(&Value::from(entities), json, b"\x13\x02\x00\x04logo\x00\x05photo", Value::identical);
}

#[test]
fn ser_4_the_tag_alone_says_how_the_content_is_read() {
    let refused = [
        (
            r#"{"integer":"1"}"#,
            "unknown variant `integer`, expected one of `string`, `boolean`, `decimal`, ",
        ),
        (r#"{"decimal":"1e3"}"#, "not an xs:decimal at byte 1, because "),
        (r#"{"decimal":1}"#, "invalid type: integer `1`, expected a string with a literal of xs:decimal"),
        (r#"{"boolean":"true"}"#, "invalid type: string \"true\", expected a boolean"),
        (r#"{"list":[{"list":[]}]}"#, "unknown variant `list`"),
        (r#""1""#, "unknown variant `1`"),
        (r#"{"list":1}"#, "invalid type: integer `1`, expected a sequence of atomic values"),
    ];
    for (json, reason) in refused {
        let refusal = json_refusal::<Value>(json);
        assert!(refusal.starts_with(reason), "{json}: {refusal}");
    }
    // A format can have something else in the place of a tag with its content.
    let item = List::deserialize(SeqDeserializer::<_, Error>::new([true].into_iter())).unwrap_err().to_string();
    let expected = "an atomic value under the name of its primitive datatype";
    assert_eq!(item, format!("invalid type: boolean `true`, expected {expected}"));
    let value = Value::deserialize(BoolDeserializer::<Error>::new(true)).unwrap_err().to_string();
    assert_eq!(
        value,
        format!("invalid type: boolean `true`, expected {expected}, or a list under the name `list`")
    );
    assert!(serde_json::from_str::<Value>("{}").is_err());
    assert!(serde_json::from_str::<Value>(r#"{"decimal":"1","string":"a"}"#).is_err());
    for bytes in [b"\x14\x00".as_slice(), b"\x13\x01\x13\x00", b"\x02\x01a", b""] {
        assert!(postcard::from_bytes::<Value>(bytes).is_err(), "{bytes:?}");
    }
}

#[test]
fn ser_6_a_value_and_its_datatype_give_the_typed_value_again() {
    let literals = [
        (Datatype::YearMonthDuration, "P0Y", "P0M"),
        (Datatype::DayTimeDuration, "PT0S", "PT0S"),
        (Datatype::UnsignedByte, "+042", "42"),
        (Datatype::Double, "NaN", "NaN"),
        (Datatype::Token, "a b", "a b"),
        (Datatype::NmTokens, "a b", "a b"),
        (Datatype::DateTimeStamp, "2002-10-10T00:00:00+02:00", "2002-10-10T00:00:00+02:00"),
    ];
    for (datatype, literal, text) in literals {
        let json = serde_json::to_string(&(datatype, datatype.parse(literal).unwrap())).unwrap();
        let (datatype, value) = serde_json::from_str::<(Datatype, Value)>(&json).unwrap();
        assert_eq!(TypedValue::new(datatype, value).unwrap().to_string(), text, "{json}");
    }
    // Outside a `TypedValue` an entity needs the declarations again.
    let (logo, context) = (atomic(Datatype::NcName, "logo"), Context::new().unparsed_entity("logo"));
    let refused = TypedValue::new(Datatype::Entity, logo.clone()).map_err(|error| error.kind());
    assert_eq!(refused.unwrap_err(), ErrorKind::NeedsContext);
    assert_eq!(TypedValue::new_in(Datatype::Entity, logo, &context).unwrap().to_string(), "logo");
}

#[test]
fn a_length_that_no_input_has_takes_no_memory() {
    // The list announces 2^64 - 1 items and ends.
    assert!(postcard::from_bytes::<Value>(b"\x13\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x01").is_err());
}

#[test]
fn ser_5_what_equality_hides_reads_back() {
    let double = |literal| atomic(Datatype::Double, literal);
    let pairs = [
        (double("0"), double("-0")),
        (atomic(Datatype::Float, "0"), atomic(Datatype::Float, "-0")),
        (atomic(Datatype::Time, "12:00:00Z"), atomic(Datatype::Time, "13:00:00+01:00")),
        (double("NaN"), double("INF")),
    ];
    for (first, second) in pairs {
        let list = Value::from(List::from(vec![first, second]));
        let from_json = serde_json::from_str::<Value>(&serde_json::to_string(&list).unwrap()).unwrap();
        let from_bytes = postcard::from_bytes::<Value>(&postcard::to_allocvec(&list).unwrap()).unwrap();
        assert!(from_json.identical(&list) && from_bytes.identical(&list), "{list}");
        let swapped = list.items().iter().rev().cloned().collect::<List>();
        assert!(!from_json.identical(&Value::from(swapped)), "{list}");
    }
}
