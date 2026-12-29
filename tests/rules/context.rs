//! What a literal alone does not say.

use xsd_rs::{
    Context,
    Datatype,
    SimpleType,
    TypedValue,
    Value,
    definition::Assessment,
    error::ErrorKind,
    literal::Lexical,
    name::{Entities, Entity, NcName, Notation, QName},
};

/// The namespace that the prefix `p` has in these tests.
const NAMESPACE: &str = "http://example.org/";

/// The namespace name of a `QName`, or the kind of the error.
fn namespace(literal: &str, context: &Context<'_>) -> Result<Option<String>, ErrorKind> {
    xsd_rs::parse_in::<QName>(literal, context)
        .map(|name| name.namespace().map(str::to_owned))
        .map_err(|error| error.kind())
}

/// The kind of the error for an entity, or `None` when it is declared.
fn entity(name: &str, context: &Context<'_>) -> Option<ErrorKind> {
    xsd_rs::parse_in::<Entity>(name, context).err().map(|error| error.kind())
}

/// The kind of the error for a notation, or `None` when it is declared.
fn notation(literal: &str, context: &Context<'_>) -> Option<ErrorKind> {
    Notation::resolve(literal, context).err().map(|error| error.kind())
}

/// The nine operations that have a form with a context, by the kind of the error of each.
#[test]
fn ctx_1_the_form_without_a_context_knows_nothing() {
    let kind = |error: xsd_rs::Error| error.kind();
    let unknown = Context::partial();
    let entity = Value::from("a".parse::<NcName>().unwrap());
    for (datatype, literal) in [
        (Datatype::QName, "p:a"),
        (Datatype::Entity, "a"),
        (Datatype::Entities, "a a"),
        (Datatype::Date, "2002-10-10"),
    ] {
        let handle = SimpleType::from(datatype);
        assert_eq!(handle.validate(literal), handle.validate_in(literal, &unknown));
        assert_eq!(datatype.validate(literal), datatype.validate_in(literal, &unknown));
        let read = handle.parse_in(literal, &unknown).map_err(kind);
        assert_eq!(
            (handle.parse(literal).map_err(kind), datatype.parse(literal).map_err(kind)),
            (read.clone(), read.clone()),
            "{literal}"
        );
        assert_eq!(datatype.parse_in(literal, &unknown).map_err(kind), read);
        let typed = [
            handle.parse_typed(literal),
            handle.parse_typed_in(literal, &unknown),
            datatype.parse_typed(literal),
            datatype.parse_typed_in(literal, &unknown),
        ];
        assert!(
            typed.into_iter().all(|typed| typed.map_err(kind).map(TypedValue::into_value) == read),
            "{literal}"
        );
        let assessed = [handle.assess(literal), handle.assess_in(literal, &unknown)];
        assert!(
            assessed.into_iter().all(|assessed| assessed.map_err(kind).map(Assessment::into_value) == read),
            "{literal}"
        );
        assert_eq!(handle.canonicalize(literal), handle.canonicalize_in(literal, &unknown));
        assert_eq!(handle.is_canonical(literal), handle.is_canonical_in(literal, &unknown));
        assert_eq!(handle.normalize_white_space(" a "), handle.normalize_white_space_in(" a ", &unknown));
        assert_eq!(handle.contains(&entity), handle.contains_in(&entity, &unknown));
        assert_eq!(datatype.contains(&entity), datatype.contains_in(&entity, &unknown));
        assert_eq!(handle.canonical_text(&entity), handle.canonical_text_in(&entity, &unknown));
        let (typed, typed_in) = (TypedValue::new(&handle, entity.clone()), TypedValue::new_in(&handle, entity.clone(), &unknown));
        assert_eq!(typed.map_err(kind).err(), typed_in.map_err(kind).err());
    }
    // A context changes the answers of both forms with one.
    let declared = Context::new().unparsed_entity("a");
    assert!(Datatype::Entity.parse_in("a", &declared).is_ok() && SimpleType::from(Datatype::Entity).contains_in(&entity, &declared) == Ok(true));
}

#[test]
fn ctx_2_the_check_without_a_context_needs_no_binding() {
    let literal = Lexical::<QName>::new("p:a").unwrap();
    assert_eq!(literal.to_value().map_err(|error| error.kind()), Err(ErrorKind::NeedsContext));
    assert_eq!(literal.to_value_in(&Context::new()).map_err(|error| error.kind()), Err(ErrorKind::Undeclared));
    let bound = Context::partial().namespace("p", NAMESPACE);
    assert_eq!(literal.to_value_in(&bound), QName::new(NAMESPACE, "a"));
    assert!(Lexical::<Entity>::new("logo").is_ok());
}

#[test]
fn ctx_2_the_check_refuses_a_name_that_the_context_says_is_not_declared() {
    let declared = Context::new().namespace("p", NAMESPACE).unparsed_entity("a");
    let taken_away = Context::partial().namespace("p", "");
    for (datatype, literal, context, expected) in [
        (Datatype::QName, "p:a", &Context::partial(), None),
        (Datatype::QName, "p:a", &Context::new(), Some(None)),
        (Datatype::QName, "p:a", &declared, None),
        (Datatype::QName, "q:a", &declared, Some(None)),
        (Datatype::QName, "a", &Context::new(), None),
        (Datatype::QName, "p:a", &taken_away, Some(None)),
        (Datatype::QName, "q:a", &taken_away, None),
        (Datatype::Entity, "a", &Context::partial(), None),
        (Datatype::Entity, "a", &Context::new(), Some(None)),
        (Datatype::Entity, "a", &declared, None),
        (Datatype::Entities, "a b", &Context::partial(), None),
        (Datatype::Entities, "a b", &declared, Some(Some(2..3))),
        (Datatype::Entities, "a a", &declared, None),
        (Datatype::NcName, "a", &Context::new(), None),
    ] {
        let answers = [datatype.validate_in(literal, context), SimpleType::from(datatype).validate_in(literal, context)];
        for answer in answers {
            let answer = answer.map_err(|error| (error.kind(), error.item_range()));
            let expected = expected.clone().map_or(Ok(()), |item| Err((ErrorKind::Undeclared, item)));
            assert_eq!(answer, expected, "{literal:?} as {datatype} in {context:?}");
        }
        assert_eq!(datatype.validate(literal), Ok(()), "{literal:?} as {datatype}");
    }
    // A name of another form is refused in every context.
    for context in [Context::partial(), Context::new(), declared] {
        assert_eq!(Datatype::QName.validate_in("1a", &context).unwrap_err().kind(), ErrorKind::Lexical);
    }
}

#[test]
fn ctx_2_the_context_that_knows_nothing_refuses_no_name_of_the_right_form() {
    // No context can bind this prefix, and `parse` says so without one.
    assert_eq!(Datatype::QName.parse("xmlns:a").unwrap_err().kind(), ErrorKind::Undeclared);
    assert_eq!(Datatype::QName.validate("xmlns:a"), Ok(()));
    assert_eq!(Datatype::QName.validate_in("xmlns:a", &Context::partial()), Ok(()));
    assert_eq!(
        Datatype::QName.validate_in("xmlns:a", &Context::new()).unwrap_err().kind(),
        ErrorKind::Undeclared
    );
}

#[test]
fn ctx_3_what_is_not_added_is_unknown_or_not_declared() {
    let (unknown, nothing) = (Context::partial(), Context::new());
    for (context, expected) in [(&unknown, ErrorKind::NeedsContext), (&nothing, ErrorKind::Undeclared)] {
        assert_eq!(namespace("p:a", context), Err(expected));
        assert_eq!(entity("logo", context), Some(expected));
    }
    assert_eq!(namespace("a", &unknown), Err(ErrorKind::NeedsContext));
    assert_eq!(namespace("a", &nothing), Ok(None));
    assert_eq!(notation("a", &nothing), Some(ErrorKind::Undeclared));
    assert_eq!(notation("a", &unknown), Some(ErrorKind::NeedsContext));
}

#[test]
fn ctx_3_a_fact_changes_no_other_answer() {
    let gif = QName::new(NAMESPACE, "gif").unwrap();
    for (context, expected) in [(Context::partial(), ErrorKind::NeedsContext), (Context::new(), ErrorKind::Undeclared)] {
        let context = context.namespace("p", NAMESPACE).unparsed_entity("logo").notation(gif.clone());
        assert_eq!(namespace("p:a", &context), Ok(Some(NAMESPACE.to_owned())));
        assert_eq!(namespace("q:a", &context), Err(expected));
        assert_eq!((entity("logo", &context), entity("photo", &context)), (None, Some(expected)));
        assert_eq!((notation("p:gif", &context), notation("p:png", &context)), (None, Some(expected)));
    }
    assert_eq!(namespace("a", &Context::partial().namespace("p", NAMESPACE)), Err(ErrorKind::NeedsContext));
}

#[test]
fn ctx_3_the_empty_prefix_is_that_of_the_default_namespace() {
    for context in [Context::partial().namespace("", NAMESPACE), Context::new().default_namespace(NAMESPACE)] {
        assert_eq!(namespace("a", &context), Ok(Some(NAMESPACE.to_owned())));
    }
    assert_eq!(namespace("a", &Context::partial().default_namespace("")), Ok(None));
}

#[test]
fn ctx_3_the_last_binding_of_a_prefix_counts() {
    let context = Context::partial().namespace("p", "http://example.org/old").namespace("p", NAMESPACE);
    assert_eq!(namespace("p:a", &context), Ok(Some(NAMESPACE.to_owned())));
    // An empty name takes away the binding of a prefix as it does the default namespace. No document may write that by
    // section 5 of Namespaces in XML 1.0, so the meaning is a choice of this crate.
    for name in ["", "\u{0}"] {
        assert_eq!(namespace("p:a", &context.clone().namespace("p", name)), Err(ErrorKind::Undeclared), "{name:?}");
    }
    let useless = Context::new().namespace("p:", NAMESPACE).unparsed_entity("my logo");
    assert_eq!(namespace("p:a", &useless), Err(ErrorKind::Undeclared));
}

#[test]
fn ctx_7_a_context_borrows_its_texts() {
    let document = String::from("p http://example.org/ logo");
    let texts = document.split(' ').collect::<Vec<_>>();
    let parent = Context::new().namespace(texts[0], texts[1]);
    let child = parent.clone().unparsed_entity(texts[2]);
    let names = [&parent, &child].map(|context| xsd_rs::parse_in::<QName>("p:a", context).unwrap());
    let is_declared = [&parent, &child].map(|context| entity("logo", context).is_none());
    drop((parent, child));
    drop(document);
    assert_eq!(names, [QName::new(NAMESPACE, "a").unwrap(), QName::new(NAMESPACE, "a").unwrap()]);
    assert_eq!(is_declared, [false, true]);
}

#[test]
fn ctx_8_two_prefixes_have_the_same_meaning_in_every_context() {
    let xml = Ok(Some("http://www.w3.org/XML/1998/namespace".to_owned()));
    let rebound = Context::new().namespace("xml", NAMESPACE).namespace("xmlns", NAMESPACE);
    for context in [Context::partial(), Context::new(), rebound] {
        assert_eq!(namespace("xml:lang", &context), xml);
        assert_eq!(namespace("xmlns:a", &context), Err(ErrorKind::Undeclared));
    }
    assert_eq!(
        xsd_rs::parse::<QName>("xml:lang").map(|name| name.local_part().to_owned()),
        Ok("lang".to_owned())
    );
}

#[test]
fn err_4_a_missing_name_is_undeclared_or_needs_a_context() {
    let (unknown, nothing) = (Context::partial(), Context::new().unparsed_entity("logo"));
    let error = |context: &Context<'_>| xsd_rs::parse_in::<Entities>("logo photo", context).unwrap_err();
    let of = |context: &Context<'_>| {
        let error = error(context);
        (error.kind(), error.item_range(), error.simple_type().nearest_built_in())
    };
    assert_eq!(of(&unknown), (ErrorKind::NeedsContext, Some(0..4), Datatype::Entity));
    assert_eq!(of(&nothing), (ErrorKind::Undeclared, Some(5..10), Datatype::Entity));
    assert!(!error(&unknown).is_violation());
    assert!(error(&nothing).is_violation());
    let error = xsd_rs::parse_in::<QName>("p:a", &nothing).unwrap_err();
    assert_eq!((error.position(), error.simple_type().nearest_built_in()), (None, Datatype::QName));
    let declared = Entity::assume_declared("photo".parse::<NcName>().unwrap());
    assert_eq!(xsd_rs::parse_in::<Entity>("photo", &nothing.unparsed_entity("photo")), Ok(declared));
}
