//! The keys of values, which databases store.

use crate::value::read;
use std::collections::HashSet;
use xsd_rs::{Datatype, List, Value};

/// The texts of the identity key and of the equality key.
fn keys(value: &Value) -> (String, Option<String>) {
    let (identity, equality) = (value.identity_key(), value.equality_key());
    assert_eq!(
        (identity.to_string().as_str(), identity.as_str()),
        (identity.as_str(), String::from(identity.clone()).as_str())
    );
    (identity.into(), equality.map(String::from))
}

/// The list of the values of these literals.
fn list(datatype: Datatype, literals: &[&str]) -> Value {
    let items = literals.iter().flat_map(|literal| read(datatype, literal).items().to_vec());
    Value::from(items.collect::<List>())
}

/// Literals with the text of the identity key and that of the equality key. The seconds of the dates and times are counted
/// from 0001-01-01T00:00:00 with a calendar of another program, where a year that is absent is 1972, a month December and
/// a day the last one of the month.
const TEXTS: [(Datatype, &str, &str, &str); 25] = [
    (Datatype::Token, "a: b", "string:a: b", "string:a: b"),
    (Datatype::Boolean, "1", "boolean:true", "boolean:true"),
    (Datatype::UnsignedByte, "+07", "decimal:7", "decimal:7"),
    (Datatype::Decimal, "-0.50", "decimal:-0.5", "decimal:-0.5"),
    (Datatype::Float, "-0", "float:-0.0E0", "float:0.0E0"),
    (Datatype::Double, "0", "double:0.0E0", "double:0.0E0"),
    (Datatype::Double, "-1", "double:-1.0E0", "double:-1.0E0"),
    (Datatype::YearMonthDuration, "P0M", "duration:PT0S", "duration:PT0S"),
    (Datatype::Duration, "-P14M", "duration:-P1Y2M", "duration:-P1Y2M"),
    (
        Datatype::DateTime,
        "2002-10-10T12:00:00Z",
        "dateTime:2002-10-10T12:00:00Z",
        "dateTime:63169848000Z",
    ),
    (
        Datatype::DateTime,
        "2002-10-10T13:00:00.50+01:00",
        "dateTime:2002-10-10T13:00:00.5+01:00",
        "dateTime:63169848000.5Z",
    ),
    (
        Datatype::DateTime,
        "2002-10-10T12:00:00",
        "dateTime:2002-10-10T12:00:00",
        "dateTime:63169848000",
    ),
    (Datatype::DateTime, "0001-01-01T00:00:00", "dateTime:0001-01-01T00:00:00", "dateTime:0"),
    (
        Datatype::DateTime,
        "0000-12-31T23:59:59.5Z",
        "dateTime:0000-12-31T23:59:59.5Z",
        "dateTime:-0.5Z",
    ),
    (Datatype::Time, "12:00:00Z", "time:12:00:00Z", "time:62230248000Z"),
    (Datatype::Date, "2002-10-10+12:00", "date:2002-10-10+12:00", "date:63169761600Z"),
    (Datatype::GYearMonth, "2002-02", "gYearMonth:2002-02", "gYearMonth:63150451200"),
    (Datatype::GYear, "2002", "gYear:2002", "gYear:63176889600"),
    (Datatype::GMonthDay, "--02-29", "gMonthDay:--02-29", "gMonthDay:62203766400"),
    (Datatype::GDay, "---15", "gDay:---15", "gDay:62228822400"),
    (Datatype::GMonth, "--02", "gMonth:--02", "gMonth:62203766400"),
    (Datatype::HexBinary, "0fb7", "hexBinary:0FB7", "hexBinary:0FB7"),
    (Datatype::Base64Binary, "AQ ID", "base64Binary:AQID", "base64Binary:AQID"),
    (Datatype::AnyUri, "a b", "anyURI:a b", "anyURI:a b"),
    (Datatype::QName, "p:a", "QName:{http://example.org/}a", "QName:{http://example.org/}a"),
];

#[test]
fn val_15_the_text_of_a_key_is_that_of_the_documentation() {
    for (datatype, literal, identity, equality) in TEXTS {
        assert_eq!(
            keys(&read(datatype, literal)),
            (identity.to_owned(), Some(equality.to_owned())),
            "{literal:?} as {datatype}"
        );
    }
    let decimal = |literals| keys(&list(Datatype::Decimal, literals)).0;
    assert_eq!(decimal(&[]), "list");
    assert_eq!(decimal(&["1", "-20"]), "list 9:decimal:1 11:decimal:-20");
    assert_eq!(keys(&read(Datatype::NmTokens, "\u{e9} b")).0, "list 9:string:\u{e9} 8:string:b");
}

#[test]
fn val_15_two_values_share_a_key_exactly_when_they_are_the_same() {
    let mut values = TEXTS.map(|(datatype, literal, ..)| read(datatype, literal)).to_vec();
    for (datatype, literal) in [
        (Datatype::Double, "-0"),
        (Datatype::Double, "NaN"),
        (Datatype::Float, "NaN"),
        (Datatype::Decimal, "1"),
        (Datatype::Double, "1"),
        (Datatype::String, "1"),
        (Datatype::AnyUri, "1"),
        (Datatype::Date, "2002-10-09-12:00"),
        (Datatype::Date, "2002-10-10+12:00"),
        (Datatype::Date, "2002-10-10"),
        (Datatype::Time, "13:00:00+01:00"),
        (Datatype::Time, "12:00:00"),
        (Datatype::GYear, "2002Z"),
        (Datatype::HexBinary, "010203"),
        (Datatype::DayTimeDuration, "PT0S"),
        (Datatype::QName, "a"),
    ] {
        values.push(read(datatype, literal));
    }
    for literals in [&[][..], &["1"], &["1", "2"], &["2", "1"], &["1", "NaN"], &["-0", "1"], &["0", "1"]] {
        values.push(list(Datatype::Double, literals));
    }
    values.push(list(Datatype::Decimal, &["1", "2"]));
    // Without the numbers of bytes, the text of one item would read as the keys of two.
    values.push(list(Datatype::String, &["1", "2 string:3"]));
    values.push(list(Datatype::String, &["1", "2", "3"]));
    for one in &values {
        for other in &values {
            let ((identity, equality), (other_identity, other_equality)) = (keys(one), keys(other));
            assert_eq!(identity == other_identity, one.identical(other), "{identity} and {other_identity}");
            assert_eq!(
                equality.is_some() && equality == other_equality,
                one == other,
                "{identity} and {other_identity}"
            );
        }
    }
}

#[test]
fn val_15_a_value_that_holds_nan_has_no_equality_key() {
    for value in [
        read(Datatype::Double, "NaN"),
        read(Datatype::Float, "NaN"),
        list(Datatype::Double, &["1", "NaN"]),
    ] {
        assert_eq!(value.equality_key(), None);
        let twice = [value.identity_key(), value.identity_key()].into_iter().collect::<HashSet<_>>();
        assert_eq!(twice.len(), 1);
    }
}

#[test]
fn val_15_a_key_does_not_depend_on_the_form_of_a_number() {
    let digits = "340282366920938463463374607431768211456";
    for (one, other) in [
        (digits.to_owned(), format!("+00{digits}.000")),
        (format!("0.{digits}"), format!(".{digits}0")),
        (String::from("1"), String::from("1.0000000000000000000000000000000000000000000")),
    ] {
        assert_eq!(keys(&read(Datatype::Decimal, &one)), keys(&read(Datatype::Decimal, &other)));
        assert_eq!(keys(&read(Datatype::Decimal, &one)).0, format!("decimal:{one}"));
    }
}
