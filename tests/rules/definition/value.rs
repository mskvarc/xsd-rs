//! The values of a definition, and their canonical representations.

use crate::{
    definition::{list_of, union_of},
    facet::{built, source},
};
use std::borrow::Cow;
use xsd_rs::{Context, Datatype, List, SimpleType, TypedValue, Value, definition::Assertion, error::ErrorKind, facet::FacetKind, name::NcName};

/// The restriction by an assertion that no item is a value of `datatype` under the member type that has it.
fn without(base: &SimpleType, datatype: Datatype) -> SimpleType {
    asserted(base, &format!("every $item in $value satisfies not($item instance of {datatype})"))
}

/// The restriction by this test.
fn asserted(base: &SimpleType, test: &str) -> SimpleType {
    let assertion = Assertion::new(test).namespace("xs", "http://www.w3.org/2001/XMLSchema");
    built(base.restrict().assertion(assertion))
}

/// The list of these values, or the value itself when it is one.
fn list(items: &[(Datatype, &str)]) -> Value {
    let items = items.iter().flat_map(|(datatype, literal)| datatype.parse(literal).unwrap().items().to_vec());
    Value::from(items.collect::<List>())
}

#[test]
fn fac_11_a_pattern_can_leave_a_value_without_its_canonical_text() {
    let price = built(Datatype::Decimal.restrict().pattern(r"[0-9]+\.[0-9]{2}"));
    let error = price.canonicalize("12.50").unwrap_err();
    assert_eq!((error.kind(), error.simple_type()), (ErrorKind::NoCanonicalForm, &price));
    assert!(!error.is_violation());
    assert_eq!(price.canonicalize("012.25").as_deref(), Ok("12.25"));
    assert!(matches!(price.canonicalize("12.25"), Ok(Cow::Borrowed("12.25"))));
    let value = price.parse("12.50").unwrap();
    assert_eq!(price.canonical_text(&value).unwrap_err().kind(), ErrorKind::NoCanonicalForm);
    // A typed value is written by its primitive datatype then.
    assert_eq!(price.parse_typed("12.50").unwrap().to_string(), "12.5");
    let months = built(Datatype::YearMonthDuration.restrict().pattern("P0Y"));
    assert_eq!(months.canonicalize("P0Y").unwrap_err().kind(), ErrorKind::NoCanonicalForm);
    assert_eq!(months.parse_typed("P0Y").unwrap().to_string(), "P0M");
}

#[test]
fn val_12_a_value_is_written_under_its_datatype() {
    let zero = Datatype::Duration.parse("PT0S").unwrap();
    let months = built(Datatype::YearMonthDuration.restrict().max_inclusive("P9Y"));
    assert_eq!(months.canonical_text(&zero).as_deref(), Ok("P0M"));
    assert_eq!(built(Datatype::Duration.restrict()).canonical_text(&zero).as_deref(), Ok("PT0S"));
    assert_eq!(
        months.canonical_text(&Datatype::Duration.parse("P10Y").unwrap()).unwrap_err().kind(),
        ErrorKind::ValueSpace
    );
    let flag_or_number = union_of([Datatype::Boolean, Datatype::Integer]);
    assert_eq!(flag_or_number.canonicalize("01").as_deref(), Ok("1"));
    assert_eq!(flag_or_number.canonicalize("1").as_deref(), Ok("true"));
}

#[test]
fn val_13_a_pattern_leaves_the_answer_open_except_for_a_text() {
    let text = |literal| Datatype::Token.parse(literal).unwrap();
    let digits = |datatype: Datatype| built(datatype.restrict().pattern("[0-9 ]*"));
    let words = |literal: &str| list_of(Datatype::Token).parse(literal).unwrap();
    // A text, an IRI, and lists of texts with a pattern on the list and on the items.
    let german = built(Datatype::Token.restrict().pattern("[0-9]{5}"));
    for (simple_type, value) in [
        (german, text("1234 AB")),
        (digits(Datatype::AnyUri), Datatype::AnyUri.parse("a").unwrap()),
        (built(list_of(Datatype::Token).restrict().pattern("[0-9 ]*")), words("1 a")),
        (list_of(digits(Datatype::Token)), words("1 a")),
    ] {
        assert_eq!(simple_type.contains(&value), Ok(false), "{value} in {simple_type}");
        assert_eq!(TypedValue::new(&simple_type, value).unwrap_err().kind(), ErrorKind::ValueSpace);
    }
    // The names of entities, for which no context is needed to refuse them.
    let logo = Value::from("logo".parse::<NcName>().unwrap());
    let entity = built(Datatype::Entity.restrict().pattern("p.*"));
    assert_eq!(entity.contains(&logo), Ok(false));
    assert_eq!(
        entity.contains(&Value::from("photo".parse::<NcName>().unwrap())).unwrap_err().kind(),
        ErrorKind::NeedsContext
    );
    // A number, alone and in a list.
    let price = built(Datatype::Decimal.restrict().pattern(r"[0-9]+\.[0-9]{2}").max_inclusive(100));
    let half = Datatype::Decimal.parse("0.5").unwrap();
    let error = price.contains(&half).unwrap_err();
    assert_eq!(
        (error.kind(), error.facet(), error.is_violation()),
        (ErrorKind::NoCanonicalForm, Some(FacetKind::Pattern), false)
    );
    assert_eq!(list_of(&price).contains(&half).unwrap_err().kind(), ErrorKind::NoCanonicalForm);
    // Another facet can refuse it for certain.
    assert_eq!(price.contains(&Datatype::Decimal.parse("100.5").unwrap()), Ok(false));
    // A member type that cannot tell leaves the answer open only when no other one has the value.
    assert_eq!(union_of([price.clone(), Datatype::Decimal.into()]).contains(&half), Ok(true));
    assert_eq!(
        union_of([price, Datatype::Date.into()]).contains(&half).unwrap_err().kind(),
        ErrorKind::NoCanonicalForm
    );
}

#[test]
fn val_13_an_assertion_sees_each_text_of_a_list_under_the_member_type_that_reads_it() {
    use Datatype::{Date, Decimal, Duration, Integer, String, Token};
    // The first member type that accepts the literal `a` is `xs:token`, whatever stands beside it (section 4.3.13.3).
    let words = list_of(union_of([Token, String, Decimal]));
    let around = union_of([words.clone(), Date.into()]);
    for simple_type in [without(&words, Token), without(&around, Token)] {
        for (items, is_in) in [
            (&[(String, "a"), (String, "b")][..], false),
            (&[(String, "a"), (Decimal, "1")], false),
            (&[(Decimal, "1"), (String, "a")], false),
            (&[(Decimal, "1"), (Decimal, "2")], true),
            // `xs:token` has the text too, and no text with a space is an item.
            (&[(String, "a")], false),
        ] {
            let value = list(items);
            assert_eq!(simple_type.contains(&value), Ok(is_in), "{value} in {simple_type}");
            assert_eq!(TypedValue::new(&simple_type, value).is_ok(), is_in);
        }
    }
    // The first member type reads a number from the text `1`, so any other one that has the text is enough.
    let numbers = without(&list_of(union_of([Integer, String, Duration])), Integer);
    assert_eq!(numbers.contains(&list(&[(String, "1"), (Duration, "P1D")])), Ok(true));
    // An assertion on the item type itself says the same about the item.
    let items = list_of(without(&union_of([Token, String, Decimal]), Token));
    assert_eq!(items.contains(&list(&[(String, "a"), (Decimal, "1")])), Ok(false));
}

#[test]
fn val_13_a_member_type_that_cannot_tell_leaves_open_what_an_assertion_sees() {
    use Datatype::{Decimal, Entity, String, Token};
    let names = list_of(union_of([Entity, String, Decimal]));
    let without_token = without(&names, Token);
    for items in [&[(String, "logo"), (Decimal, "1")][..], &[(String, "logo"), (String, "photo")]] {
        let value = list(items);
        // Where the document declares the name, the literal starts with an `xs:ENTITY`, which is an `xs:token`.
        assert_eq!(without_token.contains(&value).unwrap_err().kind(), ErrorKind::NeedsContext);
        assert_eq!(TypedValue::new(&without_token, value.clone()).unwrap_err().kind(), ErrorKind::NeedsContext);
        assert_eq!(without_token.contains_in(&value, &Context::new().unparsed_entity("logo")), Ok(false));
        assert_eq!(without_token.contains_in(&value, &Context::new()), Ok(true));
        // Without an assertion it does not matter which member type has the name.
        assert_eq!(names.contains(&value), Ok(true));
    }
}

#[test]
fn val_13_an_assertion_that_one_member_type_of_an_item_breaks_can_leave_the_answer_open() {
    use Datatype::{Decimal, Integer, String, Token};
    let numbers = without(&list_of(union_of([Integer, Decimal, Token])), Integer);
    // The literal `1.0 a` has the value, because `xs:integer` does not accept `1.0`.
    let value = numbers.parse("1.0 a").unwrap();
    let error = numbers.contains(&value).unwrap_err();
    assert_eq!(
        (error.kind(), error.facet(), error.is_violation()),
        (ErrorKind::NoCanonicalForm, Some(FacetKind::Assertions), false)
    );
    assert_eq!(
        error.to_string(),
        "undecided for a restriction of a list, because an assertion refuses the value under one member type of an item, and another member type can have the item"
    );
    assert_eq!(TypedValue::new(&numbers, value.clone()).unwrap_err(), error);
    assert_eq!(numbers.contains(&list(&[(Decimal, "1.5"), (String, "a")])), Ok(true));
    // A definition that enumerates the value is refused for the same reason, and one that enumerates the literal is not.
    let refused = numbers.restrict().enumeration([value]).build().unwrap_err();
    assert_eq!(
        refused.to_string(),
        "the facet enumeration of a restriction of a list is refused, because an assertion of the base type keeps the crate from telling whether the value belongs to it, which a literal in place of the value can tell"
    );
    assert_eq!(source(&refused), &error);
    assert_eq!(built(numbers.restrict().enumeration(["1.0 a"])).validate("1.0 a"), Ok(()));
    // No item has another member type here, so the refusal is certain.
    let either = without(&list_of(union_of([Integer, Token])), Integer);
    assert_eq!(either.contains(&list(&[(Integer, "1"), (String, "a")])), Ok(false));
    assert_eq!(either.contains(&Value::from(1)), Ok(false));
}

#[test]
fn val_13_a_facet_that_asks_for_no_member_type_refuses_a_list_for_certain() {
    use Datatype::{Decimal, Entity, Integer, String};
    let refused = |simple_type: &SimpleType, value: &Value, facet, context: &Context<'_>| {
        assert_eq!(simple_type.contains_in(value, context), Ok(false), "{value} in {context:?}");
        let error = TypedValue::new_in(simple_type, value.clone(), context).unwrap_err();
        assert_eq!(
            (error.kind(), error.facet(), error.simple_type()),
            (ErrorKind::ValueSpace, Some(facet), simple_type)
        );
    };
    // Each number has a second member type, and the list is too long under all of them.
    let numbers = list_of(union_of([Integer, Decimal]));
    let short = built(numbers.restrict().max_length(1));
    refused(&short, &list(&[(Integer, "1"), (Integer, "2")]), FacetKind::MaxLength, &Context::partial());
    // The list refuses the names, so nobody has to know whether they are declared.
    let names = list(&[(String, "logo"), (String, "photo")]);
    for name in [SimpleType::from(Entity), built(Entity.restrict().min_length(1))] {
        for context in [Context::partial(), Context::new(), Context::new().unparsed_entity("logo")] {
            refused(&built(list_of(&name).restrict().max_length(1)), &names, FacetKind::MaxLength, &context);
            refused(&built(list_of(&name).restrict().pattern("[a-n ]*")), &names, FacetKind::Pattern, &context);
        }
        let error = TypedValue::new_in(list_of(&name), names.clone(), &Context::new()).unwrap_err();
        assert_eq!((error.kind(), error.facet(), error.simple_type()), (ErrorKind::ValueSpace, None, &name));
    }
}

#[test]
fn val_13_one_member_type_is_enough_for_a_value_that_no_literal_reaches() {
    use Datatype::{Duration, String, YearMonthDuration};
    let without_years = |base: &SimpleType| built(base.restrict().pattern("[^Y]*"));
    let year = list(&[(Duration, "P1Y"), (String, "a")]);
    let no_literal_gives = |datatype: &SimpleType, literals: &[&str], value: &Value| {
        for literal in literals {
            assert!(!datatype.parse(literal).is_ok_and(|read| read.identical(value)), "{literal:?}");
        }
    };
    // `P12M` belongs to the first member type, which the assertion refuses, and `xs:string` reads what has a `Y`.
    let months = without_years(&YearMonthDuration.into());
    let durations = without(&list_of(union_of([months, String.into(), Duration.into()])), YearMonthDuration);
    assert_eq!(durations.contains(&year), Ok(true));
    no_literal_gives(&durations, &["P1Y a", "P12M a", "P0Y12M a", "P1YT0S a"], &year);
    // The canonical representation has no `Y`. The only literals that `xs:duration` reads have one, and the list refuses them.
    let texts = list_of(union_of([without_years(&String.into()), Duration.into()]));
    let nothing = list(&[(Duration, "PT0S"), (String, "a")]);
    assert_eq!(without_years(&texts).contains(&nothing), Ok(true));
    no_literal_gives(&without_years(&texts), &["PT0S a", "P0M a", "P0Y a", "P0D a"], &nothing);
}

#[test]
fn an_assertion_sees_each_item_of_a_list_under_its_own_member_type() {
    // Nobody can tell whether the name is an entity, so the next member type of `part` has it.
    let name = asserted(&union_of([Datatype::Entity, Datatype::String]), "true()");
    let part = union_of([name, Datatype::String.into(), Datatype::YearMonthDuration.into()]);
    let parts = list_of(&part);
    let value = list(&[(Datatype::String, "logo"), (Datatype::Duration, "P0M")]);
    assert_eq!(TypedValue::new(&parts, value.clone()).unwrap().to_string(), "logo P0M");
    assert_ne!(asserted(&parts, "$value[2] instance of xs:string").contains(&value), Ok(true));
    let has_months = asserted(&parts, "$value[2] instance of xs:yearMonthDuration");
    assert_eq!(has_months.contains_in(&value, &Context::new()), Ok(true));
    // The assertion could also ask about the name, whose member type is not known here.
    assert_eq!(has_months.contains(&value).unwrap_err().kind(), ErrorKind::NeedsContext);
}

#[test]
fn val_16_an_assessment_names_the_member_types() {
    let small = built(Datatype::Integer.restrict().max_inclusive(9));
    let number = union_of([small.clone(), Datatype::Integer.into()]);
    let union = union_of([number.clone(), list_of(&number)]);
    let assessment = union.assess("7").unwrap();
    assert_eq!((assessment.member_type(), assessment.item_type(0)), (&small, None));
    assert_eq!(*union.assess("10").unwrap().member_type(), Datatype::Integer);
    let assessment = union.assess("7 10").unwrap();
    assert_eq!(assessment.member_type(), &union.member_types()[1]);
    let item_types = [0, 1, 2].map(|index| assessment.item_type(index).cloned());
    assert_eq!(item_types, [Some(small), Some(Datatype::Integer.into()), None]);
    // A facet of the union is asked behind the search and changes no member type.
    let narrow = built(union.restrict().enumeration(["10"]));
    assert_eq!(*narrow.assess("10").unwrap().member_type(), Datatype::Integer);
    assert_eq!(narrow.assess("7").unwrap_err().simple_type(), &narrow);
}

#[test]
fn val_21_a_typed_value_keeps_the_text_of_the_first_member_type() {
    let span = union_of([Datatype::YearMonthDuration, Datatype::Duration]);
    let spans = built(list_of(&span).restrict().max_length(2));
    for (simple_type, literal, text) in [(&span, "PT0S", "P0M"), (&span, "P0M", "P0M"), (&spans, "PT0S P1D", "P0M P1D")] {
        let typed = simple_type.parse_typed(literal).unwrap();
        assert_eq!(typed.to_string(), text);
        assert_eq!(simple_type.canonical_text(typed.value()).as_deref(), Ok(text));
        assert_eq!((typed.simple_type(), typed.nearest_built_in()), (simple_type, Datatype::AnySimpleType));
    }
    // The first member type cannot tell whether it has the number, so the one that read it writes it.
    let price = built(Datatype::Decimal.restrict().pattern(r"[0-9]+\.[0-9]{2}"));
    let either = union_of([price, Datatype::Decimal.into()]);
    assert_eq!(either.parse_typed("12.5").unwrap().to_string(), "12.5");
    let name = built(Datatype::QName.restrict().pattern("p:.*"));
    let context = Context::new().namespace("p", "http://example.org/");
    assert_eq!(name.parse_typed_in("p:a", &context).unwrap().to_string(), "{http://example.org/}a");
}

#[test]
fn a_facet_value_keeps_its_value_from_one_definition_to_the_next() {
    let base: SimpleType = built(Datatype::Double.restrict().min_inclusive("0.1").max_exclusive(f64::INFINITY));
    let (smallest, end) = (base.facets().min_inclusive().unwrap(), base.facets().max_exclusive().unwrap());
    let other = built(Datatype::Double.restrict().min_inclusive(smallest).max_exclusive(end));
    assert!(other.facets().min_inclusive().unwrap().identical(smallest));
    assert!(other.facets().max_exclusive().unwrap().identical(end));
    // A value of another datatype is refused and not written as a literal.
    let error = Datatype::Decimal.restrict().min_inclusive(smallest).build().unwrap_err();
    assert_eq!(source(&error).kind(), ErrorKind::ValueSpace);
}
