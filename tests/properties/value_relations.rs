//! That the relations of values, their keys and their texts agree with each other.

use crate::generator::Random;
use std::{borrow::Cow, cmp::Ordering};
use xsd_rs::{Context, Datatype, List, TypedValue, Value};

/// Parts of literals. Many of the texts that two or three of them make are literals of several datatypes.
const FRAGMENTS: [&str; 34] = [
    "0", "1", "00", "10", "12", "-", "+", ".", ".5", ".50", "E", "E-1", "INF", "NaN", "2002", "-0001", "-02", "-28", "-29", "--", "T", "12:00:00", "13:00:00",
    "24:00:00", "Z", "+01:00", "-14:00", "P", "PT", "M", "S", "A", "a", " ",
];

/// Values of every datatype that reads literals without a declaration, and of `xs:QName`.
fn values() -> Vec<Value> {
    let context = Context::new().namespace("a", "http://example.org/").default_namespace("http://example.org/b");
    let datatypes = Datatype::all().into_iter().filter(|datatype| !datatype.is_special()).collect::<Vec<_>>();
    let mut random = Random::new(0x9e37_79b9_7f4a_7c15);
    let mut values = Vec::new();
    for _ in 0..60_000 {
        let text = (0..=random.below(5)).map(|_| FRAGMENTS[random.below(FRAGMENTS.len())]).collect::<String>();
        values.extend(datatypes[random.below(datatypes.len())].parse_in(&text, &context));
    }
    // One and the same literal under each datatype that has it, and lists of what is there.
    for literal in ["0", "-0", "1", "2002", "12:00:00Z", "13:00:00+01:00", "PT0S", "P0M", "NaN", "a"] {
        values.extend(datatypes.iter().filter_map(|datatype| datatype.parse_in(literal, &context).ok()));
    }
    let atomics = values.iter().flat_map(|value| value.items().iter().cloned()).collect::<Vec<Value>>();
    values.extend((0..400).map(|_| {
        let items = (0..random.below(4)).map(|_| atomics[random.below(atomics.len())].clone());
        Value::from(items.collect::<List>())
    }));
    values
}

#[test]
fn the_relations_of_two_values_agree_with_their_keys_and_with_each_other() {
    let values = values();
    let keys = values.iter().map(|value| (value.identity_key(), value.equality_key())).collect::<Vec<_>>();
    assert!(values.len() > 2_000, "only {} values", values.len());
    let mut random = Random::new(0x2545_f491_4f6c_dd1d);
    let (mut equal, mut apart) = (0, 0);
    for (index, value) in values.iter().enumerate() {
        let near = (0..60).map(|step| index + step);
        for other_index in near.chain((0..200).map(|_| random.below(values.len()))) {
            let Some(other) = values.get(other_index) else { continue };
            let ((identity, equality), (other_identity, other_equality)) = (&keys[index], &keys[other_index]);
            let (is_identical, is_equal, order) = (value.identical(other), value == other, value.partial_cmp(other));
            assert_eq!(identity == other_identity, is_identical, "{value} and {other}");
            assert_eq!(equality.is_some() && equality == other_equality, is_equal, "{value} and {other}");
            assert_eq!(order == Some(Ordering::Equal), is_equal, "{value} and {other}");
            assert_eq!(other.partial_cmp(value).map(Ordering::reverse), order, "{value} and {other}");
            // Only a value that holds NaN differs from an identical one, and it has no key.
            assert!(!is_identical || is_equal != equality.is_none(), "{value} and {other}");
            equal += usize::from(is_equal && index != other_index);
            apart += usize::from(!is_equal);
        }
    }
    assert!(equal > 1_000 && apart > 10_000, "{equal} pairs are equal and {apart} are not");
}

#[test]
fn a_datatype_has_the_values_of_its_literals_and_writes_them_as_it_reads_them() {
    let datatypes = Datatype::all().into_iter().filter(|datatype| !datatype.is_special());
    let mut random = Random::new(0x2545_f491_4f6c_dd1d);
    let texts = (0..20_000).map(|_| (0..=random.below(5)).map(|_| FRAGMENTS[random.below(FRAGMENTS.len())]).collect::<String>());
    let texts = texts.collect::<Vec<_>>();
    for datatype in datatypes {
        for literal in &texts {
            let Ok(typed) = datatype.parse_typed(literal) else { continue };
            assert_eq!(datatype.contains(typed.value()), Ok(true), "{literal:?} as {datatype}");
            let canonical = datatype.canonicalize(literal).unwrap();
            assert_eq!(typed.to_string(), canonical, "{literal:?} as {datatype}");
            assert_eq!(datatype.canonical_text(typed.value()).as_deref(), Ok(&*canonical), "{literal:?} as {datatype}");
            assert_eq!(
                TypedValue::new(datatype, typed.value().clone()).unwrap().to_string(),
                canonical,
                "{literal:?} as {datatype}"
            );
            assert_eq!(datatype.canonicalize(&canonical).as_deref(), Ok(&*canonical), "{literal:?} as {datatype}");
            assert!(datatype.parse(&canonical).unwrap().identical(typed.value()), "{literal:?} as {datatype}");
        }
    }
}

#[test]
fn a_floating_point_literal_of_any_digits_is_written_as_its_value() {
    let mut random = Random::new(0x9e37_79b9_7f4a_7c15);
    let mut canonical = 0;
    for turn in 0..200_000 {
        let datatype = [Datatype::Float, Datatype::Double][turn % 2];
        // About as many digits as a value has, and powers up to both ends of the range.
        let mut digits = |most: usize| (0..random.below(most)).map(|_| char::from(b"0123456789"[random.below(10)])).collect::<String>();
        let (fraction, power) = (digits(18), digits(4));
        let sign = ["", "", "-", "+"][random.below(4)];
        let power_sign = ["", "-", "-", "+"][random.below(4)];
        let literal = format!("{sign}{}.{fraction}{}{power_sign}{power}", random.below(11), ["E", "E", "e"][random.below(3)]);
        let Ok(value) = datatype.parse(&literal) else { continue };
        let written = datatype.canonicalize(&literal).unwrap();
        assert_eq!(value.to_string(), written, "{literal:?} as {datatype}");
        assert_eq!(matches!(written, Cow::Borrowed(_)), written == literal, "{literal:?} as {datatype}");
        canonical += usize::from(written == literal);
    }
    assert!(canonical > 5_000, "only {canonical} literals are canonical");
}
