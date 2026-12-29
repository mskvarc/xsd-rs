//! The text of a value.

use crate::value::read;
use xsd_rs::{Datatype, List, TypedValue, Value, error::ErrorKind, name::QName, temporal::YearMonthDuration};

/// The list of the values of these literals.
fn list(datatype: Datatype, literals: &[&str]) -> Value {
    let items = literals.iter().flat_map(|literal| read(datatype, literal).items().to_vec());
    Value::from(items.collect::<List>())
}

#[test]
fn val_17_a_value_is_written_as_its_primitive_datatype_does() {
    for (datatype, literal, text) in [
        (Datatype::Byte, "+7", "7"),
        (Datatype::YearMonthDuration, "P0M", "PT0S"),
        (Datatype::Boolean, "0", "false"),
        (Datatype::QName, "p:a", "{http://example.org/}a"),
        (Datatype::NmTokens, "a b", "a b"),
    ] {
        assert_eq!(read(datatype, literal).to_string(), text);
    }
    assert_eq!(list(Datatype::Decimal, &["1.0", "2.50"]).to_string(), "1 2.5");
    assert_eq!(
        list(Datatype::QName, &["p:a", "p:b"]).to_string(),
        "{http://example.org/}a {http://example.org/}b"
    );
    assert_eq!(list(Datatype::Decimal, &[]).to_string(), "");
    let atomic = Value::from(QName::without_namespace("a".parse().unwrap()));
    assert_eq!(
        (atomic.to_string(), List::from(vec![atomic]).to_string()),
        (String::from("a"), String::from("a"))
    );
}

/// Without a part of its text a value is another one, and a text alone is cut as a `str` is.
#[test]
fn a_width_applies_to_the_whole_text_and_a_precision_only_to_a_text() {
    let numbers = list(Datatype::Decimal, &["1.5", "2.5"]);
    assert_eq!(
        format!("[{numbers:>9}] [{numbers:*<9}] [{numbers:.2}] [{numbers:8.1}]"),
        "[  1.5 2.5] [1.5 2.5**] [1.5 2.5] [1.5 2.5 ]"
    );
    let typed = TypedValue::new(Datatype::NmTokens, read(Datatype::NmTokens, "\u{e9} b")).unwrap();
    assert_eq!(format!("[{typed:^5}] [{typed:.1}]"), "[ \u{e9} b ] [\u{e9} b]");
    let truth = read(Datatype::Boolean, "1");
    assert_eq!(format!("[{truth:>6}] [{truth:.1}]"), "[  true] [true]");
    let name = read(Datatype::QName, "p:a");
    assert_eq!(format!("[{name:>24}] [{name:.3}]"), "[  {http://example.org/}a] [{http://example.org/}a]");
    assert_eq!(format!("[{:.2}]", read(Datatype::Date, "2002-10-10")), "[2002-10-10]");
    assert_eq!(format!("[{:4.2}]", read(Datatype::Token, "abc")), "[ab  ]");
}

#[test]
fn val_20_a_typed_value_holds_a_value_of_its_datatype() {
    let from_literal = Datatype::UnsignedByte.parse_typed("+7").unwrap();
    let from_value = TypedValue::new(Datatype::UnsignedByte, read(Datatype::Decimal, "7.0")).unwrap();
    let from_type = TypedValue::from(7_u8);
    for typed in [&from_literal, &from_value, &from_type] {
        assert_eq!(
            (typed.nearest_built_in(), typed.simple_type() == &Datatype::UnsignedByte),
            (Datatype::UnsignedByte, true)
        );
        assert!(typed.value().identical(&read(Datatype::Integer, "7")));
        assert_eq!(typed.to_string(), "7");
    }
    let refused = TypedValue::new(Datatype::UnsignedByte, read(Datatype::Decimal, "7.5")).unwrap_err();
    assert_eq!(
        (refused.kind(), refused.simple_type() == &Datatype::UnsignedByte),
        (ErrorKind::ValueSpace, true)
    );
    let undecided = TypedValue::new(Datatype::Entity, read(Datatype::Token, "a")).unwrap_err();
    assert_eq!((undecided.kind(), undecided.is_violation()), (ErrorKind::NeedsContext, false));
}

#[test]
fn val_21_a_typed_value_is_written_as_its_datatype_does() {
    for typed in [
        Datatype::YearMonthDuration.parse_typed("P0Y").unwrap(),
        TypedValue::new(Datatype::YearMonthDuration, read(Datatype::Duration, "PT0S")).unwrap(),
        TypedValue::from(YearMonthDuration::from_months(0).unwrap()),
    ] {
        assert_eq!(typed.to_string(), "P0M");
        assert_eq!(typed.into_value().to_string(), "PT0S");
    }
    assert_eq!(Datatype::Duration.parse_typed("P0M").unwrap().to_string(), "PT0S");
    // The same value in a list of one item.
    let zero = TypedValue::new(Datatype::YearMonthDuration, list(Datatype::Duration, &["PT0S"])).unwrap();
    assert_eq!(
        (zero.to_string(), Datatype::YearMonthDuration.canonical_text(zero.value())),
        (String::from("P0M"), Ok(String::from("P0M")))
    );
}

#[test]
fn val_16_an_assessment_names_the_datatype_of_a_value_and_of_each_item() {
    let names = xsd_rs::SimpleType::from(Datatype::NmTokens);
    for list_type in [names.clone(), names.base_type().unwrap()] {
        let assessment = list_type.assess("a b").unwrap();
        assert_eq!(*assessment.member_type(), list_type);
        assert_eq!(
            [0, 1, 2].map(|index| assessment.item_type(index).cloned()),
            [list_type.item_type(), list_type.item_type(), None]
        );
        assert!(assessment.value().identical(&read(Datatype::NmTokens, "a b")));
    }
    let atomic = xsd_rs::SimpleType::from(Datatype::Byte).assess("7").unwrap();
    assert_eq!((atomic.member_type() == &Datatype::Byte, atomic.item_type(0)), (true, None));
    assert_eq!(names.base_type().unwrap().assess("").unwrap().value().items(), []);
}
