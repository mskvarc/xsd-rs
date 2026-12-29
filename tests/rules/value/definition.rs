//! Lists and unions that a caller defines.

use crate::value::context;
use std::borrow::Cow;
use xsd_rs::{
    Context,
    Datatype,
    Error,
    List,
    SimpleType,
    TypedValue,
    Value,
    error::ErrorKind,
    facet::FacetKind,
    name::{Entity, NcName},
};

/// The list of these items.
fn list_of(item_type: impl Into<SimpleType>) -> SimpleType {
    SimpleType::list_of(item_type).unwrap()
}

/// The union of these member types.
fn union_of<T: Into<SimpleType>>(member_types: impl IntoIterator<Item = T>) -> SimpleType {
    SimpleType::union_of(member_types).unwrap()
}

/// The kind of an error and the place in the literal.
fn fault(error: &Error) -> (ErrorKind, Option<usize>) {
    (error.kind(), error.position())
}

#[test]
fn uni_3_the_first_member_type_that_accepts_a_literal_gives_the_value() {
    let number_or_text = union_of([Datatype::Integer, Datatype::Decimal, Datatype::String]);
    let text_or_number = union_of([Datatype::String, Datatype::Integer]);
    for (union, literal, member_type) in [
        (&number_or_text, "1", Datatype::Integer),
        (&number_or_text, "1.0", Datatype::Decimal),
        (&number_or_text, "1e0", Datatype::String),
        (&text_or_number, "1", Datatype::String),
    ] {
        let assessment = union.assess(literal).unwrap();
        assert_eq!(*assessment.member_type(), member_type, "{literal:?}");
        assert_eq!(assessment.item_type(0), None, "{literal:?}");
        assert!(assessment.value().identical(&member_type.parse(literal).unwrap()), "{literal:?}");
        assert!(union.parse(literal).unwrap().identical(assessment.value()), "{literal:?}");
        assert_eq!(union.validate(literal), Ok(()), "{literal:?}");
    }
    let nested = union_of([
        union_of([Datatype::Boolean, Datatype::Integer]),
        list_of(union_of([Datatype::Date, Datatype::Integer])),
    ]);
    assert_eq!(*nested.assess("1").unwrap().member_type(), Datatype::Boolean);
    assert_eq!(*nested.assess("2").unwrap().member_type(), Datatype::Integer);
    let assessment = nested.assess("2002-10-10 1").unwrap();
    assert_eq!(*assessment.member_type(), nested.member_types()[1]);
    let item_types = [0, 1, 2].map(|index| assessment.item_type(index).map(SimpleType::nearest_built_in));
    assert_eq!(item_types, [Some(Datatype::Date), Some(Datatype::Integer), None]);
    let error = nested.validate("2002-10-10 a").unwrap_err();
    assert_eq!((fault(&error), error.simple_type()), ((ErrorKind::Lexical, None), &nested));
    // A union without member types has no literal and no value.
    let empty = union_of::<Datatype>([]);
    assert_eq!(empty.validate("").unwrap_err().kind(), ErrorKind::Lexical);
    assert_eq!(empty.contains(&Value::from(1)), Ok(false));
}

#[test]
fn ctx_4_a_member_type_that_cannot_tell_ends_the_search() {
    let name_or_text = union_of([Datatype::QName, Datatype::String]);
    let member_type = |context: &Context<'_>| {
        let assessment = name_or_text.assess_in("q:a", context).map_err(|error| error.kind())?;
        Ok(assessment.member_type().nearest_built_in())
    };
    assert_eq!(member_type(&Context::new()), Ok(Datatype::String));
    assert_eq!(member_type(&Context::new().namespace("q", "http://example.org/")), Ok(Datatype::QName));
    assert_eq!(member_type(&Context::partial()), Err(ErrorKind::NeedsContext));
    let day_or_text = union_of([Datatype::Date, Datatype::String]);
    assert_eq!(day_or_text.parse("2147483648-01-01").unwrap_err().kind(), ErrorKind::Unsupported);
    assert_eq!(day_or_text.validate("2147483648-01-01"), Ok(()));
    let entity_or_text = union_of([Datatype::Entity, Datatype::String]);
    assert_eq!(entity_or_text.parse("logo").unwrap_err().kind(), ErrorKind::NeedsContext);
    let entity_or_span = union_of([Datatype::Entity, Datatype::Duration]);
    let canonical = |context: &Context<'_>| entity_or_span.canonicalize_in("PT60S", context).map_err(|error| error.kind());
    assert_eq!(canonical(&Context::partial()), Err(ErrorKind::NeedsContext));
    assert_eq!(canonical(&Context::new()).as_deref(), Ok("PT1M"));
    assert_eq!(canonical(&Context::new().unparsed_entity("PT60S")).as_deref(), Ok("PT60S"));
}

#[test]
fn ctx_4_a_union_reports_the_first_name_that_is_not_declared() {
    let nothing = Context::new();
    // Of `zz q:a`, the first list misses the entity `zz`, and the second one misses the prefix `q`.
    let prefixed = Datatype::QName.restrict().pattern(".*:.*").build().unwrap();
    let entities = list_of(union_of([Datatype::Entity.into(), prefixed]));
    let names = list_of(union_of([Datatype::NcName, Datatype::QName]));
    let refusal = |member_types: &[&SimpleType]| {
        let union = union_of(member_types.iter().copied());
        let error = union.parse_in("zz q:a", &nothing).unwrap_err();
        assert_eq!(
            (fault(&error), error.facet(), error.simple_type()),
            ((ErrorKind::Undeclared, None), None, &union)
        );
        assert_eq!(union.validate_in("zz q:a", &nothing).unwrap_err(), error);
        error.reason().to_string()
    };
    let (of_entity, of_prefix) = (refusal(&[&entities]), refusal(&[&names]));
    assert_ne!(of_entity, of_prefix);
    assert_eq!(refusal(&[&entities, &names]), of_entity);
    assert_eq!(refusal(&[&names, &entities]), of_prefix);
}

#[test]
fn err_4_a_union_says_that_a_name_is_not_declared() {
    let (name, entity) = (union_of([Datatype::QName]), union_of([Datatype::Integer, Datatype::Entity]));
    let nested = union_of([entity.clone(), Datatype::Date.into()]);
    let nothing = Context::new();
    for (simple_type, literal) in [(&name, "q:a"), (&entity, "zz"), (&nested, "zz")] {
        assert_eq!(simple_type.validate(literal), Ok(()), "{literal:?}");
        let error = simple_type.parse_in(literal, &nothing).unwrap_err();
        assert_eq!(simple_type.validate_in(literal, &nothing).unwrap_err(), error, "{literal:?}");
        assert_eq!((fault(&error), error.simple_type()), ((ErrorKind::Undeclared, None), simple_type));
        assert_eq!(simple_type.assess_in(literal, &nothing).unwrap_err(), error, "{literal:?}");
    }
    // Another member type that accepts the literal makes it valid.
    let name_or_text = union_of([Datatype::QName, Datatype::String]);
    assert_eq!(name_or_text.validate_in("q:a", &nothing), Ok(()));
    assert_eq!(list_of(&name_or_text).validate_in("q:a 1", &nothing), Ok(()));
    let names = list_of(&entity);
    let error = names.parse_in("a zz 1", &context()).unwrap_err();
    assert_eq!(
        (error.kind(), error.item_range(), error.simple_type()),
        (ErrorKind::Undeclared, Some(2..4), &entity)
    );
    assert_eq!(names.validate_in("a zz 1", &context()).unwrap_err(), error);
    // An item that no declaration makes valid is told first, and so is a literal that no member type has.
    let error = names.parse_in("zz 1.5", &nothing).unwrap_err();
    assert_eq!((error.kind(), error.item_range()), (ErrorKind::Lexical, Some(3..6)));
    assert_eq!(fault(&entity.parse_in("1.5", &nothing).unwrap_err()), (ErrorKind::Lexical, None));
    // A later member type that cannot tell goes before the name.
    let name_or_span = union_of([Datatype::Entity, Datatype::Duration]);
    let unsupported = name_or_span.parse_in("P18446744073709551616M", &nothing).unwrap_err();
    assert_eq!(unsupported.kind(), ErrorKind::Unsupported);
}

#[test]
fn a_member_type_that_cannot_tell_keeps_a_union_from_writing_a_value() {
    let logo = Value::from("logo".parse::<NcName>().unwrap());
    let name = union_of([Datatype::Entity, Datatype::NcName]);
    // A later member type surely has the value, and the first one may be the one that writes it.
    assert_eq!(name.contains(&logo), Ok(true));
    assert_eq!(name.canonical_text(&logo).unwrap_err().kind(), ErrorKind::NeedsContext);
    assert_eq!(name.canonical_text_in(&logo, &Context::new()).as_deref(), Ok("logo"));
    let turned = union_of([Datatype::NcName, Datatype::Entity]);
    assert_eq!(turned.canonical_text(&logo).as_deref(), Ok("logo"));
}

#[test]
fn list_10_a_pattern_of_the_item_type_can_leave_a_list_without_a_text() {
    let short = Datatype::Double.restrict().pattern(".{0,3}").build().unwrap();
    for simple_type in [list_of(&short), list_of(union_of([&short]))] {
        // The canonical representation of 1 is `1.0E0`, which the pattern refuses.
        let value = simple_type.parse("1 NaN").unwrap();
        let canonicalized = simple_type.canonicalize("1 NaN").unwrap_err();
        assert_eq!(
            (canonicalized.kind(), canonicalized.facet()),
            (ErrorKind::NoCanonicalForm, Some(FacetKind::Pattern))
        );
        assert_eq!(simple_type.canonical_text(&value).unwrap_err().kind(), ErrorKind::NoCanonicalForm);
        assert_eq!(simple_type.canonicalize("NaN INF").as_deref(), Ok("NaN INF"));
    }
}

#[test]
fn val_23_a_literal_of_a_definition_is_canonical_under_the_definition() {
    let percentage = Datatype::Integer.restrict().max_inclusive(100).build().unwrap();
    let price = Datatype::Decimal.restrict().pattern("[0-9]+\\.[0-9]{2}").build().unwrap();
    let span = union_of([Datatype::YearMonthDuration, Datatype::Duration]);
    let numbers = list_of(Datatype::Decimal);
    for (simple_type, literal, is_canonical) in [
        (&percentage, "40", true),
        (&percentage, "+40", false),
        (&price, "1.25", true),
        // The first member type writes the empty duration in months.
        (&span, "P0M", true),
        (&span, "PT0S", false),
        (&numbers, "1 2.5", true),
        (&numbers, "1.0 2.5", false),
        (&numbers, "", true),
    ] {
        assert_eq!(simple_type.is_canonical(literal), Ok(is_canonical), "{literal:?} as {simple_type}");
    }
    for (simple_type, literal, kind, facet) in [
        (&percentage, "101", ErrorKind::Facet, Some(FacetKind::MaxInclusive)),
        // The canonical representation is `1.5`, which the pattern refuses.
        (&price, "1.50", ErrorKind::NoCanonicalForm, Some(FacetKind::Pattern)),
        (&numbers, "1 x", ErrorKind::Lexical, None),
    ] {
        let error = simple_type.is_canonical(literal).unwrap_err();
        assert_eq!((error.kind(), error.facet()), (kind, facet), "{literal:?} as {simple_type}");
        assert_eq!(simple_type.canonicalize(literal), Err(error), "{literal:?} as {simple_type}");
    }
}

#[test]
fn an_item_that_is_refused_goes_before_one_that_is_left_open() {
    let names = list_of(union_of([Datatype::Entity, Datatype::Integer]));
    let logo = Value::from("logo".parse::<NcName>().unwrap());
    let list = |items: [Value; 2]| Value::from(List::from(items.to_vec()));
    assert_eq!(names.contains(&list([logo.clone(), Value::from(true)])), Ok(false));
    assert_eq!(names.contains(&list([Value::from(true), logo.clone()])), Ok(false));
    let open = names.contains(&list([logo, Value::from(1)]));
    assert_eq!(open.unwrap_err().kind(), ErrorKind::NeedsContext);
}

#[test]
fn a_union_writes_a_value_as_the_first_member_type_that_has_it_does() {
    let span = union_of([Datatype::YearMonthDuration, Datatype::Duration]);
    let flag_or_number = union_of([Datatype::Boolean, Datatype::Integer]);
    for (union, literal, canonical) in [
        (&span, "PT0S", "P0M"),
        (&span, "P12M", "P1Y"),
        (&span, "P1DT24H", "P2D"),
        (&flag_or_number, "01", "1"),
        (&flag_or_number, "true", "true"),
        (&list_of(span.clone()), "PT0S P0Y P1D", "P0M P0M P1D"),
    ] {
        assert_eq!(union.canonicalize(literal).as_deref(), Ok(canonical), "{literal:?}");
        let typed = union.parse_typed(literal).unwrap();
        assert_eq!(typed.to_string(), canonical, "{literal:?}");
        assert_eq!(union.canonical_text(typed.value()).as_deref(), Ok(canonical), "{literal:?}");
        assert_eq!(TypedValue::new(union, typed.value().clone()).unwrap().to_string(), canonical, "{literal:?}");
    }
    assert!(matches!(span.canonicalize("P1D"), Ok(Cow::Borrowed("P1D"))));
    // A name has a value and no text of its own.
    let name = union_of([Datatype::QName]);
    assert_eq!(name.canonicalize_in("p:a", &context()).unwrap_err().kind(), ErrorKind::NoCanonicalForm);
    assert_eq!(name.parse_typed_in("p:a", &context()).unwrap().to_string(), "{http://example.org/}a");
}

#[test]
fn white_space_is_that_of_the_member_type_that_gives_the_value() {
    let texts = [Datatype::Integer, Datatype::NormalizedString, Datatype::String].map(SimpleType::from);
    let [number, line, text] = &texts;
    let nested = union_of([union_of([number.clone(), Datatype::Entity.into()]), list_of(Datatype::Date), text.clone()]);
    let normalized = |simple_type: &SimpleType, text| simple_type.normalize_white_space_in(text, &context()).into_owned();
    for (simple_type, given, expected) in [
        (&union_of([number, line]), "\t7 ", "7"),
        (&union_of([number, line]), "\tx ", " x "),
        (&union_of([number, text]), "\tx ", "\tx "),
        (&union_of([number]), "\tx ", "\tx "),
        (&nested, " 7 ", "7"),
        (&nested, " a ", "a"),
        (&nested, " c ", " c "),
        (&nested, " 2002-10-10\n2002-10-11 ", "2002-10-10 2002-10-11"),
        (&list_of(text), " a\n b ", "a b"),
    ] {
        assert_eq!(normalized(simple_type, given), expected, "{given:?}");
    }
}

#[test]
fn a_value_is_in_a_union_when_a_member_type_has_it() {
    let number_or_day = union_of([Datatype::Byte, Datatype::Date]);
    let read = |datatype: Datatype, literal| datatype.parse(literal).unwrap();
    for (value, is_in) in [
        (read(Datatype::Integer, "127"), true),
        (read(Datatype::Integer, "128"), false),
        (read(Datatype::Date, "2002-10-10"), true),
        (read(Datatype::String, "1"), false),
        (read(Datatype::NmTokens, "a b"), false),
    ] {
        assert_eq!(number_or_day.contains(&value), Ok(is_in), "{value}");
        assert_eq!(
            TypedValue::new(&number_or_day, value.clone()).map_err(|error| error.kind()).err(),
            (!is_in).then_some(ErrorKind::ValueSpace),
            "{value}"
        );
    }
    // The answer is open when only a member type that cannot tell may have the value.
    let logo = Value::from("logo".parse::<NcName>().unwrap());
    let entity = union_of([Datatype::Entity, Datatype::Integer]);
    assert_eq!(entity.contains(&logo).unwrap_err().kind(), ErrorKind::NeedsContext);
    assert_eq!(entity.contains_in(&logo, &Context::new()), Ok(false));
    assert_eq!(entity.contains(&Value::from(1)), Ok(true));
    assert_eq!(union_of([Datatype::Entity, Datatype::NcName]).contains(&logo), Ok(true));
}

#[test]
fn list_5_an_item_is_not_empty_and_has_no_whitespace() {
    let texts = list_of(Datatype::String);
    assert_eq!(texts.parse("a b").unwrap().items().len(), 2);
    assert_eq!(texts.parse("").unwrap().items().len(), 0);
    for (literal, position) in [(" ", 0), ("a ", 2), (" a", 0), ("a  b", 2)] {
        let error = texts.validate(literal).unwrap_err();
        assert_eq!(
            (fault(&error), error.simple_type()),
            ((ErrorKind::Lexical, Some(position)), &texts),
            "{literal:?}"
        );
        assert_eq!(texts.parse(literal).unwrap_err(), error, "{literal:?}");
    }
    let one = |datatype: Datatype, literal| datatype.parse(literal).unwrap();
    let reason = "an item of a list is not empty and has no whitespace";
    for text in ["a b", ""] {
        let error = TypedValue::new(&texts, one(Datatype::String, text)).unwrap_err();
        assert_eq!((fault(&error), error.simple_type()), ((ErrorKind::ValueSpace, None), &texts), "{text:?}");
        assert_eq!(error.reason().to_string(), reason, "{text:?}");
    }
    for (list, value, is_in) in [
        (&texts, one(Datatype::String, "a"), true),
        (&texts, one(Datatype::String, "a b"), false),
        (&texts, one(Datatype::String, "a\u{a0}b"), true),
        (&texts, one(Datatype::String, "\n"), false),
        (&texts, one(Datatype::String, ""), false),
        (&list_of(Datatype::AnyUri), one(Datatype::AnyUri, "a b"), false),
        (&list_of(Datatype::HexBinary), one(Datatype::HexBinary, ""), false),
        (&list_of(Datatype::HexBinary), one(Datatype::HexBinary, "00"), true),
        (&list_of(Datatype::Base64Binary), one(Datatype::Base64Binary, ""), false),
        (&list_of(Datatype::Base64Binary), one(Datatype::Base64Binary, "AQ ID"), true),
    ] {
        assert_eq!(list.contains(&value), Ok(is_in), "{value:?}");
    }
}

#[test]
fn list_5_an_item_of_a_text_ends_at_every_whitespace() {
    let lists = [
        list_of(Datatype::String),
        list_of(Datatype::AnyUri),
        list_of(Datatype::String.restrict().max_length(9).build().unwrap()),
        list_of(union_of([Datatype::Integer, Datatype::String])),
    ];
    let separator = "a single space separates two items of a list, and no other whitespace does";
    let around = "the literal has whitespace around it, and none is allowed there";
    for list in lists {
        let pair = list.restrict().length(1).build().unwrap();
        for (literal, position, expected) in [
            ("a\tb", 1, separator),
            ("a\nb", 1, separator),
            ("a\rb", 1, separator),
            ("\n", 0, around),
            ("a \t", 2, around),
            ("a b\r", 3, around),
            ("a\r\nb c", 1, separator),
        ] {
            for simple_type in [&list, &pair] {
                let error = simple_type.validate(literal).unwrap_err();
                assert_eq!(
                    (fault(&error), error.simple_type()),
                    ((ErrorKind::Lexical, Some(position)), simple_type),
                    "{literal:?}"
                );
                assert_eq!(error.reason().to_string(), expected, "{literal:?}");
                assert_eq!(simple_type.parse(literal).unwrap_err(), error, "{literal:?}");
                assert_eq!(simple_type.assess(literal).unwrap_err(), error, "{literal:?}");
                assert_eq!(simple_type.canonicalize(literal).unwrap_err(), error, "{literal:?}");
            }
            assert_eq!(list.validate(&list.normalize_white_space(literal)), Ok(()), "{literal:?}");
        }
    }
}

#[test]
fn a_list_reads_checks_and_writes_the_values_of_its_item_type() {
    let days = list_of(Datatype::Date);
    let (literal, canonical) = ("2002-10-10+00:00 2002-10-10", "2002-10-10Z 2002-10-10");
    assert_eq!(days.parse(literal).unwrap().to_string(), canonical);
    assert_eq!(days.canonicalize(literal).as_deref(), Ok(canonical));
    assert!(matches!(days.canonicalize("2002-10-10Z 2002-10-10"), Ok(Cow::Borrowed(_))));
    let error = days.validate("2002-10-10 2002-02-30").unwrap_err();
    assert_eq!((fault(&error), *error.simple_type() == Datatype::Date), ((ErrorKind::Lexical, Some(19)), true));
    let error = TypedValue::new(&days, 1).unwrap_err();
    assert_eq!((fault(&error), *error.simple_type() == Datatype::Date), ((ErrorKind::ValueSpace, None), true));
    let logos = list_of(Datatype::Entity);
    assert_eq!(logos.parse_in("logo logo", &Context::new()).unwrap_err().item_range(), Some(0..4));
    let logo = Value::from(Entity::assume_declared("logo".parse().unwrap()));
    assert_eq!(logos.contains(&logo).unwrap_err().kind(), ErrorKind::NeedsContext);
}
