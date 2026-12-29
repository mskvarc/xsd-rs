//! What a context answers (XSD 1.1 Part 2 sections 3.3.18, 3.3.19 and 3.4.11, Part 1 section 3.13.4.2, Namespaces in XML 1.0
//! sections 3, 5 and 6).

use xsd_rs::{
    Context,
    Datatype,
    Error,
    SimpleType,
    definition::{Assertion, DefinitionErrorKind},
    error::ErrorKind,
    facet::FacetKind,
    name::{Entities, Entity, Notation, QName},
    temporal::TimezoneOffset,
};

/// Asserts what each literal stands for in the context.
fn assert_names(context: &Context<'_>, names: &[(&str, Result<&str, ErrorKind>)]) {
    for (literal, expected) in names {
        let name = xsd_rs::parse_in::<QName>(literal, context);
        let name = name.map(|name| name.to_string()).map_err(|error| error.kind());
        assert_eq!(name, expected.map(String::from), "{literal:?}");
    }
}

#[test]
fn the_context_that_knows_nothing_leaves_every_name_open() {
    let needs = Err(ErrorKind::NeedsContext);
    assert_names(&Context::partial(), &[("p:a", needs), ("a", needs)]);
    assert_eq!(xsd_rs::parse::<QName>("p:a").map_err(|error| error.kind()), Err(ErrorKind::NeedsContext));
    let entity = xsd_rs::parse::<Entity>("a").map_err(|error| error.kind());
    assert_eq!(entity, Err(ErrorKind::NeedsContext));
    let notation = Notation::resolve("a", &Context::partial().default_namespace("n")).map_err(|error| error.kind());
    assert_eq!(notation, Err(ErrorKind::NeedsContext));
}

#[test]
fn the_context_without_declarations_refuses_every_name_that_needs_one() {
    assert_names(&Context::new(), &[("p:a", Err(ErrorKind::Undeclared)), ("a", Ok("a"))]);
    assert_names(&Context::default(), &[("p:a", Err(ErrorKind::Undeclared)), ("a", Ok("a"))]);
    let kind = |error: Error| (error.kind(), error.is_violation());
    let entity = xsd_rs::parse_in::<Entity>("a", &Context::new()).map_err(kind);
    assert_eq!(entity, Err((ErrorKind::Undeclared, true)));
    let entities = xsd_rs::parse_in::<Entities>("a b", &Context::new().unparsed_entity("a")).map_err(kind);
    assert_eq!(entities, Err((ErrorKind::Undeclared, true)));
    assert_eq!(Notation::resolve("a", &Context::new()).map_err(kind), Err((ErrorKind::Undeclared, true)));
}

#[test]
fn a_declaration_changes_the_answer_for_its_own_name_alone() {
    let (needs, undeclared) = (Err(ErrorKind::NeedsContext), Err(ErrorKind::Undeclared));
    let unknown = Context::partial().namespace("p", "http://example.org/");
    assert_names(&unknown, &[("p:a", Ok("{http://example.org/}a")), ("q:a", needs), ("a", needs)]);
    let new = Context::new().namespace("p", "http://example.org/");
    assert_names(&new, &[("p:a", Ok("{http://example.org/}a")), ("q:a", undeclared), ("a", Ok("a"))]);
    let default = Context::new().default_namespace("http://example.org/");
    assert_names(&default, &[("p:a", undeclared), ("a", Ok("{http://example.org/}a"))]);

    let context = Context::new().unparsed_entity("a").notation(QName::new("", "b").unwrap());
    let kind = |error: Error| error.kind();
    assert_eq!(xsd_rs::parse_in::<Entity>("a", &context).map(|entity| entity.to_string()).as_deref(), Ok("a"));
    assert_eq!(xsd_rs::parse_in::<Entity>("b", &context).map_err(kind), Err(ErrorKind::Undeclared));
    assert_eq!(Notation::resolve("b", &context).map(|notation| notation.to_string()).as_deref(), Ok("b"));
    assert_eq!(Notation::resolve("a", &context).map_err(kind), Err(ErrorKind::Undeclared));
}

#[test]
fn an_empty_namespace_name_takes_a_binding_away() {
    let context = Context::new().namespace("p", "http://example.org/").default_namespace("http://example.org/");
    let context = context.namespace("p", "").default_namespace("");
    assert_names(&context, &[("p:a", Err(ErrorKind::Undeclared)), ("a", Ok("a"))]);
}

#[test]
fn the_empty_prefix_is_that_of_the_default_namespace() {
    let context = Context::new().namespace("", "http://example.org/");
    assert_names(&context, &[("a", Ok("{http://example.org/}a"))]);
}

#[test]
fn the_prefixes_xml_and_xmlns_mean_the_same_in_every_context() {
    let bound = Context::new().namespace("xml", "http://example.org/").namespace("xmlns", "http://example.org/");
    for context in [Context::partial(), Context::new(), bound] {
        let names: &[_] = &[
            ("xml:lang", Ok("{http://www.w3.org/XML/1998/namespace}lang")),
            ("xmlns:a", Err(ErrorKind::Undeclared)),
        ];
        assert_names(&context, names);
    }
}

#[test]
fn the_check_of_a_literal_asks_no_context() {
    for (datatype, literal) in [(Datatype::QName, "p:a"), (Datatype::Entity, "a"), (Datatype::Entities, "a b")] {
        assert_eq!(datatype.validate(literal), Ok(()), "{literal:?} as {datatype}");
    }
}

#[test]
fn the_check_in_a_context_refuses_what_reading_in_it_refuses() {
    let context = Context::new().namespace("p", "http://example.org/").unparsed_entity("a");
    let name_or_number = SimpleType::union_of([Datatype::QName, Datatype::Integer]).unwrap();
    let names = SimpleType::list_of(Datatype::QName).unwrap();
    for (simple_type, valid, refused) in [
        (SimpleType::from(Datatype::QName), "p:a", "q:a"),
        (SimpleType::from(Datatype::Entity), "a", "b"),
        (SimpleType::from(Datatype::Entities), "a a", "a b"),
        (name_or_number, "p:a", "q:a"),
        (names, "p:a a", "p:a q:a"),
    ] {
        assert_eq!(simple_type.validate_in(valid, &context), Ok(()), "{valid:?} as {simple_type}");
        let error = simple_type.validate_in(refused, &context).unwrap_err();
        assert_eq!(
            (error.kind(), error.is_violation()),
            (ErrorKind::Undeclared, true),
            "{refused:?} as {simple_type}"
        );
        assert_eq!(simple_type.parse_in(refused, &context).unwrap_err(), error);
        // What a context does not know is no reason to refuse.
        assert_eq!(simple_type.validate_in(refused, &Context::partial()), Ok(()), "{refused:?} as {simple_type}");
    }
    let name_or_text = SimpleType::union_of([Datatype::QName, Datatype::String]).unwrap();
    assert_eq!(name_or_text.validate_in("q:a", &context), Ok(()));
    assert_eq!(Datatype::QName.validate_in("p:a", &context), Ok(()));
    assert_eq!(Datatype::QName.validate_in("q:a", &context).unwrap_err().kind(), ErrorKind::Undeclared);
    assert_eq!(Datatype::QName.validate_in("xmlns:a", &Context::partial()), Ok(()));
}

#[test]
fn a_facet_asks_the_context_only_when_it_compares_names() {
    let schema = Context::new().namespace("p", "http://example.org/");
    let colour = Datatype::QName.restrict_in(&schema).enumeration(["p:red"]).build().unwrap();
    let kind = |context: &Context<'_>, literal| colour.validate_in(literal, context).map_err(|error| (error.kind(), error.is_violation()));
    // The document binds its own prefixes, and the definition keeps the names of its schema.
    let document = Context::new().default_namespace("http://example.org/").namespace("p", "http://example.com/");
    assert_eq!(kind(&document, "red"), Ok(()));
    assert_eq!(kind(&document, "p:red"), Err((ErrorKind::Facet, true)));
    assert_eq!(kind(&Context::new(), "p:red"), Err((ErrorKind::Undeclared, true)));
    assert_eq!(kind(&Context::partial(), "p:red"), Err((ErrorKind::NeedsContext, false)));
    let short = Datatype::QName.restrict().pattern("[a-z:]*").min_length(1).build().unwrap();
    assert_eq!(short.validate("p:red"), Ok(()));
}

#[test]
fn a_definition_reads_the_names_of_its_facets_in_its_own_context() {
    let gif = QName::new("http://example.org/", "gif").unwrap();
    let schema = Context::new().namespace("p", "http://example.org/").notation(gif.clone());
    let answer = |context: &Context<'_>, datatype: Datatype, literal: &str| {
        let answer = datatype.restrict_in(context).enumeration([literal]).build();
        answer.map(|_| ()).map_err(|error| (error.kind(), error.is_violation()))
    };
    for datatype in [Datatype::QName, Datatype::Notation] {
        assert_eq!(answer(&schema, datatype, "p:gif"), Ok(()), "{datatype}");
        assert_eq!(answer(&schema, datatype, "q:gif"), Err((DefinitionErrorKind::FacetValue, true)), "{datatype}");
        assert_eq!(
            answer(&Context::partial(), datatype, "p:gif"),
            Err((DefinitionErrorKind::NeedsContext, false)),
            "{datatype}"
        );
    }
    assert_eq!(answer(&schema, Datatype::Notation, "p:png"), Err((DefinitionErrorKind::FacetValue, true)));
    // A document that declares no notation can use those of the definition.
    let format = Datatype::Notation.restrict_in(&schema).enumeration(["p:gif"]).build().unwrap();
    let document = Context::new().default_namespace("http://example.org/");
    assert_eq!(format.parse_in("gif", &document), Ok(Notation::assume_declared(gif).into()));
}

#[test]
fn a_binding_of_the_empty_prefix_changes_nothing_in_an_assertion() {
    let (xsd, other) = ("http://www.w3.org/2001/XMLSchema", "http://example.org/");
    let test = || Assertion::new("$value instance of integer");
    let code = |assertion: Assertion| {
        let built = Datatype::Integer.restrict().assertion(assertion).build();
        built.err().and_then(|error| error.code().map(String::from))
    };
    assert_eq!(code(test().namespace("", xsd)).as_deref(), Some("XPST0051"));
    assert_eq!(code(test().namespace("", other).default_namespace(xsd)), None);
    assert_eq!(code(test().default_namespace(xsd).namespace("", other)), None);
}

/// The restriction of a datatype by one test, in which `xs` stands for the namespace of the built-in datatypes.
fn asserted(datatype: Datatype, test: &str) -> SimpleType {
    let test = Assertion::new(test).namespace("xs", "http://www.w3.org/2001/XMLSchema");
    datatype.restrict().assertion(test).build().unwrap()
}

/// Whether the assertion of a datatype holds for a literal in a context.
fn holds(simple_type: &SimpleType, literal: &str, context: &Context<'_>) -> bool {
    let refusal = simple_type.validate_in(literal, context).err();
    refusal.is_none_or(|error| {
        assert_eq!(error.facet(), Some(FacetKind::Assertions), "{literal:?} as {simple_type}");
        false
    })
}

#[test]
fn the_implicit_time_zone_is_utc_unless_a_context_sets_another() {
    let is_noon = asserted(Datatype::Time, "$value = xs:time('12:00:00Z')");
    let hour_ahead = TimezoneOffset::from_minutes(60).unwrap();
    for context in [Context::partial(), Context::new()] {
        assert!(holds(&is_noon, "12:00:00", &context));
        let context = context.implicit_timezone(hour_ahead);
        assert!(!holds(&is_noon, "12:00:00", &context));
        assert!(holds(&is_noon, "13:00:00", &context));
        assert!(holds(&is_noon, "12:00:00Z", &context));
    }
    // A bound does not use it. The time can be 14 hours before the bound and after it.
    let from_noon = Datatype::Time.restrict().min_inclusive("12:00:00Z").build().unwrap();
    assert_eq!(from_noon.validate("12:00:00").unwrap_err().facet(), Some(FacetKind::MinInclusive));
}

#[test]
fn the_current_time_is_that_of_the_system_clock_unless_a_context_sets_another() {
    let past = asserted(Datatype::Date, "$value lt current-date()");
    for context in [Context::partial(), Context::new()] {
        assert!(holds(&past, "1970-01-01", &context));
        assert!(!holds(&past, "9999-01-01", &context));
        let context = context.current_date_time(xsd_rs::parse("2002-10-10T12:00:00Z").unwrap());
        assert!(holds(&past, "2002-10-09", &context));
        assert!(!holds(&past, "2002-10-10", &context));
    }
    let is_local = asserted(Datatype::Integer, "timezone-from-dateTime(current-dateTime()) = implicit-timezone()");
    let context = Context::partial().implicit_timezone(TimezoneOffset::from_minutes(330).unwrap());
    assert!(holds(&is_local, "1", &context));
    let context = context.current_date_time(xsd_rs::parse("2002-10-10T12:00:00Z").unwrap());
    assert!(!holds(&is_local, "1", &context));
}

#[test]
fn one_call_has_one_current_time() {
    // The digits of the second differ between two readings of the clock, so with one for each item both member types
    // would appear.
    let is_even = "floor(seconds-from-dateTime(current-dateTime()) * 1000000) mod 2 = 0";
    let even = asserted(Datatype::NcName, is_even);
    let item_type = SimpleType::union_of([&even, &SimpleType::from(Datatype::NcName)]).unwrap();
    let list = SimpleType::list_of(&item_type).unwrap();
    let literal = ["a"; 500].join(" ");
    for _ in 0..20 {
        let assessment = list.assess(&literal).unwrap();
        let first = assessment.item_type(0);
        assert!((0..500).all(|index| assessment.item_type(index) == first));
    }
}
