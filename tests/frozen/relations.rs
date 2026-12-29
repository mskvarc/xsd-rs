//! Identity, equality and order (XSD 1.1 Part 2 sections 2.2.1 to 2.2.3).

use std::{
    cmp::Ordering,
    fmt::Debug,
    hash::{BuildHasher, BuildHasherDefault, DefaultHasher, Hash},
};
use xsd_rs::{
    Context,
    Datatype,
    List,
    Value,
    XsdType,
    binary::HexBinary,
    numeric::{Decimal, Double, Integer},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonthDay, Time, YearMonthDuration},
    text::Token,
};

/// How the first of two values stands to the second.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Relation {
    /// Nothing tells the two apart, and they are equal.
    Identical,
    /// They are equal and not identical.
    Equal,
    /// The first is less than the second.
    Less,
    /// They are neither equal nor ordered.
    Apart,
}

/// Two literals of each datatype with the relation of their values.
const PAIRS: &[(Datatype, &str, &str, Relation)] = &[
    (Datatype::Decimal, "2.0", "2.00", Relation::Identical),
    (Datatype::Decimal, "-0", "0", Relation::Identical),
    (Datatype::Decimal, "-1.1", "-1", Relation::Less),
    (Datatype::Decimal, "9.99999999999999999999999999999999999999999", "10", Relation::Less),
    (Datatype::Float, "-0", "0", Relation::Equal),
    (Datatype::Float, "1", "1.0E0", Relation::Identical),
    (Datatype::Float, "-INF", "-3E38", Relation::Less),
    (Datatype::Float, "3E38", "INF", Relation::Less),
    (Datatype::Float, "NaN", "0", Relation::Apart),
    (Datatype::Double, "-0", "0", Relation::Equal),
    (Datatype::Double, "-1", "-0", Relation::Less),
    (Datatype::Double, "INF", "NaN", Relation::Apart),
    (Datatype::Duration, "P1Y", "P12M", Relation::Identical),
    (Datatype::Duration, "P1D", "PT24H", Relation::Identical),
    (Datatype::Duration, "P27D", "P1M", Relation::Less),
    (Datatype::Duration, "P1M", "P28D", Relation::Apart),
    (Datatype::Duration, "P1M", "P30D", Relation::Apart),
    (Datatype::Duration, "P1M", "P31D", Relation::Apart),
    (Datatype::Duration, "P1M", "P32D", Relation::Less),
    (Datatype::Duration, "P364D", "P1Y", Relation::Less),
    (Datatype::Duration, "P1Y", "P365D", Relation::Apart),
    (Datatype::Duration, "P1Y", "P367D", Relation::Less),
    (Datatype::Duration, "P400Y", "P146097D", Relation::Apart),
    (Datatype::YearMonthDuration, "-P1M", "P0M", Relation::Less),
    (Datatype::DayTimeDuration, "PT59.9S", "PT1M", Relation::Less),
    (Datatype::DateTime, "2002-10-10T12:00:00-05:00", "2002-10-10T17:00:00Z", Relation::Equal),
    (Datatype::DateTime, "2002-10-10T12:00:00Z", "2002-10-10T12:00:00-05:00", Relation::Less),
    (Datatype::DateTime, "1999-12-31T24:00:00", "2000-01-01T00:00:00", Relation::Identical),
    (Datatype::DateTime, "2000-01-01T00:00:00Z", "2000-01-01T00:00:00-00:00", Relation::Identical),
    (Datatype::DateTime, "2000-01-15T12:00:00", "2000-01-16T12:00:00Z", Relation::Less),
    (Datatype::DateTime, "2000-01-15T12:00:00Z", "2000-01-16T12:00:00", Relation::Less),
    (Datatype::DateTime, "2000-01-16T12:00:00", "2000-01-16T12:00:00Z", Relation::Apart),
    (Datatype::DateTime, "2000-01-01T12:00:00", "1999-12-31T23:00:00Z", Relation::Apart),
    (Datatype::DateTime, "2000-01-01T00:00:00Z", "2000-01-01T14:00:00", Relation::Apart),
    (Datatype::DateTime, "2000-01-01T00:00:00Z", "2000-01-01T14:00:00.000000001", Relation::Less),
    (Datatype::DateTime, "-0001-12-31T00:00:00", "0000-01-01T00:00:00", Relation::Less),
    (
        Datatype::DateTimeStamp,
        "2002-10-10T12:00:00+14:00",
        "2002-10-10T12:00:00-14:00",
        Relation::Less,
    ),
    (Datatype::Time, "05:00:00-03:00", "10:00:00+02:00", Relation::Equal),
    (Datatype::Time, "24:00:00", "00:00:00", Relation::Identical),
    (Datatype::Time, "02:00:00Z", "23:00:00-03:00", Relation::Less),
    (Datatype::Time, "12:00:00", "12:00:00Z", Relation::Apart),
    (Datatype::Date, "2000-01-01+13:00", "1999-12-31-11:00", Relation::Equal),
    (Datatype::Date, "2000-01-01", "2000-01-02", Relation::Less),
    (Datatype::Date, "2000-01-01", "2000-01-01Z", Relation::Apart),
    (Datatype::GYearMonth, "2000-01", "2000-02", Relation::Less),
    (Datatype::GYear, "-0001", "0000", Relation::Less),
    (Datatype::GYear, "2000", "2000Z", Relation::Apart),
    (Datatype::GMonthDay, "--12-12+13:00", "--12-12+11:00", Relation::Less),
    (Datatype::GMonthDay, "--02-28", "--02-29", Relation::Less),
    (Datatype::GDay, "---15", "---16", Relation::Less),
    (Datatype::GDay, "---16+13:00", "---15-13:00", Relation::Less),
    (Datatype::GDay, "---15-11:00", "---16+13:00", Relation::Equal),
    (Datatype::GDay, "---15-13:00", "---16", Relation::Apart),
    (Datatype::GDay, "---01+13:00", "---31-13:00", Relation::Less),
    (Datatype::GMonth, "--01", "--12", Relation::Less),
    (Datatype::String, "a", "a", Relation::Identical),
    (Datatype::String, "a", "b", Relation::Apart),
    (Datatype::String, "\u{e9}", "e\u{301}", Relation::Apart),
    (Datatype::Language, "en", "EN", Relation::Apart),
    (Datatype::Boolean, "1", "true", Relation::Identical),
    (Datatype::Boolean, "false", "true", Relation::Apart),
    (Datatype::HexBinary, "0fb7", "0FB7", Relation::Identical),
    (Datatype::HexBinary, "00", "01", Relation::Apart),
    (Datatype::Base64Binary, "AQ ID", "AQID", Relation::Identical),
    (Datatype::AnyUri, "http://example.org/%7e", "http://example.org/~", Relation::Apart),
    (Datatype::QName, "p:a", "q:a", Relation::Identical),
    (Datatype::QName, "p:a", "a", Relation::Apart),
    (Datatype::NmTokens, "a b", "a b", Relation::Identical),
    (Datatype::NmTokens, "a b", "b a", Relation::Apart),
    (Datatype::NmTokens, "a", "a a", Relation::Apart),
];

/// The value of a literal, where the prefixes `p` and `q` stand for one namespace.
fn read(datatype: Datatype, literal: &str) -> Value {
    let context = Context::new().namespace("p", "http://example.org/").namespace("q", "http://example.org/");
    datatype.parse_in(literal, &context).unwrap()
}

/// Asserts that the two values have the relation, whichever comes first.
fn assert_relation(one: &Value, other: &Value, relation: Relation) {
    let (is_identical, is_equal, order) = match relation {
        Relation::Identical => (true, true, Some(Ordering::Equal)),
        Relation::Equal => (false, true, Some(Ordering::Equal)),
        Relation::Less => (false, false, Some(Ordering::Less)),
        Relation::Apart => (false, false, None),
    };
    for (first, second, order) in [(one, other, order), (other, one, order.map(Ordering::reverse))] {
        assert_eq!(first.identical(second), is_identical, "{one} and {other}");
        assert_eq!(first == second, is_equal, "{one} and {other}");
        assert_eq!(first.partial_cmp(second), order, "{one} and {other}");
        assert_eq!(first <= second, order.is_some_and(Ordering::is_le), "{one} and {other}");
    }
}

#[test]
fn two_values_of_one_datatype_have_the_relations_of_the_recommendation() {
    for (datatype, one, other, relation) in PAIRS {
        assert_relation(&read(*datatype, one), &read(*datatype, other), *relation);
    }
}

#[test]
fn nan_is_identical_to_itself_and_equals_nothing() {
    for datatype in [Datatype::Float, Datatype::Double] {
        let nan = read(datatype, "NaN");
        assert!(nan.identical(&read(datatype, "NaN")));
        assert!(nan != nan.clone() && nan.partial_cmp(&nan).is_none());
    }
    // The datatype has one NaN, and an `f64` has many bit patterns for it.
    let other = Value::from(Double::new(f64::from_bits(0xfff8_0000_0000_0001)));
    assert!(other.identical(&read(Datatype::Double, "NaN")));
}

#[test]
fn a_value_does_not_know_the_datatype_that_read_it() {
    for (one, other, relation) in [
        ((Datatype::Byte, "+2"), (Datatype::Decimal, "2.0"), Relation::Identical),
        ((Datatype::UnsignedLong, "2"), (Datatype::Integer, "3"), Relation::Less),
        ((Datatype::Token, "a"), (Datatype::String, "a"), Relation::Identical),
        ((Datatype::YearMonthDuration, "P0M"), (Datatype::DayTimeDuration, "PT0S"), Relation::Identical),
        (
            (Datatype::DateTimeStamp, "2000-01-01T00:00:00Z"),
            (Datatype::DateTime, "2000-01-01T00:00:00Z"),
            Relation::Identical,
        ),
    ] {
        assert_relation(&read(one.0, one.1), &read(other.0, other.1), relation);
    }
}

#[test]
fn values_of_two_primitive_datatypes_are_never_equal_and_have_no_order() {
    for (one, other) in [
        ((Datatype::Decimal, "1"), (Datatype::Double, "1")),
        ((Datatype::Decimal, "1"), (Datatype::Float, "2")),
        ((Datatype::Float, "1"), (Datatype::Double, "1")),
        ((Datatype::String, "a"), (Datatype::AnyUri, "a")),
        ((Datatype::HexBinary, "00"), (Datatype::Base64Binary, "AA==")),
        ((Datatype::Date, "2000-01-01"), (Datatype::DateTime, "2000-01-01T00:00:00")),
    ] {
        assert_relation(&read(one.0, one.1), &read(other.0, other.1), Relation::Apart);
    }
}

#[test]
fn lists_are_compared_item_by_item_and_have_no_order() {
    let list = |numbers: &[f64]| Value::from(numbers.iter().map(|number| Value::from(Double::new(*number))).collect::<List>());
    assert_relation(&list(&[1.0, 2.0]), &list(&[1.0, 2.0]), Relation::Identical);
    assert_relation(&list(&[1.0, 0.0]), &list(&[1.0, -0.0]), Relation::Equal);
    assert_relation(&list(&[1.0, 2.0]), &list(&[1.0, 3.0]), Relation::Apart);
    assert_relation(&list(&[]), &list(&[1.0]), Relation::Apart);
    assert_relation(&list(&[]), &list(&[]), Relation::Identical);
}

#[test]
fn a_list_of_one_item_is_that_item() {
    assert_relation(&read(Datatype::NmTokens, "a"), &read(Datatype::Token, "a"), Relation::Identical);
    assert_relation(&read(Datatype::NmTokens, "a"), &read(Datatype::Token, "b"), Relation::Apart);
}

#[test]
fn a_list_of_one_item_has_the_order_of_that_item() {
    let five = Value::from([Value::from(5)].into_iter().collect::<List>());
    assert_relation(&five, &Value::from(6), Relation::Less);
    assert_relation(&Value::from(4), &five, Relation::Less);
    assert_relation(&five, &Value::from([Value::from(6)].into_iter().collect::<List>()), Relation::Less);
    let two = Value::from([Value::from(5), Value::from(5)].into_iter().collect::<List>());
    assert_relation(&two, &Value::from(6), Relation::Apart);
}

/// The hash of a value.
fn hash<T: Hash>(value: &T) -> u64 {
    BuildHasherDefault::<DefaultHasher>::default().hash_one(value)
}

/// Asserts that two literals have equal values and that the hashes agree.
fn assert_equal_hashes<T: XsdType + Eq + Hash>(one: &str, other: &str) {
    let values = [one, other].map(|literal| xsd_rs::parse::<T>(literal).unwrap());
    assert_eq!(values[0], values[1]);
    assert_eq!(hash(&values[0]), hash(&values[1]), "{one:?} and {other:?} as {}", T::DATATYPE);
}

#[test]
fn equal_values_have_one_hash() {
    assert_equal_hashes::<Decimal>("+01.50", "1.5");
    assert_equal_hashes::<Integer>("-0", "0");
    assert_equal_hashes::<Duration>("P1YT24H", "P12M1D");
    assert_equal_hashes::<DateTime>("2002-10-10T12:00:00-05:00", "2002-10-10T17:00:00Z");
    assert_equal_hashes::<DateTimeStamp>("2002-10-10T12:00:00-05:00", "2002-10-10T17:00:00Z");
    assert_equal_hashes::<Time>("05:00:00-03:00", "10:00:00+02:00");
    assert_equal_hashes::<Date>("2000-01-01+13:00", "1999-12-31-11:00");
    assert_equal_hashes::<GMonthDay>("--01-02+13:00", "--01-01-11:00");
    assert_equal_hashes::<GDay>("---15-11:00", "---16+13:00");
    assert_equal_hashes::<HexBinary>("0fb7", "0FB7");
    assert_equal_hashes::<Token>("a", "a");
}

/// Asserts that a type sorts literals that are given in the order of their values.
fn assert_sorted<T: XsdType + Ord + Debug>(literals: &[&str]) {
    let sorted = literals.iter().map(|literal| xsd_rs::parse::<T>(literal).unwrap()).collect::<Vec<_>>();
    let mut values = sorted.iter().rev().cloned().collect::<Vec<_>>();
    values.sort();
    assert_eq!(values, sorted);
}

#[test]
fn the_types_with_a_total_order_sort_by_it() {
    assert_sorted::<Decimal>(&["-10", "-9.5", "0", "0.05", "0.5", "10"]);
    assert_sorted::<Integer>(&["-100000000000000000000", "-1", "0", "9", "10"]);
    assert_sorted::<DateTimeStamp>(&["2002-10-10T12:00:00+02:00", "2002-10-10T12:00:00Z", "2002-10-10T12:00:00-05:00"]);
    assert_sorted::<YearMonthDuration>(&["-P1Y", "P0M", "P1M", "P1Y"]);
    assert_sorted::<DayTimeDuration>(&["-P1D", "PT0S", "PT0.5S", "PT1S"]);
}

/// Values of every primitive datatype and a list, each before those behind it.
const SORTED: &[(Datatype, &[&str])] = &[
    (Datatype::String, &["", "10", "9", "B", "a", "\u{e9}", "\u{ff21}", "\u{10000}"]),
    (Datatype::Boolean, &["false", "true"]),
    (Datatype::Decimal, &["-10", "-9.5", "0", "9", "10"]),
    (Datatype::Float, &["-INF", "-1", "-0", "0", "1", "INF", "NaN"]),
    (Datatype::Double, &["-INF", "-1", "-0", "0", "1", "INF", "NaN"]),
    (
        Datatype::Duration,
        &[
            "-P31D", "-P1M", "-P30D", "PT0S", "P29D", "P1M", "P30D", "P365D", "P1Y", "P366D", "P146097D", "P400Y",
        ],
    ),
    (
        Datatype::DateTime,
        &[
            "2002-10-10T11:59:59",
            "2002-10-10T12:00:00",
            "2002-10-10T07:00:00-05:00",
            "2002-10-10T12:00:00Z",
            "2002-10-10T14:00:00+02:00",
            "2002-10-10T12:00:01",
        ],
    ),
    (Datatype::Time, &["10:00:00+02:00", "12:00:00", "12:00:00Z", "23:00:00-03:00"]),
    (
        Datatype::Date,
        &["2000-01-01+13:00", "2000-01-01", "2000-01-01Z", "2000-01-01-11:00", "2000-01-02+13:00"],
    ),
    (Datatype::GYearMonth, &["2000-01", "2000-01Z", "2000-02"]),
    (Datatype::GYear, &["-0001", "0000", "0000Z"]),
    (Datatype::GMonthDay, &["--02-28", "--02-29", "--02-29Z"]),
    (Datatype::GDay, &["---15", "---15-11:00", "---16+13:00", "---16"]),
    (Datatype::GMonth, &["--01", "--01Z", "--12"]),
    (Datatype::HexBinary, &["", "00", "0001", "01", "FF"]),
    (Datatype::Base64Binary, &["", "AA==", "/w=="]),
    (Datatype::AnyUri, &["http://example.org/", "http://example.org/a", "urn:a"]),
    (Datatype::QName, &["b", "p:a", "p:b"]),
];

#[test]
fn total_cmp_sorts_all_values_in_one_order() {
    let atomic = SORTED
        .iter()
        .flat_map(|(datatype, literals)| literals.iter().map(|literal| read(*datatype, literal)));
    // A list of texts comes behind its first item, and the empty list before everything.
    let empty = Value::from(List::from_iter([]));
    let mut sorted = [empty].into_iter().chain(atomic).collect::<Vec<_>>();
    let place = sorted.iter().position(|value| value.identical(&read(Datatype::Token, "a"))).unwrap();
    sorted.insert(place + 1, read(Datatype::NmTokens, "a B"));
    for (index, one) in sorted.iter().enumerate() {
        for (other_index, other) in sorted.iter().enumerate() {
            assert_eq!(one.total_cmp(other), index.cmp(&other_index), "{one} and {other}");
        }
    }
    // The types have the order of their values.
    let mut dates = ["2000-01-01Z", "2000-01-01-11:00", "2000-01-01"].map(|literal| xsd_rs::parse::<Date>(literal).unwrap());
    dates.sort_by(Date::total_cmp);
    assert_eq!(dates.map(|date| date.to_string()), ["2000-01-01", "2000-01-01Z", "2000-01-01-11:00"]);
    let nan = [f64::NAN, -f64::NAN].map(Double::new);
    assert_eq!(nan[0].total_cmp(&nan[1]), Ordering::Equal);
}
