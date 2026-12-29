//! From a value of any datatype to a typed one and back.

use crate::value::read;
use std::fmt::Debug;
use xsd_rs::{
    Datatype,
    Error,
    List,
    TypedValue,
    Value,
    XsdType,
    error::ErrorKind,
    name::{Entities, Entity, Id, IdRefs, Name, NcName, NmToken, NmTokens},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// The ways to a value of `T`, which have to agree. The kind and the datatype stand for a refusal.
fn converted<T: XsdType>(value: &Value) -> Result<T, (ErrorKind, Datatype)> {
    let refusal = |error: Error| (error.kind(), error.simple_type().nearest_built_in());
    let result = T::try_from(value.clone()).map_err(refusal);
    assert_eq!(T::try_from(value).map_err(refusal), result, "{value}");
    if let [atomic] = value.items() {
        let list = Value::from(List::from(vec![atomic.clone()]));
        assert_eq!(T::try_from(&list).map_err(refusal), result, "{value}");
        assert_eq!(T::try_from(list).map_err(refusal), result, "{value}");
    }
    result
}

/// Asserts that `T` takes a value which its own lexical mapping gives, and gives it back unchanged.
fn assert_taken<T: XsdType>(literal: &str) {
    let typed = xsd_rs::parse::<T>(literal).unwrap();
    let value: Value = typed.clone().into();
    assert!(value.identical(&read(T::DATATYPE, literal)));
    assert_eq!(converted::<T>(&value), Ok(typed), "{literal:?}");
}

/// Asserts that a value is outside the value space of `T`.
fn assert_refused<T: XsdType>(value: &Value, refuses: Datatype) {
    assert_eq!(converted::<T>(value), Err((ErrorKind::ValueSpace, refuses)), "{value} as {}", T::DATATYPE);
}

#[test]
fn val_14_a_value_converts_where_the_type_has_it() {
    assert_taken::<XmlString>(" a\t");
    assert_taken::<bool>("1");
    assert_taken::<Decimal>("-1.50");
    assert_taken::<Float>("1.5");
    assert_taken::<Double>("-0");
    assert_taken::<AnyUri>("a b");
    assert_taken::<NormalizedString>(" a");
    assert_taken::<Token>("a b");
    assert_taken::<Language>("en");
    assert_taken::<NmToken>("-a");
    assert_taken::<Name>("a:b");
    assert_taken::<NcName>("a");
    assert_taken::<Id>("a");
    assert_taken::<NmTokens>("a -b");
    assert_taken::<IdRefs>("a b");
    assert_taken::<Integer>("340282366920938463463374607431768211456");
    assert_taken::<NonPositiveInteger>("0");
    assert_taken::<NegativeInteger>("-1");
    assert_taken::<NonNegativeInteger>("0");
    assert_taken::<PositiveInteger>("1");
    assert_taken::<i64>("-9223372036854775808");
    assert_taken::<u8>("255");
}

#[test]
fn val_14_a_value_outside_the_type_is_refused() {
    let number = |literal| read(Datatype::Decimal, literal);
    assert_eq!(converted::<u8>(&number("7.0")), Ok(7));
    assert_refused::<u8>(&number("256"), Datatype::UnsignedByte);
    assert_refused::<u8>(&number("-1"), Datatype::UnsignedByte);
    assert_refused::<i32>(&number("0.5"), Datatype::Int);
    assert_refused::<Integer>(&number("0.5"), Datatype::Integer);
    assert_refused::<Integer>(&number("0.0000000000000000000000000000000000000001"), Datatype::Integer);
    assert_refused::<NonPositiveInteger>(&number("1"), Datatype::NonPositiveInteger);
    assert_refused::<NegativeInteger>(&number("0"), Datatype::NegativeInteger);
    assert_refused::<NonNegativeInteger>(&number("-340282366920938463463374607431768211456"), Datatype::NonNegativeInteger);
    assert_refused::<PositiveInteger>(&number("0"), Datatype::PositiveInteger);
    assert_refused::<Double>(&number("1"), Datatype::Double);
    assert_refused::<Float>(&read(Datatype::Double, "1"), Datatype::Float);
    let text = |text| read(Datatype::String, text);
    assert_refused::<Token>(&text("a  b"), Datatype::Token);
    assert_refused::<NcName>(&text("a:b"), Datatype::NcName);
    assert_refused::<AnyUri>(&text("a"), Datatype::AnyUri);
    assert_refused::<bool>(&text("true"), Datatype::Boolean);
}

#[test]
fn val_14_a_number_that_is_not_the_type_of_a_datatype_is_a_double_a_float_or_an_integer() {
    let numbers = [
        (Value::from(0.1), TypedValue::from(0.1), Datatype::Double, "0.1"),
        (Value::from(-0.0_f64), TypedValue::from(-0.0_f64), Datatype::Double, "-0"),
        (Value::from(0.1_f32), TypedValue::from(0.1_f32), Datatype::Float, "0.1"),
        (
            Value::from(i128::MIN),
            TypedValue::from(i128::MIN),
            Datatype::Integer,
            "-170141183460469231731687303715884105728",
        ),
        (
            Value::from(u128::MAX),
            TypedValue::from(u128::MAX),
            Datatype::Integer,
            "340282366920938463463374607431768211455",
        ),
        (Value::from(-7_isize), TypedValue::from(-7_isize), Datatype::Integer, "-7"),
        (Value::from(7_usize), TypedValue::from(7_usize), Datatype::Integer, "7"),
    ];
    for (value, typed, datatype, literal) in numbers {
        assert!(value.identical(&read(datatype, literal)), "{literal}");
        assert_eq!((typed.nearest_built_in(), typed.value().identical(&value)), (datatype, true), "{literal}");
    }
}

/// The two ways to a number of Rust, which have to agree.
fn number<T>(datatype: Datatype, literal: &str) -> Result<T, (ErrorKind, Datatype)>
where
    T: TryFrom<Value, Error = Error> + for<'a> TryFrom<&'a Value, Error = Error> + Debug + PartialEq,
{
    let refusal = |error: Error| (error.kind(), error.simple_type().nearest_built_in());
    let value = read(datatype, literal);
    let result = T::try_from(&value).map_err(refusal);
    let list = Value::from(List::from(vec![value.clone()]));
    assert_eq!(T::try_from(value).map_err(refusal), result, "{literal}");
    assert_eq!(T::try_from(list).map_err(refusal), result, "{literal}");
    result
}

#[test]
fn val_14_a_number_comes_back_from_a_value_of_its_datatype_alone() {
    let (value_space, no_counterpart) = (ErrorKind::ValueSpace, ErrorKind::NoCounterpart);
    assert_eq!(number(Datatype::Double, "0.1"), Ok(0.1));
    assert_eq!(number(Datatype::Float, "0.1"), Ok(0.1_f32));
    assert_eq!(number::<f64>(Datatype::Float, "0.5"), Err((value_space, Datatype::Double)));
    assert_eq!(number::<f64>(Datatype::Integer, "1"), Err((value_space, Datatype::Double)));
    assert_eq!(number::<f32>(Datatype::Double, "0.5"), Err((value_space, Datatype::Float)));
    assert_eq!(number(Datatype::Decimal, "-7.0"), Ok(-7_i128));
    assert_eq!(number(Datatype::Byte, "7"), Ok(7_usize));
    assert_eq!(number::<isize>(Datatype::Decimal, "0.5"), Err((value_space, Datatype::Integer)));
    assert_eq!(number::<i128>(Datatype::Double, "1"), Err((value_space, Datatype::Integer)));
    assert_eq!(number::<u128>(Datatype::Integer, "-1"), Err((no_counterpart, Datatype::Integer)));
    assert_eq!(
        number::<i128>(Datatype::Integer, "170141183460469231731687303715884105728"),
        Err((no_counterpart, Datatype::Integer))
    );
    assert_eq!(f64::try_from(read(Datatype::NmTokens, "a b")).unwrap_err().kind(), value_space);
}

#[test]
fn val_24_a_number_of_any_datatype_gives_the_nearest_f64_and_a_string_its_characters() {
    for (datatype, literal, number) in [
        (Datatype::Decimal, "9007199254740993", Some(9_007_199_254_740_992.0)),
        (Datatype::Byte, "-7", Some(-7.0)),
        (Datatype::Float, "0.5", Some(0.5)),
        (Datatype::Double, "-INF", Some(f64::NEG_INFINITY)),
        (Datatype::Boolean, "1", None),
        (Datatype::String, "1", None),
        (Datatype::Duration, "PT1S", None),
    ] {
        assert_eq!(read(datatype, literal).to_f64_nearest(), number, "{literal} as {datatype}");
    }
    for (datatype, literal, text) in [
        (Datatype::String, " a\t", Some(" a\t")),
        (Datatype::NmToken, "a", Some("a")),
        (Datatype::AnyUri, "a", None),
        (Datatype::NmTokens, "a b", None),
        (Datatype::Date, "2002-10-10", None),
    ] {
        assert_eq!(read(datatype, literal).as_str(), text, "{literal:?} as {datatype}");
    }
    let list = Value::from(List::from(vec![Value::from(1)]));
    assert_eq!((list.to_f64_nearest(), list.as_str()), (None, None));
}

#[test]
fn val_14_the_place_in_a_refused_text_is_that_in_the_literal() {
    let error = Token::try_from(read(Datatype::String, "New  York")).unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::ValueSpace, Some(4)));
    let error = NmTokens::try_from(read(Datatype::String, "a,b")).unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::ValueSpace, None));
}

#[test]
fn val_14_an_atomic_value_is_a_list_of_one_item() {
    let names = converted::<NmTokens>(&read(Datatype::Token, "a")).unwrap();
    assert_eq!(names[..], ["a"]);
    assert_refused::<NmTokens>(&read(Datatype::Token, "a b"), Datatype::NmToken);
    assert_refused::<IdRefs>(&read(Datatype::NmTokens, "a -b"), Datatype::IdRef);
    assert_refused::<IdRefs>(&Value::from(List::from(Vec::new())), Datatype::IdRefs);
    assert_refused::<NmToken>(&read(Datatype::NmTokens, "a b"), Datatype::NmToken);
    assert_refused::<NmToken>(&Value::from(List::from(Vec::new())), Datatype::NmToken);
}

#[test]
fn val_14_a_name_is_no_entity_until_a_document_declares_it() {
    let needs = Err((ErrorKind::NeedsContext, Datatype::Entity));
    assert_eq!(converted::<Entity>(&read(Datatype::Token, "a")), needs);
    assert_eq!(converted::<Entities>(&read(Datatype::NmTokens, "a b")).map(|_| ()), needs.map(|_: Entity| ()));
    assert_refused::<Entity>(&read(Datatype::Token, "1"), Datatype::Entity);
    // No declaration makes the second item an entity.
    assert_refused::<Entities>(&read(Datatype::NmTokens, "a -b"), Datatype::Entity);
    assert_refused::<Entities>(&Value::from(List::from(Vec::new())), Datatype::Entities);
    let entities = Entities::try_from(vec![Entity::assume_declared("a".parse().unwrap())]).unwrap();
    assert!(Value::from(entities).identical(&read(Datatype::Token, "a")));
}
