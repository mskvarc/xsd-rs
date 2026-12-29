//! The functions on sequences (XQuery 1.0 and XPath 2.0 Functions and Operators sections 15.1 to 15.3).

use crate::{
    Context,
    Datatype,
    SimpleType,
    Value,
    definition::Limits,
    name::{Notation, QName},
    numeric::Integer,
    temporal::TimezoneOffset,
    value::assessed::{Assessed, Members},
    xpath::{
        item::Item,
        sequence::Sequence,
        tests::{assert_results, result, result_in, result_with, values_of},
    },
};
use std::{format, vec::Vec};

#[test]
fn xp_41_values_are_found_and_counted_once_by_the_operator_eq() {
    assert_results(&[
        ("index-of((10, 20, 30, 40), 35)", "()"),
        ("index-of((10, 20, 30, 30, 20, 10), 20)", "(2, 5)"),
        ("index-of(('a', 'sport', 'and', 'a', 'pastime'), 'a')", "(1, 4)"),
        // Values that cannot be compared count as different, and an untyped value is compared as a string.
        ("index-of((1, 'a', 1.0, true()), 1)", "(1, 3)"),
        ("index-of((xs:untypedAtomic('1'), '1', 1), '1')", "(1, 2)"),
        ("index-of(xs:double('NaN'), xs:double('NaN')), index-of((), 1)", "()"),
        ("index-of(1, ())", "XPTY0004"),
        ("distinct-values((1, 2.0, 3, 2))", "(1, xs:decimal(2), 3)"),
        (
            "distinct-values((xs:untypedAtomic('cherry'), xs:untypedAtomic('bar'), xs:untypedAtomic('bar')))",
            "(xs:untypedAtomic(cherry), xs:untypedAtomic(bar))",
        ),
        ("distinct-values(('a', xs:anyURI('a'), xs:untypedAtomic('a')))", "(\"a\")"),
        ("distinct-values((1, '1', true(), 1, '1', true(), false()))", "(1, \"1\", true, false)"),
        (
            "distinct-values((0e0, -0e0)), distinct-values((xs:float('INF'), xs:float('INF')))",
            "(xs:double(0), xs:float(INF))",
        ),
        ("distinct-values((xs:double('NaN'), 1e0, xs:float('NaN')))", "(xs:double(NaN), xs:double(1))"),
        (
            "distinct-values((xs:hexBinary('AA'), xs:base64Binary('qg=='), xs:hexBinary('aa')))",
            "(xs:hexBinary(AA), xs:base64Binary(qg==))",
        ),
        (
            "distinct-values((QName('u', 'a:n'), QName('u', 'b:n'), QName('v', 'n')))",
            "(xs:QName(a:n), xs:QName(n))",
        ),
        ("distinct-values(())", "()"),
        ("count(distinct-values(1 to 100000000))", "(100000000)"),
    ]);
    // Numbers of different types are promoted, so one number can be equal to two that differ. No two numbers of the result
    // are equal.
    let mixed = "(xs:float('1.0'), 1.0000000000100000000001, xs:double('1.00000000001'))";
    assert_eq!(result(&format!("count(distinct-values({mixed}))")), "(2)");
}

#[test]
fn xp_41_durations_dates_and_names_are_found_once() {
    let timezone = TimezoneOffset::from_minutes(-300).unwrap();
    for (values, expected) in [
        // Values of the two derived types are equal when they have the same months and seconds.
        (
            "xs:duration('P1Y'), xs:yearMonthDuration('P12M'), xs:dayTimeDuration('P365D'), xs:duration('P365D')",
            "(xs:duration(P1Y), xs:dayTimeDuration(P365D))",
        ),
        ("xs:yearMonthDuration('P0M'), xs:dayTimeDuration('PT0S')", "(xs:yearMonthDuration(P0M))"),
        (
            "xs:dayTimeDuration('PT0.1S'), xs:dayTimeDuration('-PT0.1S'), xs:dayTimeDuration('PT0.10S')",
            "(xs:dayTimeDuration(PT0.1S), xs:dayTimeDuration(-PT0.1S))",
        ),
        // The time without an offset is treated as if it had the implicit one, five hours behind UTC.
        (
            "xs:dateTime('2000-01-01T00:00:00'), xs:dateTime('2000-01-01T05:00:00Z'), xs:dateTime('2000-01-01T00:00:00Z')",
            "(xs:dateTime(2000-01-01T00:00:00), xs:dateTime(2000-01-01T00:00:00Z))",
        ),
        (
            "xs:time('12:00:00'), xs:time('12:00:00.000000001'), xs:time('17:00:00Z')",
            "(xs:time(12:00:00), xs:time(12:00:00.000000001))",
        ),
        ("xs:date('2000-01-01'), xs:date('2000-01-01-05:00')", "(xs:date(2000-01-01))"),
        ("xs:gDay('---01'), xs:gDay('---01-05:00'), xs:gDay('---02')", "(xs:gDay(---01), xs:gDay(---02))"),
        ("xs:gMonthDay('--02-29'), xs:gMonthDay('--02-29-05:00')", "(xs:gMonthDay(--02-29))"),
        // These values start at the same instant, but they have different types.
        (
            "xs:gYear('2000'), xs:gYearMonth('2000-12'), xs:date('2000-12-31'), xs:dateTime('2000-12-31T00:00:00')",
            "(xs:gYear(2000), xs:gYearMonth(2000-12), xs:date(2000-12-31), xs:dateTime(2000-12-31T00:00:00))",
        ),
    ] {
        let context = Context::new().implicit_timezone(timezone);
        let found = result_in(&format!("distinct-values(({values}))"), Sequence::EMPTY, &Limits::new(), &context);
        assert_eq!(found, expected, "{values}");
    }
    let names = ["a", "b", "a"].map(|name| Value::from(Notation::assume_declared(QName::new("", name).unwrap())));
    let notation = Datatype::Notation.into();
    let of_names = |expression: &str| result_with(expression, values_of(&names, &notation), &Limits::new());
    assert_eq!(of_names("distinct-values($value)"), "(xs:NOTATION(a), xs:NOTATION(b))");
    // A value of `xs:NOTATION` is never equal to one of `xs:QName`.
    assert_eq!(of_names("count(distinct-values(($value, xs:QName('a'), 'a')))"), "(4)");
}

#[test]
fn xp_41_an_item_is_compared_with_the_items_that_are_kept() {
    // The second number is equal to both others, but they are not equal to each other.
    let numbers = "(0.1, xs:float('0.1'), xs:double(xs:float('0.1')))";
    assert_eq!(
        result(&format!("distinct-values({numbers})")),
        "(xs:decimal(0.1), xs:double(0.10000000149011612))"
    );
}

#[test]
fn xp_41_numbers_of_several_types_are_found_as_by_comparing_each_pair() {
    let numbers = [
        "0",
        "-0e0",
        "xs:float('-0')",
        "16777217",
        "16777217e0",
        "xs:float('16777216')",
        "16777216",
        "0.1",
        "0.1e0",
        "xs:float('0.1')",
        "xs:decimal(0.1e0)",
        "xs:decimal(xs:float('0.1'))",
        "xs:double(xs:float('0.1'))",
        "xs:double('INF')",
        "xs:float('INF')",
        "1e39",
        "xs:decimal(1e39)",
    ];
    let are_equal = numbers.map(|left| numbers.map(|right| result(&format!("{left} eq {right}")) == "(true)"));
    // The first of several equal numbers is kept, so the order matters.
    for (start, step) in [(0, 1), (0, 16), (3, 1), (5, 2), (9, 3), (12, 5), (7, 7), (16, 10)] {
        let order = (0..numbers.len()).map(|index| (start + step * index) % numbers.len()).collect::<Vec<_>>();
        let mut kept = Vec::new();
        for index in &order {
            if !kept.iter().any(|other: &usize| are_equal[*index][*other]) {
                kept.push(*index);
            }
        }
        let listed = |indices: &[usize]| indices.iter().map(|index| numbers[*index]).collect::<Vec<_>>().join(", ");
        let found = result(&format!("distinct-values(({}))", listed(&order)));
        assert_eq!(found, result(&format!("({})", listed(&kept))), "{start} {step}");
    }
}

#[test]
fn a_long_list_is_searched_for_equal_values_within_the_budget() {
    // Comparing every pair would take 800 million comparisons.
    let numbers = (0..40_000_u32).map(|number| Value::from(Integer::from(number % 30_000))).collect::<Vec<_>>();
    let integer = Datatype::Integer.into();
    let value = values_of(&numbers, &integer);
    assert_eq!(result_with("count(distinct-values($value))", value, &Limits::new()), "(30000)");
}

#[test]
fn xp_41_sequences_are_reversed_sliced_and_counted() {
    assert_results(&[
        ("reverse(('a', 'b', 'c')), reverse('hello'), reverse(())", "(\"c\", \"b\", \"a\", \"hello\")"),
        ("reverse(1 to 3)", "(3, 2, 1)"),
        ("subsequence(('a', 'b', 'c', 'd'), 4)", "(\"d\")"),
        ("subsequence(('a', 'b', 'c', 'd'), 3, 2)", "(\"c\", \"d\")"),
        ("subsequence(('a', 'b', 'c'), 0, 2), subsequence(('a', 'b'), 9)", "(\"a\")"),
        ("subsequence(('a', 'b', 'c'), 1.5, 1.4)", "(\"b\")"),
        ("subsequence(1, 1)", "(1)"),
        ("subsequence(1, 2), subsequence((), 1)", "()"),
        ("subsequence((1, 2), 0e0 div 0), subsequence((1, 2), -1 div 0e0, 1 div 0e0)", "()"),
        // A slice of a range is a range as well, however long it is.
        ("subsequence(1 to 3000000000, 2147483648, 2)", "(2147483648, 2147483649)"),
        ("count(subsequence(1 to 3000000000, 2))", "(2999999999)"),
        ("count(unordered((3, 1, 2)))", "(3)"),
        ("zero-or-one(()), zero-or-one(1), one-or-more((1, 2)), exactly-one(3)", "(1, 1, 2, 3)"),
        ("zero-or-one((1, 2))", "FORG0003"),
        ("one-or-more(())", "FORG0004"),
        ("exactly-one(())", "FORG0005"),
        ("exactly-one((1, 2))", "FORG0005"),
    ]);
    // The items of the checked value are sliced in place, and each one keeps its datatype.
    let values = ["1", "2", "3"].map(|literal| Datatype::Byte.parse(literal).unwrap().items()[0].clone());
    let list = SimpleType::from(Datatype::NmTokens);
    let members = Members {
        member_type: list.clone(),
        item_types: [Datatype::Byte, Datatype::Integer, Datatype::Integer].map(SimpleType::from).into(),
    };
    let value = || Sequence::of_value(Assessed::new(&values, &list, Some(&members)));
    let of_values = |expression: &str| result_with(expression, value(), &Limits::new());
    assert_eq!(of_values("subsequence($value, 1, 2)"), "(xs:byte(1), 2)");
    assert_eq!(of_values("subsequence($value, 2)"), "(2, 3)");
    assert_eq!(of_values("subsequence($value, 3, 5)"), "(3)");
    assert_eq!(of_values("subsequence($value, 4)"), "()");
    assert_eq!(of_values("subsequence(subsequence($value, 1, 2), 2, 9)"), "(2)");
}

#[test]
fn xp_41_two_sequences_are_deep_equal_when_their_items_are() {
    assert_results(&[
        (
            "deep-equal((1, 2), (1, 2.0)), deep-equal((1, 2), (2, 1)), deep-equal(1, (1, 1))",
            "(true, false, false)",
        ),
        ("deep-equal((), ()), deep-equal((), 1)", "(true, false)"),
        (
            "deep-equal(xs:double('NaN'), xs:float('NaN')), deep-equal(xs:double('NaN'), 1)",
            "(true, false)",
        ),
        // These two cannot be compared, which is not an error here.
        ("deep-equal(1, 'a'), deep-equal(true(), 1)", "(false, false)"),
        ("deep-equal(1 to 100, 1 to 100)", "(true)"),
    ]);
}

#[test]
fn the_text_of_a_sequence_is_the_text_of_its_first_item() {
    let values = [Value::from(true), Value::from(false)];
    assert_eq!(values_of(&values, &Datatype::Boolean.into()).text(), "");
    assert_eq!(Sequence::EMPTY.text(), "");
    assert_eq!(Sequence::from(Item::text("a".into())).reborrow().text(), "a");
    assert_eq!(Sequence::Owned([Item::text("b".into()), Item::text("c".into())].into()).reborrow().text(), "b");
}
