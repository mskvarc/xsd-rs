//! `QName` and `Notation`.

use crate::serialization::{assert_forms, json_refusal};
use csv::{ReaderBuilder, WriterBuilder};
use serde::{
    Deserialize,
    de::value::{Error, MapDeserializer},
};
use xsd_rs::name::{Notation, QName};

/// A name in the namespace of the examples.
fn example(local_part: &str) -> QName {
    QName::new("http://example.org/", local_part).unwrap()
}

#[test]
fn ser_2_a_name_is_a_structure_of_its_namespace_and_its_local_part() {
    let json = r#"{"namespace":"http://example.org/","local":"a"}"#;
    assert_forms(&example("a"), json, b"\x01\x13http://example.org/\x01a", PartialEq::eq);
    let notation = Notation::assume_declared(example("a"));
    assert_forms(&notation, json, b"\x01\x13http://example.org/\x01a", PartialEq::eq);
}

#[test]
fn ser_2_a_name_in_no_namespace_has_both_fields_too() {
    let name = QName::without_namespace("a".parse().unwrap());
    let json = r#"{"namespace":null,"local":"a"}"#;
    assert_forms(&name, json, b"\x00\x01a", PartialEq::eq);
    assert_forms(&Notation::assume_declared(name.clone()), json, b"\x00\x01a", PartialEq::eq);
    // TOML has no null, and its crate leaves out a field without a value.
    assert_eq!(toml::to_string(&name).unwrap(), "local = \"a\"\n");
    assert_eq!(toml::from_str::<QName>("local = 'a'").unwrap(), name);
    for json in [r#"{"local":"a"}"#, r#"{"namespace":"","local":"a"}"#, r#"[null,"a"]"#] {
        assert_eq!(serde_json::from_str::<QName>(json).unwrap(), name, "{json}");
    }
}

#[test]
fn ser_2_a_name_reads_back_from_a_text_format_without_names_of_fields() {
    let none = QName::without_namespace("a".parse().unwrap());
    let names = [(1_u8, none.clone()), (2, example("b")), (3, none)];
    let mut writer = WriterBuilder::new().has_headers(false).from_writer(Vec::new());
    for row in &names {
        writer.serialize(row).unwrap();
    }
    let text = String::from_utf8(writer.into_inner().unwrap()).unwrap();
    assert_eq!(text, "1,,a\n2,http://example.org/,b\n3,,a\n");
    let mut reader = ReaderBuilder::new().has_headers(false).from_reader(text.as_bytes());
    let read = reader.deserialize().collect::<Result<Vec<(u8, QName)>, _>>().unwrap();
    assert_eq!(read, names);
    let mut reader = ReaderBuilder::new().has_headers(false).from_reader(text.as_bytes());
    let read = reader.deserialize().collect::<Result<Vec<(u8, Notation)>, _>>().unwrap();
    assert!(read.iter().map(|(_, notation)| notation.name()).eq(names.iter().map(|(_, name)| name)));
}

#[test]
fn ser_2_the_fields_come_in_any_order_and_by_any_name_that_serde_has_for_them() {
    let json = r#"{"local":"a","namespace":"http://example.org/"}"#;
    assert_eq!(serde_json::from_str::<QName>(json).unwrap(), example("a"));
    let name = QName::without_namespace("a".parse().unwrap());
    let by_index = MapDeserializer::<_, Error>::new([(1_u64, "a")].into_iter());
    assert_eq!(QName::deserialize(by_index).unwrap(), name);
    let by_bytes = MapDeserializer::<_, Error>::new([(b"local".as_slice(), "a")].into_iter());
    assert_eq!(QName::deserialize(by_bytes).unwrap(), name);
    let no_text = MapDeserializer::<_, Error>::new([(b"\xFF".as_slice(), "a")].into_iter());
    assert!(QName::deserialize(no_text).is_err());
}

#[test]
fn ser_2_another_structure_is_refused() {
    let refused = [
        (r#"{"namespace":"http://example.org/"}"#, "missing field `local`"),
        // Without an error the name would lose its namespace.
        (
            r#"{"namespaces":"http://example.org/","local":"a"}"#,
            "unknown field `namespaces`, expected `namespace` or `local`",
        ),
        (r#"{"local":"a","local":"b"}"#, "duplicate field `local`"),
        (r#"{"namespace":null,"namespace":null,"local":"a"}"#, "duplicate field `namespace`"),
        (r#"{"local":"ex:a"}"#, "not an xs:QName, because "),
        (r#"{"local":""}"#, "not an xs:QName, because "),
        (r#"{"namespace":"\u0001","local":"a"}"#, "not an xs:QName, because "),
        (
            r#"["http://example.org/"]"#,
            "invalid length 1, expected a structure with the fields `namespace` and `local`",
        ),
        ("[]", "invalid length 0, expected a structure with the fields `namespace` and `local`"),
        (
            r#""ex:a""#,
            "invalid type: string \"ex:a\", expected a structure with the fields `namespace` and `local`",
        ),
    ];
    for (json, reason) in refused {
        let refusal = json_refusal::<QName>(json);
        assert!(refusal.starts_with(reason), "{json}: {refusal}");
        assert!(serde_json::from_str::<Notation>(json).is_err(), "{json}");
    }
    let unknown = MapDeserializer::<_, Error>::new([(2_u64, "a")].into_iter());
    let refusal = QName::deserialize(unknown).unwrap_err().to_string();
    assert_eq!(
        refusal,
        "invalid value: integer `2`, expected the name of a field or its index, which is less than 2"
    );
}
