//! The order of all values, which is for sorting.

use std::cmp::Ordering;
use xsd_rs::{
    Context,
    Datatype,
    List,
    Primitive,
    Value,
    XsdType,
    binary::{Base64Binary, HexBinary},
    name::{NmTokens, Notation, QName},
    numeric::{Decimal, Double, Float},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, Time, YearMonthDuration},
    text::XmlString,
    uri::AnyUri,
};

/// Asserts that each value comes before those behind it, by the order of its type and by that of a `Value`.
fn assert_in_order<T: XsdType>(values: &[T]) {
    for (index, one) in values.iter().enumerate() {
        for (other_index, other) in values.iter().enumerate() {
            let order = index.cmp(&other_index);
            assert_eq!(one.total_cmp(other), order, "{one} and {other}");
            let (value, other_value): (Value, Value) = (one.clone().into(), other.clone().into());
            assert_eq!(value.total_cmp(&other_value), order, "{one} and {other}");
        }
    }
}

/// Asserts that the values of these literals are in the order in which they are given.
fn assert_sorted<T: XsdType>(literals: &[&str]) {
    let context = Context::new().namespace("a", "http://example.org/a").namespace("b", "http://example.org/B");
    let values = literals.iter().map(|literal| xsd_rs::parse_in::<T>(literal, &context).unwrap());
    assert_in_order(&values.collect::<Vec<_>>());
}

#[test]
fn rel_8_numbers_are_ordered_by_size_and_nan_comes_last() {
    assert_sorted::<Decimal>(&["-10", "-9.5", "0", "0.05", "0.5", "9", "10", "100000000000000000000000000000000000000000"]);
    assert_sorted::<i8>(&["-128", "-1", "0", "1", "127"]);
    let literals = ["-INF", "-1E9", "-1E-9", "-0", "0", "1E-9", "9", "10", "INF", "NaN"];
    assert_sorted::<Float>(&literals);
    assert_sorted::<Double>(&literals);
    // Rust has a NaN with a sign and one without, and XSD has one NaN.
    let (nan, infinity) = (Double::new(-f64::NAN), Double::new(f64::INFINITY));
    assert_eq!(nan.total_cmp(&Double::new(f64::NAN)), Ordering::Equal);
    assert_eq!((nan.total_cmp(&infinity), infinity.total_cmp(&nan)), (Ordering::Greater, Ordering::Less));
}

#[test]
fn rel_8_a_date_or_a_time_without_an_offset_counts_as_one_at_utc() {
    assert_sorted::<DateTime>(&[
        "2025-03-01T12:00:00+02:00",
        "2025-03-01T11:30:00",
        // These five start at one moment when the first one counts as a value at UTC.
        "2025-03-01T12:00:00",
        "2025-02-28T22:00:00-14:00",
        "2025-03-01T07:00:00-05:00",
        "2025-03-01T12:00:00Z",
        "2025-03-02T02:00:00+14:00",
        "2025-03-01T12:00:00.000000001",
    ]);
    assert_sorted::<DateTimeStamp>(&["2025-03-01T07:00:00-05:00", "2025-03-01T12:00:00Z", "2025-03-01T08:00:00-05:00"]);
    assert_sorted::<Date>(&["2025-02-28", "2025-02-28Z", "2025-03-01+14:00", "2025-02-28-14:00", "2025-03-01"]);
    assert_sorted::<Time>(&["02:00:00+03:00", "00:00:00", "00:00:00Z", "02:00:00Z", "23:00:00-03:00"]);
    assert_sorted::<GDay>(&["---15", "---15-11:00", "---16+13:00", "---16"]);
}

#[test]
fn rel_8_durations_are_ordered_by_the_first_date_that_tells_them_apart() {
    // From 1 September 1696 a month has 30 days, and from 1 February 1697 it has 28. A month back they have 31 each, and from
    // 1 March 1903 it has 28.
    assert_sorted::<Duration>(&["P28D", "P29D", "P1M", "P30D", "P31D", "P32D"]);
    assert_sorted::<Duration>(&["-P32D", "-P31D", "-P1M", "-P30D", "-P28D", "PT0S"]);
    // The first two dates lead to a year of 365 days, and the third one to a year of 366.
    assert_sorted::<Duration>(&["P364D", "P365D", "P1Y", "P366D", "P367D"]);
    // 400 years have 146,097 days from every date.
    assert_sorted::<Duration>(&["P146096D", "P146097D", "P400Y", "P146098D"]);
    assert_sorted::<Duration>(&["-P146098D", "-P400Y", "-P146097D", "-P146096D"]);
    // From 1 September 1696 the second and the third one lead 2^128 − 1 seconds far, which is the most that 128 bits hold. The
    // last one leads a second further.
    assert_sorted::<Duration>(&[
        "P1MT340282366920938463463374607431765619454S",
        "P1MT340282366920938463463374607431765619455S",
        "PT340282366920938463463374607431768211455S",
        "P1MT340282366920938463463374607431765619456S",
    ]);
    assert_sorted::<YearMonthDuration>(&["-P1Y", "-P1M", "P0M", "P11M", "P1Y"]);
    assert_sorted::<DayTimeDuration>(&["-P1D", "-PT0.5S", "PT0S", "PT59.9S", "PT1M"]);
}

#[test]
fn rel_8_texts_are_ordered_by_code_points() {
    // UTF-16 has U+10000 before U+FF21.
    assert_sorted::<XmlString>(&["", " ", "10", "9", "B", "a", "a b", "ab", "\u{e9}", "\u{ff21}", "\u{10000}"]);
    assert_sorted::<AnyUri>(&["", "http://example.org/", "http://example.org/a", "urn:a"]);
    assert_sorted::<NmTokens>(&["B", "a", "a B", "a b", "a b c", "ab"]);
}

#[test]
fn rel_8_octets_are_ordered_by_their_numbers_and_false_comes_before_true() {
    assert_sorted::<HexBinary>(&["", "00", "0001", "01", "7F", "80", "FF"]);
    assert_sorted::<Base64Binary>(&["", "AA==", "AAE=", "/w=="]);
    assert_sorted::<bool>(&["false", "true"]);
}

#[test]
fn rel_8_a_qualified_name_is_ordered_by_its_namespace_first() {
    let names = ["B", "c", "b:B", "b:a", "b:c", "a:a"];
    assert_sorted::<QName>(&names);
    let context = Context::new().namespace("a", "http://example.org/a").namespace("b", "http://example.org/B");
    let notations = names.map(|name| Notation::assume_declared(xsd_rs::parse_in(name, &context).unwrap()));
    assert_in_order(&notations);
}

/// The value of a literal.
fn value(datatype: Datatype, literal: &str) -> Value {
    datatype.parse(literal).unwrap()
}

/// A list of values.
fn list(items: &[&Value]) -> Value {
    Value::from(items.iter().map(|item| (*item).clone()).collect::<List>())
}

/// Asserts that each value comes before those behind it.
fn assert_values_in_order(values: &[Value]) {
    for (index, one) in values.iter().enumerate() {
        for (other_index, other) in values.iter().enumerate() {
            assert_eq!(one.total_cmp(other), index.cmp(&other_index), "{one} and {other}");
        }
    }
}

#[test]
fn rel_9_values_of_two_primitive_datatypes_are_in_the_order_of_these() {
    let literals = [
        "z",
        "true",
        "9",
        "8",
        "7",
        "P1D",
        "2000-01-01T00:00:00",
        "00:00:00",
        "1999-01-01",
        "1999-01",
        "1999",
        "--01-01",
        "---01",
        "--01",
        "00",
        "AA==",
        "a",
    ];
    let values = Primitive::all()
        .into_iter()
        .zip(literals)
        .map(|(primitive, literal)| value(primitive.into(), literal));
    let name = QName::new("", "a").unwrap();
    let names = [Value::from(name.clone()), Value::from(Notation::assume_declared(name))];
    let values = values.chain(names).collect::<Vec<_>>();
    assert_eq!(values.iter().filter_map(Value::primitive).collect::<Vec<_>>(), Primitive::all());
    assert_values_in_order(&values);
}

#[test]
fn rel_9_lists_are_ordered_by_the_first_items_that_differ() {
    let (one, two) = (value(Datatype::Integer, "1"), value(Datatype::Integer, "2"));
    let (double, text) = (value(Datatype::Double, "0"), value(Datatype::Token, "z"));
    assert_values_in_order(&[
        list(&[]),
        text.clone(),
        one.clone(),
        list(&[&one, &text]),
        list(&[&one, &one]),
        list(&[&one, &one, &one]),
        list(&[&one, &two]),
        list(&[&one, &double]),
        two.clone(),
        double,
    ]);
    // A list of one item is that item.
    assert_eq!(list(&[&one]).total_cmp(&one), Ordering::Equal);
    assert_eq!(
        (list(&[&one]).total_cmp(&two), two.total_cmp(&list(&[&one]))),
        (Ordering::Less, Ordering::Greater)
    );
    // A value does not know the datatype that read it.
    assert_eq!(value(Datatype::Byte, "+1").total_cmp(&value(Datatype::Decimal, "1.0")), Ordering::Equal);
}
