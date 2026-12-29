//! The member types of a union (XSD 1.1 Part 2 sections 2.4.1.3 and 4.1.4).

use xsd_rs::{Context, Datatype, List, SimpleType, Value, definition::Assertion, error::ErrorKind};

/// The union of these member types.
fn union_of(member_types: &[Datatype]) -> SimpleType {
    SimpleType::union_of(member_types.iter().copied()).unwrap()
}

#[test]
fn the_first_member_type_that_accepts_a_literal_gives_the_value() {
    let number_or_text = union_of(&[Datatype::Integer, Datatype::Decimal, Datatype::String]);
    let text_or_number = union_of(&[Datatype::String, Datatype::Integer]);
    for (union, literal, member_type) in [
        (&number_or_text, "1", Datatype::Integer),
        (&number_or_text, "1.0", Datatype::Decimal),
        (&number_or_text, "1e0", Datatype::String),
        (&text_or_number, "1", Datatype::String),
    ] {
        let assessment = union.assess(literal).unwrap();
        assert_eq!(*assessment.member_type(), member_type, "{literal:?}");
        assert!(assessment.value().identical(&member_type.parse(literal).unwrap()), "{literal:?}");
    }
}

#[test]
fn the_member_type_of_a_union_in_a_union_is_never_a_union() {
    let inner = union_of(&[Datatype::Boolean, Datatype::Integer]);
    let days = SimpleType::list_of(Datatype::Date).unwrap();
    let outer = SimpleType::union_of([&inner, &days]).unwrap();
    assert_eq!(*outer.assess("1").unwrap().member_type(), Datatype::Boolean);
    assert_eq!(*outer.assess("2").unwrap().member_type(), Datatype::Integer);
    assert_eq!(*outer.assess("2002-10-10 2002-10-11").unwrap().member_type(), days);
}

#[test]
fn each_item_of_a_list_has_a_member_type_of_its_own() {
    let list = SimpleType::list_of(union_of(&[Datatype::Integer, Datatype::Token])).unwrap();
    let assessment = list.assess("12 dozen").unwrap();
    let item_types = [0, 1, 2].map(|index| assessment.item_type(index).map(SimpleType::nearest_built_in));
    assert_eq!(item_types, [Some(Datatype::Integer), Some(Datatype::Token), None]);
}

#[test]
fn a_union_that_every_member_type_refuses_is_named_itself_without_a_place() {
    let union = union_of(&[Datatype::Integer, Datatype::Date]);
    let error = union.validate("2002-02-30").unwrap_err();
    assert_eq!((error.kind(), error.position(), error.simple_type()), (ErrorKind::Lexical, None, &union));
    assert!(error.is_violation());
    assert_eq!(union.parse("2002-02-30").unwrap_err(), error);
}

#[test]
fn a_union_says_whether_only_a_declaration_is_missing() {
    let union = union_of(&[Datatype::QName, Datatype::Integer]);
    let kind = |literal: &str| {
        let error = union.parse_in(literal, &Context::new()).unwrap_err();
        assert_eq!((error.position(), error.simple_type(), error.is_violation()), (None, &union, true));
        error.kind()
    };
    assert_eq!((kind("p:a"), kind("1a")), (ErrorKind::Undeclared, ErrorKind::Lexical));
    assert_eq!(union.validate_in("p:a", &Context::new()), union.parse_in("p:a", &Context::new()).map(|_| ()));
    assert_eq!(union.validate("p:a"), Ok(()));
}

#[test]
fn a_member_type_that_cannot_tell_ends_the_search() {
    let name_or_text = union_of(&[Datatype::QName, Datatype::String]);
    let member_type = |context: &Context<'_>| {
        let assessment = name_or_text.assess_in("p:a", context).map_err(|error| error.kind())?;
        Ok(assessment.member_type().nearest_built_in())
    };
    assert_eq!(member_type(&Context::new().namespace("p", "http://example.org/")), Ok(Datatype::QName));
    assert_eq!(member_type(&Context::new()), Ok(Datatype::String));
    assert_eq!(member_type(&Context::partial()), Err(ErrorKind::NeedsContext));
    let day_or_text = union_of(&[Datatype::Date, Datatype::String]);
    assert_eq!(day_or_text.parse("9223372036854775808-01-01").unwrap_err().kind(), ErrorKind::Unsupported);
}

#[test]
fn a_value_is_written_as_the_first_member_type_that_has_it_does() {
    let span = union_of(&[Datatype::YearMonthDuration, Datatype::Duration]);
    assert_eq!(span.canonicalize("PT0S").as_deref(), Ok("P0M"));
    assert_eq!(span.canonicalize("PT24H").as_deref(), Ok("P1D"));
    let flag_or_number = union_of(&[Datatype::Boolean, Datatype::Integer]);
    assert_eq!(flag_or_number.canonicalize("01").as_deref(), Ok("1"));
}

#[test]
fn a_union_has_the_values_of_its_member_types() {
    let union = union_of(&[Datatype::Byte, Datatype::Date]);
    assert_eq!(union.contains(&Value::from(127)), Ok(true));
    assert_eq!(union.contains(&Value::from(128)), Ok(false));
    assert_eq!(union.contains(&Datatype::Date.parse("2002-10-10").unwrap()), Ok(true));
    let none = SimpleType::union_of::<Datatype>([]).unwrap();
    assert!(none.validate("").is_err());
    assert_eq!(none.contains(&Value::from(1)), Ok(false));
}

#[test]
fn an_assertion_sees_a_text_as_the_member_type_that_reads_it_first() {
    let xs = "http://www.w3.org/2001/XMLSchema";
    let union = |first: Datatype, refused: &str| {
        let test = Assertion::new(format!("not($value instance of {refused})")).namespace("xs", xs);
        union_of(&[first, Datatype::String]).restrict().assertion(test).build().unwrap()
    };
    let text = |text: &str| Datatype::String.parse(text).unwrap();
    let words = union(Datatype::Token, "xs:token");
    assert_eq!(words.contains(&text("a")), Ok(false));
    assert_eq!(words.contains(&text("a  b")), Ok(true));
    // The first member type reads a number from `1`, which is not this text.
    assert_eq!(union(Datatype::Integer, "xs:integer").contains(&text("1")), Ok(true));
    // A text in a list has the member type that reads it, whatever stands beside it.
    let item_type = union_of(&[Datatype::Token, Datatype::String, Datatype::Decimal]);
    let without_token = Assertion::new("every $item in $value satisfies not($item instance of xs:token)").namespace("xs", xs);
    let list = SimpleType::list_of(item_type).unwrap().restrict().assertion(without_token).build().unwrap();
    let (word, one) = (text("a").items()[0].clone(), Value::from(1));
    let contains = |items: [&Value; 2]| list.contains(&Value::from(items.into_iter().cloned().collect::<List>()));
    assert_eq!(contains([&word, &word]), Ok(false));
    assert_eq!(contains([&word, &one]), Ok(false));
    assert_eq!(contains([&one, &one]), Ok(true));
}

#[test]
fn a_union_normalizes_whitespace_for_the_member_type_that_accepts_the_result() {
    let number_or_text = union_of(&[Datatype::Integer, Datatype::String]);
    assert_eq!(number_or_text.normalize_white_space("\t7 "), "7");
    assert_eq!(number_or_text.normalize_white_space("\tx "), "\tx ");
    assert_eq!(union_of(&[Datatype::Integer]).normalize_white_space("\tx "), "\tx ");
}
