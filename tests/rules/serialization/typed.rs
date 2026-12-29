//! `TypedValue`.

use crate::serialization::{assert_forms, json_refusal, short_text};
use xsd_rs::{
    Datatype,
    List,
    TypedValue,
    Value,
    name::{Entities, Entity, Notation, QName},
};

/// Whether two typed values have one datatype and identical values.
fn is_same(one: &TypedValue, other: &TypedValue) -> bool {
    one.simple_type() == other.simple_type() && one.value().identical(other.value())
}

/// Asserts that a typed value is written as the IRI of its datatype and as its value, which is this JSON and these bytes.
fn assert_pair(typed: &TypedValue, name: &str, json: &str, bytes: &[u8]) {
    let iri = format!("http://www.w3.org/2001/XMLSchema#{name}");
    let bytes = [short_text(&iri).as_slice(), bytes].concat();
    assert_forms(typed, &format!("[\"{iri}\",{json}]"), &bytes, is_same);
    // It is the pair that a caller can write without the type.
    let pair = serde_json::to_string(&(typed.nearest_built_in(), typed.value())).unwrap();
    assert_eq!(serde_json::to_string(typed).unwrap(), pair);
}

#[test]
fn ser_6_a_typed_value_is_the_pair_of_its_datatype_and_its_value() {
    let rows: [(Datatype, &str, &str, &[u8]); 6] = [
        (Datatype::UnsignedByte, "+042", r#"{"decimal":"42"}"#, b"\x02\x0242"),
        (Datatype::YearMonthDuration, "P0Y", r#"{"duration":"PT0S"}"#, b"\x05\x04PT0S"),
        (Datatype::DayTimeDuration, "PT0S", r#"{"duration":"PT0S"}"#, b"\x05\x04PT0S"),
        (Datatype::Double, "NaN", r#"{"double":"NaN"}"#, b"\x04\x03NaN"),
        (Datatype::Boolean, "1", r#"{"boolean":true}"#, b"\x01\x01"),
        (
            Datatype::NmTokens,
            "a b",
            r#"{"list":[{"string":"a"},{"string":"b"}]}"#,
            b"\x13\x02\x00\x01a\x00\x01b",
        ),
    ];
    for (datatype, literal, json, bytes) in rows {
        let typed = datatype.parse_typed(literal).unwrap();
        assert_pair(&typed, datatype.name(), json, bytes);
        let read = serde_json::from_str::<TypedValue>(&serde_json::to_string(&typed).unwrap()).unwrap();
        assert_eq!(read.to_string(), typed.to_string(), "{datatype}");
    }
}

#[test]
fn ser_6_a_name_that_needs_a_declaration_reads_back_without_a_context() {
    let entity = |name: &str| Entity::assume_declared(name.parse().unwrap());
    assert_pair(&TypedValue::from(entity("logo")), "ENTITY", r#"{"string":"logo"}"#, b"\x00\x04logo");
    let entities = Entities::try_from(vec![entity("a"), entity("b")]).unwrap();
    let json = r#"{"list":[{"string":"a"},{"string":"b"}]}"#;
    assert_pair(&TypedValue::from(entities), "ENTITIES", json, b"\x13\x02\x00\x01a\x00\x01b");

    let name = QName::new("http://example.org/", "a").unwrap();
    let (json, bytes) = (r#"{"namespace":"http://example.org/","local":"a"}"#, b"\x01\x13http://example.org/\x01a");
    let tagged = |tag: &str, index: u8| (format!("{{\"{tag}\":{json}}}"), [&[index], bytes.as_slice()].concat());
    let (json, bytes) = tagged("QName", 17);
    assert_pair(&TypedValue::from(name.clone()), "QName", &json, &bytes);
    let (json, bytes) = tagged("NOTATION", 18);
    assert_pair(&TypedValue::from(Notation::assume_declared(name)), "NOTATION", &json, &bytes);
}

#[test]
fn ser_6_a_value_outside_the_datatype_is_refused() {
    for (name, json, reason) in [
        ("unsignedByte", r#"{"decimal":"300"}"#, "not an xs:unsignedByte, because "),
        ("integer", r#"{"decimal":"1.5"}"#, "not an xs:integer, because "),
        ("date", r#"{"string":"a"}"#, "not an xs:date, because "),
        ("ENTITY", r#"{"string":"a b"}"#, "not an xs:ENTITY, because "),
        ("ENTITY", r#"{"list":[{"string":"a"},{"string":"b"}]}"#, "not an xs:ENTITY, because "),
        ("ENTITIES", r#"{"list":[]}"#, "not an xs:ENTITIES, because "),
        ("ENTITIES", r#"{"list":[{"string":"a"},{"decimal":"1"}]}"#, "not an xs:ENTITIES, because "),
        ("maxInclusive", r#"{"decimal":"1"}"#, "invalid value: string "),
    ] {
        let json = format!("[\"http://www.w3.org/2001/XMLSchema#{name}\",{json}]");
        let refusal = json_refusal::<TypedValue>(&json);
        assert!(refusal.starts_with(reason), "{json}: {refusal}");
    }
    let bytes = [short_text("http://www.w3.org/2001/XMLSchema#byte").as_slice(), b"\x02\x03300"].concat();
    assert!(postcard::from_bytes::<TypedValue>(&bytes).is_err());
    for json in ["[]", r#"["http://www.w3.org/2001/XMLSchema#byte"]"#, r#"{"decimal":"1"}"#] {
        assert!(serde_json::from_str::<TypedValue>(json).is_err(), "{json}");
    }
}

#[test]
fn ser_6_an_atomic_value_is_an_entity_and_a_list_of_one() {
    let one = Value::from(Entity::assume_declared("a".parse().unwrap()));
    let list = Value::from(one.items().iter().cloned().collect::<List>());
    for datatype in [Datatype::Entity, Datatype::Entities] {
        for value in [&one, &list] {
            let json = serde_json::to_string(&(datatype, value)).unwrap();
            let read = serde_json::from_str::<TypedValue>(&json).unwrap();
            assert_eq!((read.nearest_built_in(), read.value().identical(&one)), (datatype, true), "{json}");
        }
    }
}

#[test]
fn ser_6_a_value_of_a_definition_is_refused_when_it_is_written() {
    let percentage = Datatype::Byte.restrict().max_inclusive(100).build().unwrap();
    let named = percentage.named("http://example.org/", "percentage").unwrap();
    let words = Datatype::NmTokens.parse_typed("a b").unwrap();
    let anonymous_list = words.simple_type().base_type().unwrap();
    for typed in [percentage.parse_typed("40"), named.parse_typed("40"), anonymous_list.parse_typed("a b")] {
        let typed = typed.unwrap();
        let refusal = serde_json::to_string(&typed).unwrap_err().to_string();
        assert!(refusal.starts_with("only a value of a built-in datatype is written, because "), "{refusal}");
        assert!(refusal.ends_with(&format!("is of `{}`", typed.simple_type())), "{refusal}");
        assert!(postcard::to_allocvec(&typed).is_err(), "{refusal}");
    }
}
