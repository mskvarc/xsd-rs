//! Identity, equality and order.

use crate::value::{context, read};
use std::{cmp::Ordering, collections::BTreeSet};
use xsd_rs::{
    Datatype,
    List,
    Primitive,
    Value,
    binary::{Base64Binary, HexBinary},
    facet::Ordered,
    name::{Notation, QName},
};

/// One value of each primitive datatype that has a literal, written alike where the datatypes allow it.
const ONE_OF_EACH: [(Datatype, &str); 9] = [
    (Datatype::String, "1"),
    (Datatype::Boolean, "1"),
    (Datatype::Decimal, "1"),
    (Datatype::Float, "1"),
    (Datatype::Double, "1"),
    (Datatype::HexBinary, "0101"),
    (Datatype::Base64Binary, "AQE="),
    (Datatype::AnyUri, "1"),
    (Datatype::QName, "p:a"),
];

/// Whether the two values are identical and equal, and how they compare.
fn relations(one: &Value, other: &Value) -> (bool, bool, Option<Ordering>) {
    let found = (one.identical(other), one == other, one.partial_cmp(other));
    let turned = (other.identical(one), other == one, other.partial_cmp(one).map(Ordering::reverse));
    assert_eq!(found, turned, "{one} and {other}");
    found
}

/// The relations of two literals of one datatype.
fn of_literals(datatype: Datatype, one: &str, other: &str) -> (bool, bool, Option<Ordering>) {
    relations(&read(datatype, one), &read(datatype, other))
}

/// The list of the values of these literals.
fn list(datatype: Datatype, literals: &[&str]) -> Value {
    let items = literals.iter().flat_map(|literal| read(datatype, literal).items().to_vec());
    Value::from(items.collect::<List>())
}

#[test]
fn val_1_a_value_does_not_know_its_datatype() {
    let two = [(Datatype::Byte, "2"), (Datatype::Integer, "+2"), (Datatype::Decimal, "2.0")].map(|(datatype, literal)| read(datatype, literal));
    for one in &two {
        for other in &two {
            assert_eq!(relations(one, other), (true, true, Some(Ordering::Equal)));
        }
    }
}

#[test]
fn ds_10_a_value_keeps_its_identity_in_a_derived_datatype() {
    let texts = Datatype::all().into_iter().filter(|datatype| datatype.is_derived_from(Datatype::String));
    for datatype in texts {
        assert!(relations(&read(datatype, "a"), &read(Datatype::String, "a")).0, "{datatype}");
    }
    let numbers = Datatype::all().into_iter().filter(|datatype| datatype.is_derived_from(Datatype::Decimal));
    for datatype in numbers {
        let literal = if datatype.validate("-7").is_ok() { "-7" } else { "+7" };
        assert!(relations(&read(datatype, literal), &read(Datatype::Decimal, literal)).0, "{datatype}");
    }
}

#[test]
fn val_2_values_of_two_primitive_datatypes_are_not_equal() {
    for (index, (datatype, literal)) in ONE_OF_EACH.into_iter().enumerate() {
        for (other_index, (other_datatype, other_literal)) in ONE_OF_EACH.into_iter().enumerate() {
            let is_same = index == other_index;
            let expected = (is_same, is_same, is_same.then_some(Ordering::Equal));
            assert_eq!(
                relations(&read(datatype, literal), &read(other_datatype, other_literal)),
                expected,
                "{datatype} and {other_datatype}"
            );
        }
    }
}

#[test]
fn flt_22_the_two_floating_point_datatypes_share_no_value() {
    for literal in ["1", "0", "-0", "0.5", "INF"] {
        let (float, double) = (read(Datatype::Float, literal), read(Datatype::Double, literal));
        assert_eq!(relations(&float, &double), (false, false, None), "{literal}");
    }
    for literal in ["1", "0", "0.5"] {
        for datatype in [Datatype::Float, Datatype::Double] {
            let number = read(Datatype::Decimal, literal);
            assert_eq!(relations(&number, &read(datatype, literal)), (false, false, None), "{literal} as {datatype}");
        }
    }
}

#[test]
fn bin_1_octets_in_two_notations_are_two_values() {
    let (hexadecimal, base64) = (read(Datatype::HexBinary, "0FB7"), read(Datatype::Base64Binary, "D7c="));
    let octets = [0x0F, 0xB7];
    assert_eq!(HexBinary::try_from(&hexadecimal).as_deref(), Ok(&octets[..]));
    assert_eq!(Base64Binary::try_from(&base64).as_deref(), Ok(&octets[..]));
    assert_eq!(relations(&hexadecimal, &base64), (false, false, None));
}

#[test]
fn uri_10_a_reference_is_no_string() {
    for text in ["", "a", "http://example.org/"] {
        assert_eq!(
            relations(&read(Datatype::AnyUri, text), &read(Datatype::String, text)),
            (false, false, None),
            "{text:?}"
        );
    }
}

#[test]
fn val_3_two_values_that_are_equal_need_not_be_identical() {
    for datatype in [Datatype::Float, Datatype::Double] {
        assert_eq!(of_literals(datatype, "0", "-0"), (false, true, Some(Ordering::Equal)));
        assert_eq!(of_literals(datatype, "NaN", "NaN"), (true, false, None));
        assert_eq!(of_literals(datatype, "1", "1.0E0"), (true, true, Some(Ordering::Equal)));
    }
    for (datatype, literal, other) in [
        (Datatype::Boolean, "1", "true"),
        (Datatype::HexBinary, "0fb7", "0FB7"),
        (Datatype::Base64Binary, "A Q I D", "AQID"),
        (Datatype::QName, "p:a", "p:a"),
    ] {
        assert_eq!(
            of_literals(datatype, literal, other),
            (true, true, Some(Ordering::Equal)),
            "{literal} and {other}"
        );
    }
}

#[test]
fn bool_6_no_truth_comes_before_the_other() {
    assert_eq!(of_literals(Datatype::Boolean, "false", "true"), (false, false, None));
    let (no, yes) = (read(Datatype::Boolean, "0"), read(Datatype::Boolean, "1"));
    assert_eq!([no < yes, no > yes, no <= yes, no >= yes], [false; 4]);
}

#[test]
fn val_5_two_values_without_an_order_are_equal_or_incomparable() {
    for (datatype, one, other) in [
        (Datatype::String, "a", "b"),
        (Datatype::Boolean, "0", "1"),
        (Datatype::HexBinary, "00", "01"),
        (Datatype::Base64Binary, "AAAA", "AQID"),
        (Datatype::AnyUri, "a", "b"),
        (Datatype::QName, "p:a", "p:b"),
    ] {
        assert_eq!(of_literals(datatype, one, other), (false, false, None), "{datatype}");
        assert_eq!(of_literals(datatype, one, one), (true, true, Some(Ordering::Equal)), "{datatype}");
    }
}

#[test]
fn list_9_a_list_of_one_item_is_that_item() {
    for (datatype, literal) in ONE_OF_EACH {
        let item = read(datatype, literal);
        assert_eq!(relations(&list(datatype, &[literal]), &item), (true, true, Some(Ordering::Equal)), "{datatype}");
    }
    let (nan, nans) = (read(Datatype::Double, "NaN"), list(Datatype::Double, &["NaN"]));
    assert_eq!(relations(&nan, &nans), (true, false, None));
    let (zero, zeros) = (read(Datatype::Double, "0"), list(Datatype::Double, &["-0"]));
    assert_eq!(relations(&zero, &zeros), (false, true, Some(Ordering::Equal)));
    assert!(relations(&read(Datatype::NmTokens, "a"), &read(Datatype::NmToken, "a")).0);
}

#[test]
fn val_7_lists_are_compared_item_by_item_and_only_one_item_has_an_order() {
    let numbers = |literals: &[&str]| list(Datatype::Double, literals);
    for (one, other, expected) in [
        (&["1", "2"][..], &["1.0", "2.0"][..], (true, true)),
        (&["1", "2"], &["2", "1"], (false, false)),
        (&["1", "2"], &["1"], (false, false)),
        (&["1", "0"], &["1", "-0"], (false, true)),
        (&["1", "NaN"], &["1", "NaN"], (true, false)),
        (&[], &[], (true, true)),
        (&[], &["1"], (false, false)),
        (&["1", "2"], &["1", "3"], (false, false)),
        (&["1"], &["2", "3"], (false, false)),
    ] {
        let (identical, equal) = expected;
        let order = equal.then_some(Ordering::Equal);
        assert_eq!(relations(&numbers(one), &numbers(other)), (identical, equal, order), "{one:?} and {other:?}");
    }
    // A list of one item is that item, so nothing tells the two apart, and `<` neither.
    let (one, two) = (["1"], ["2"]);
    let smaller = (false, false, Some(Ordering::Less));
    assert_eq!(relations(&numbers(&one), &numbers(&two)), smaller);
    assert_eq!(relations(&numbers(&one), &read(Datatype::Double, "2")), smaller);
    assert_eq!(relations(&read(Datatype::Double, "1"), &numbers(&two)), smaller);
    let (five, also_five, six) = (list(Datatype::Decimal, &["5"]), read(Datatype::Decimal, "5"), read(Datatype::Decimal, "6"));
    assert!(five <= also_five && also_five <= six && five <= six && five < six);
    assert_eq!(relations(&numbers(&one), &list(Datatype::Decimal, &two)), (false, false, None));
    let months = |literal| list(Datatype::Duration, &[literal]);
    assert_eq!(relations(&months("P1M"), &months("P30D")), (false, false, None));
}

/// One literal of each primitive datatype but `xs:NOTATION`, which has none.
const PRIMITIVES: [(Datatype, &str); 18] = [
    (Datatype::String, "2002"),
    (Datatype::Boolean, "1"),
    (Datatype::Decimal, "2002"),
    (Datatype::Float, "2002"),
    (Datatype::Double, "2002"),
    (Datatype::Duration, "PT2002S"),
    (Datatype::DateTime, "2002-01-01T00:00:00Z"),
    (Datatype::Time, "00:00:00Z"),
    (Datatype::Date, "2002-01-01Z"),
    (Datatype::GYearMonth, "2002-01Z"),
    (Datatype::GYear, "2002Z"),
    (Datatype::GMonthDay, "--12-31Z"),
    (Datatype::GDay, "---31Z"),
    (Datatype::GMonth, "--12Z"),
    (Datatype::HexBinary, "2002"),
    (Datatype::Base64Binary, "2002"),
    (Datatype::AnyUri, "2002"),
    (Datatype::QName, "p:a"),
];

#[test]
fn ds_11_two_primitive_datatypes_share_no_value() {
    let notation = Value::from(Notation::assume_declared(QName::new("http://example.org/", "a").unwrap()));
    let mut values = PRIMITIVES.map(|(datatype, literal)| read(datatype, literal)).to_vec();
    values.push(notation);
    for (index, one) in values.iter().enumerate() {
        for (other_index, other) in values.iter().enumerate() {
            let is_same = index == other_index;
            assert_eq!(relations(one, other), (is_same, is_same, is_same.then_some(Ordering::Equal)));
        }
    }
}

#[test]
fn val_4_values_with_an_order_have_that_of_their_datatype() {
    for (datatype, smaller, larger) in [
        (Datatype::Decimal, "-1.5", "1"),
        (Datatype::Float, "-INF", "0"),
        (Datatype::Double, "1", "INF"),
        (Datatype::Duration, "P30D", "P2M"),
        (Datatype::DateTime, "2002-10-10T13:00:00+02:00", "2002-10-10T12:00:00Z"),
        (Datatype::Time, "12:00:00", "12:00:01"),
        (Datatype::Date, "2002-10-10+01:00", "2002-10-10Z"),
        (Datatype::GYearMonth, "2002-09", "2002-10"),
        (Datatype::GYear, "-0001", "0001"),
        (Datatype::GMonthDay, "--02-28", "--02-29"),
        (Datatype::GDay, "---01", "---02"),
        (Datatype::GMonth, "--01", "--12"),
    ] {
        assert_eq!(of_literals(datatype, smaller, larger), (false, false, Some(Ordering::Less)), "{datatype}");
    }
    let (byte, integer) = (read(Datatype::Byte, "1"), read(Datatype::Integer, "2"));
    assert_eq!(relations(&byte, &integer), (false, false, Some(Ordering::Less)));
}

#[test]
fn val_6_values_of_two_primitive_datatypes_are_incomparable() {
    for (one, other) in [
        (read(Datatype::Decimal, "1"), read(Datatype::Double, "2")),
        (read(Datatype::Date, "2002-10-10"), read(Datatype::DateTime, "2003-10-10T00:00:00")),
        (read(Datatype::GYear, "2002"), read(Datatype::GYearMonth, "2003-01")),
        (read(Datatype::String, "a"), read(Datatype::AnyUri, "b")),
    ] {
        assert_eq!(relations(&one, &other), (false, false, None));
        assert_eq!([one < other, one > other, one <= other, one >= other], [false; 4]);
    }
}

#[test]
fn rel_4_two_values_can_be_neither_equal_nor_ordered() {
    for (datatype, one, other) in [
        (Datatype::Duration, "P1M", "P30D"),
        (Datatype::DateTime, "2002-10-10T12:00:00", "2002-10-10T12:00:00Z"),
        (Datatype::Date, "2002-10-10", "2002-10-10Z"),
        (Datatype::Time, "12:00:00", "12:00:00Z"),
        (Datatype::GYear, "2002", "2002Z"),
        (Datatype::Double, "NaN", "1"),
        (Datatype::Float, "NaN", "NaN"),
        (Datatype::Token, "a", "b"),
    ] {
        let (_, is_equal, order) = of_literals(datatype, one, other);
        assert_eq!((is_equal, order), (false, None), "{one} and {other}");
    }
}

#[test]
fn rel_5_of_two_incomparable_values_neither_is_at_most_the_other() {
    let at_most = |datatype, one, other| {
        let (one, other) = (read(datatype, one), read(datatype, other));
        (one <= other, one >= other)
    };
    assert_eq!(at_most(Datatype::Duration, "P1M", "P30D"), (false, false));
    assert_eq!(at_most(Datatype::Double, "NaN", "NaN"), (false, false));
    assert_eq!(at_most(Datatype::Date, "2002-10-10", "2002-10-10Z"), (false, false));
    assert_eq!(at_most(Datatype::Token, "a", "b"), (false, false));
    // Equality is enough, also where it is not identity.
    assert_eq!(at_most(Datatype::Token, "a", "a"), (true, true));
    assert_eq!(at_most(Datatype::Double, "0", "-0"), (true, true));
    assert_eq!(at_most(Datatype::Duration, "P29D", "P2M"), (true, false));
}

/// Several literals for each datatype, of which every pair is compared.
const LITERALS: [&str; 24] = [
    "",
    " ",
    "a",
    "a b",
    "true",
    "0",
    "-0",
    "1",
    "1.0",
    "-1",
    "NaN",
    "INF",
    "0F",
    "0f",
    "AQID",
    "P1M",
    "P30D",
    "PT0S",
    "2002",
    "2002Z",
    "12:00:00Z",
    "13:00:00+01:00",
    "2002-10-10",
    "p:a",
];

/// The datatypes and those of their values that the literals above give.
fn samples() -> Vec<(Datatype, Vec<Value>)> {
    let datatypes = Datatype::all()
        .into_iter()
        .filter(|datatype| !datatype.is_special() && *datatype != Datatype::Notation);
    let values = |datatype: Datatype| {
        let values = LITERALS.iter().filter_map(|literal| datatype.parse_in(literal, &context()).ok());
        values.collect::<Vec<_>>()
    };
    datatypes
        .map(|datatype| (datatype, values(datatype)))
        .filter(|(_, values)| !values.is_empty())
        .collect()
}

#[test]
fn ff_3_without_an_order_two_values_are_equal_or_incomparable() {
    let mut pairs = 0;
    for (datatype, values) in samples().into_iter().filter(|(datatype, _)| datatype.ordered() == Some(Ordered::False)) {
        for (one, other) in values.iter().flat_map(|one| values.iter().map(move |other| (one, other))) {
            let (_, is_equal, order) = relations(one, other);
            assert_eq!(order, is_equal.then_some(Ordering::Equal), "{one} and {other} as {datatype}");
            pairs += 1;
        }
    }
    assert!(pairs > 500, "only {pairs} pairs");
}

#[test]
fn rel_1_a_value_is_identical_to_itself_alone() {
    for (datatype, values) in samples() {
        for (index, one) in values.iter().enumerate() {
            assert!(one.identical(one) && one.identical(&one.clone()), "{one} as {datatype}");
            for other in &values[index + 1..] {
                // The canonical representation of a value is that of no other one (XSD 1.1 Part 2 section 2.3.1).
                assert_eq!(one.identical(other), one.to_string() == other.to_string(), "{one} and {other} as {datatype}");
            }
        }
    }
}

#[test]
fn rel_2_equality_is_identity_but_for_floating_point_numbers_dates_and_times() {
    let mut differences = BTreeSet::new();
    for (datatype, values) in samples() {
        for (one, other) in values.iter().flat_map(|one| values.iter().map(move |other| (one, other))) {
            let (is_identical, is_equal, _) = relations(one, other);
            if is_identical != is_equal {
                differences.insert(datatype.name());
            }
        }
    }
    assert_eq!(differences.into_iter().collect::<Vec<_>>(), ["double", "float", "time"]);
    // The other datatypes of dates and times have it with two offsets too.
    for (datatype, one, other) in [
        (Datatype::Date, "2002-10-10+12:00", "2002-10-09-12:00"),
        (Datatype::GDay, "---10+12:00", "---09-12:00"),
    ] {
        assert_eq!(of_literals(datatype, one, other), (false, true, Some(Ordering::Equal)), "{one} and {other}");
    }
}

#[test]
fn val_19_an_atomic_value_is_of_one_of_the_19_primitive_datatypes_and_a_list_of_none() {
    /// The primitive datatype, without an arm for any other variant.
    fn primitive(value: &Value) -> Option<Primitive> {
        match value {
            Value::String(_) => Some(Primitive::String),
            Value::Boolean(_) => Some(Primitive::Boolean),
            Value::Decimal(_) => Some(Primitive::Decimal),
            Value::Float(_) => Some(Primitive::Float),
            Value::Double(_) => Some(Primitive::Double),
            Value::Duration(_) => Some(Primitive::Duration),
            Value::DateTime(_) => Some(Primitive::DateTime),
            Value::Time(_) => Some(Primitive::Time),
            Value::Date(_) => Some(Primitive::Date),
            Value::GYearMonth(_) => Some(Primitive::GYearMonth),
            Value::GYear(_) => Some(Primitive::GYear),
            Value::GMonthDay(_) => Some(Primitive::GMonthDay),
            Value::GDay(_) => Some(Primitive::GDay),
            Value::GMonth(_) => Some(Primitive::GMonth),
            Value::HexBinary(_) => Some(Primitive::HexBinary),
            Value::Base64Binary(_) => Some(Primitive::Base64Binary),
            Value::AnyUri(_) => Some(Primitive::AnyUri),
            Value::QName(_) => Some(Primitive::QName),
            Value::Notation(_) => Some(Primitive::Notation),
            Value::List(_) => None,
        }
    }

    let mut atomics = PRIMITIVES.map(|(datatype, literal)| read(datatype, literal)).to_vec();
    atomics.push(Value::from(Notation::assume_declared(QName::without_namespace("a".parse().unwrap()))));
    assert!(atomics.iter().filter_map(Value::primitive).eq(Primitive::all()));
    assert!(atomics.iter().all(|atomic| atomic.primitive() == primitive(atomic)));
    let one = Value::from(List::from(vec![Value::from(1)]));
    assert_eq!((one.primitive(), primitive(&one)), (None, None));
}
