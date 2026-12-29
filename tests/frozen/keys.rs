//! The texts of the two keys, which databases store.
//!
//! The key of an atomic value is the name of its primitive datatype, a colon and a text. The equality key of a date or a
//! time has the seconds from `0001-01-01T00:00:00` to the first moment of the value there, which section E.3.4 of XSD 1.1
//! Part 2 computes, and a `Z` behind them when the value has an offset.

use std::collections::{BTreeSet, HashSet};
use xsd_rs::{
    Context,
    Datatype,
    List,
    Value,
    name::{Notation, QName},
    numeric::Double,
};

/// Each datatype with a literal, the text of its identity key and that of its equality key.
const KEYS: &[(Datatype, &str, &str, &str)] = &[
    (Datatype::String, "a b", "string:a b", "string:a b"),
    (Datatype::Boolean, "1", "boolean:true", "boolean:true"),
    (Datatype::Decimal, "-0.50", "decimal:-0.5", "decimal:-0.5"),
    (Datatype::Float, "-0", "float:-0.0E0", "float:0.0E0"),
    (Datatype::Double, "100", "double:1.0E2", "double:1.0E2"),
    (Datatype::Duration, "-P14M", "duration:-P1Y2M", "duration:-P1Y2M"),
    (
        Datatype::DateTime,
        "2002-10-10T13:00:00.50+01:00",
        "dateTime:2002-10-10T13:00:00.5+01:00",
        "dateTime:63169848000.5Z",
    ),
    (Datatype::Time, "13:00:00+01:00", "time:13:00:00+01:00", "time:62230248000Z"),
    (Datatype::Date, "2002-10-10+13:00", "date:2002-10-10+13:00", "date:63169758000Z"),
    (Datatype::GYearMonth, "2002-10", "gYearMonth:2002-10", "gYearMonth:63171619200"),
    (Datatype::GYear, "2002Z", "gYear:2002Z", "gYear:63176889600Z"),
    (Datatype::GMonthDay, "--02-29", "gMonthDay:--02-29", "gMonthDay:62203766400"),
    (Datatype::GDay, "---15", "gDay:---15", "gDay:62228822400"),
    (Datatype::GMonth, "--02", "gMonth:--02", "gMonth:62203766400"),
    (Datatype::HexBinary, "0fb7", "hexBinary:0FB7", "hexBinary:0FB7"),
    (Datatype::Base64Binary, "A Q I D", "base64Binary:AQID", "base64Binary:AQID"),
    (Datatype::AnyUri, "a b", "anyURI:a b", "anyURI:a b"),
    (Datatype::QName, "p:a", "QName:{http://example.org/}a", "QName:{http://example.org/}a"),
    (Datatype::Notation, "p:a", "NOTATION:{http://example.org/}a", "NOTATION:{http://example.org/}a"),
    (Datatype::NormalizedString, "a b", "string:a b", "string:a b"),
    (Datatype::Token, "a: b", "string:a: b", "string:a: b"),
    (Datatype::Language, "EN", "string:EN", "string:EN"),
    (Datatype::NmToken, "-1", "string:-1", "string:-1"),
    (Datatype::NmTokens, "a bc", "list 8:string:a 9:string:bc", "list 8:string:a 9:string:bc"),
    (Datatype::Name, ":a", "string::a", "string::a"),
    (Datatype::NcName, "a", "string:a", "string:a"),
    (Datatype::Id, "a", "string:a", "string:a"),
    (Datatype::IdRef, "a", "string:a", "string:a"),
    (Datatype::IdRefs, "a", "string:a", "string:a"),
    (Datatype::Entity, "a", "string:a", "string:a"),
    (Datatype::Entities, "a bc", "list 8:string:a 9:string:bc", "list 8:string:a 9:string:bc"),
    (Datatype::Integer, "+007", "decimal:7", "decimal:7"),
    (Datatype::NonPositiveInteger, "-0", "decimal:0", "decimal:0"),
    (Datatype::NegativeInteger, "-07", "decimal:-7", "decimal:-7"),
    (Datatype::Long, "+07", "decimal:7", "decimal:7"),
    (Datatype::Int, "+07", "decimal:7", "decimal:7"),
    (Datatype::Short, "+07", "decimal:7", "decimal:7"),
    (Datatype::Byte, "-0128", "decimal:-128", "decimal:-128"),
    (Datatype::NonNegativeInteger, "-0", "decimal:0", "decimal:0"),
    (Datatype::UnsignedLong, "+07", "decimal:7", "decimal:7"),
    (Datatype::UnsignedInt, "+07", "decimal:7", "decimal:7"),
    (Datatype::UnsignedShort, "+07", "decimal:7", "decimal:7"),
    (Datatype::UnsignedByte, "-0", "decimal:0", "decimal:0"),
    (Datatype::PositiveInteger, "+07", "decimal:7", "decimal:7"),
    (Datatype::YearMonthDuration, "P0M", "duration:PT0S", "duration:PT0S"),
    (Datatype::DayTimeDuration, "PT24H", "duration:P1D", "duration:P1D"),
    (
        Datatype::DateTimeStamp,
        "2002-10-10T12:00:00Z",
        "dateTime:2002-10-10T12:00:00Z",
        "dateTime:63169848000Z",
    ),
];

/// The value of a literal.
fn read(datatype: Datatype, literal: &str) -> Value {
    let context = Context::new().namespace("p", "http://example.org/").unparsed_entity("a").unparsed_entity("bc");
    if datatype == Datatype::Notation {
        // No literal has a value under the datatype itself.
        let name = xsd_rs::parse_in::<QName>(literal, &context).unwrap();
        return Value::from(Notation::assume_declared(name));
    }
    datatype.parse_in(literal, &context).unwrap()
}

/// The texts of the identity key and of the equality key.
fn keys(value: &Value) -> (String, Option<String>) {
    (value.identity_key().into(), value.equality_key().map(String::from))
}

#[test]
fn a_value_of_each_datatype_has_the_keys_of_the_table() {
    for (datatype, literal, identity, equality) in KEYS {
        let expected = (String::from(*identity), Some(String::from(*equality)));
        assert_eq!(keys(&read(*datatype, literal)), expected, "{literal:?} as {datatype}");
    }
    let expected = Datatype::all().into_iter().filter(|datatype| !datatype.is_special());
    assert_eq!(KEYS.iter().map(|(datatype, ..)| *datatype).collect::<Vec<_>>(), expected.collect::<Vec<_>>());
}

#[test]
fn a_list_has_the_keys_of_its_items_behind_their_lengths_in_bytes() {
    let list = |literals: &[&str]| {
        let items = literals.iter().flat_map(|literal| read(Datatype::Token, literal).items().to_vec());
        keys(&Value::from(items.collect::<List>())).0
    };
    assert_eq!(list(&[]), "list");
    assert_eq!(list(&["\u{e9}", "a b"]), "list 9:string:\u{e9} 10:string:a b");
    assert_eq!(list(&["a b"]), "string:a b");
}

#[test]
fn the_seconds_in_a_key_are_counted_from_the_start_of_year_one() {
    for (datatype, literal, equality) in [
        (Datatype::DateTime, "0001-01-01T00:00:00", "dateTime:0"),
        (Datatype::DateTime, "0000-12-31T23:59:59.5Z", "dateTime:-0.5Z"),
        (Datatype::DateTime, "2002-10-10T12:00:00", "dateTime:63169848000"),
        (Datatype::Date, "2002-10-10", "date:63169804800"),
        (Datatype::GYear, "2002", "gYear:63176889600"),
        (Datatype::Time, "12:00:00Z", "time:62230248000Z"),
    ] {
        assert_eq!(keys(&read(datatype, literal)).1.as_deref(), Some(equality), "{literal:?} as {datatype}");
    }
}

#[test]
fn the_two_zeros_share_an_equality_key_and_no_identity_key() {
    let key = |identity: &str| (String::from(identity), Some(String::from("double:0.0E0")));
    assert_eq!(keys(&read(Datatype::Double, "0")), key("double:0.0E0"));
    assert_eq!(keys(&read(Datatype::Double, "-0")), key("double:-0.0E0"));
}

#[test]
fn a_value_that_holds_nan_has_an_identity_key_alone() {
    assert_eq!(keys(&read(Datatype::Double, "NaN")), (String::from("double:NaN"), None));
    assert_eq!(keys(&read(Datatype::Float, "NaN")), (String::from("float:NaN"), None));
    let list = [1.0, f64::NAN].map(|number| Value::from(Double::new(number)));
    let key = keys(&Value::from(list.into_iter().collect::<List>()));
    assert_eq!(key, (String::from("list 12:double:1.0E0 10:double:NaN"), None));
}

#[test]
fn two_keys_are_equal_exactly_when_their_texts_are() {
    let values = KEYS.iter().map(|(datatype, literal, ..)| read(*datatype, literal)).collect::<Vec<_>>();
    let texts = KEYS.iter().map(|(_, _, identity, _)| *identity).collect::<HashSet<_>>();
    assert_eq!(values.iter().map(Value::identity_key).collect::<HashSet<_>>().len(), texts.len());
    assert_eq!(values.iter().map(Value::identity_key).collect::<BTreeSet<_>>().len(), texts.len());
    for value in &values {
        let (identity, equality) = (value.identity_key(), value.equality_key().unwrap());
        assert_eq!((identity.to_string().as_str(), identity.as_str()), (identity.as_str(), keys(value).0.as_str()));
        assert_eq!(
            (equality.to_string().as_str(), Some(equality.as_str())),
            (equality.as_str(), keys(value).1.as_deref())
        );
    }
}
