//! Lists that a caller defines.

#[cfg(feature = "patterns")]
use crate::facet::{names, refusal, source};
use crate::{
    definition::{list_of, union_of},
    facet::{assert_refused_by, assert_valid, built},
};
use xsd_rs::{
    Datatype,
    SimpleType,
    Value,
    definition::DefinitionErrorKind,
    error::ErrorKind,
    facet::{FacetKind, Variety, WhiteSpace},
};

#[test]
fn lst_1_an_item_type_is_atomic_or_a_union_of_atomic_datatypes() {
    let atomic = Datatype::all()
        .into_iter()
        .filter(|datatype| datatype.primitive().is_some() && *datatype != Datatype::Notation);
    for datatype in atomic {
        assert_eq!(list_of(datatype).item_type(), Some(SimpleType::from(datatype)));
    }
    let nested = union_of([union_of([Datatype::Date, Datatype::Time]), union_of::<Datatype>([])]);
    assert_eq!(list_of(&nested).item_type(), Some(nested.clone()));

    let refused = |item_type: SimpleType, code| {
        let error = SimpleType::list_of(&item_type).unwrap_err();
        assert_eq!((error.kind(), error.code()), (DefinitionErrorKind::ItemType, Some(code)), "{item_type}");
        assert_eq!((error.facet(), error.index(), error.is_violation()), (None, None, true), "{item_type}");
    };
    let list = list_of(Datatype::Date);
    for item_type in [
        Datatype::AnySimpleType.into(),
        Datatype::AnyAtomicType.into(),
        Datatype::NmTokens.into(),
        list.clone(),
        built(list.restrict().length(1)),
        union_of([Datatype::Date.into(), list.clone()]),
        union_of([nested, union_of([list])]),
    ] {
        refused(item_type, "cos-st-restricts");
    }
    refused(Datatype::Notation.into(), "enumeration-required-notation");
}

#[cfg(feature = "patterns")]
#[test]
fn not_9_a_datatype_without_a_literal_is_no_part_of_another_one() {
    let context = names();
    let open = built(Datatype::Notation.restrict().pattern("p:.*"));
    for notation in [SimpleType::from(Datatype::Notation), open.clone()] {
        assert_eq!(notation.validate_in("p:gif", &context).unwrap_err().kind(), ErrorKind::NotationNotEnumerated);
        let error = SimpleType::list_of(&notation).unwrap_err();
        assert_eq!(
            (error.kind(), error.code()),
            (DefinitionErrorKind::ItemType, Some("enumeration-required-notation"))
        );
        let error = SimpleType::union_of([Datatype::Date.into(), notation]).unwrap_err();
        assert_eq!((error.kind(), error.index()), (DefinitionErrorKind::MemberType, Some(1)));
        assert_eq!(error.code(), Some("enumeration-required-notation"));
        assert!(error.to_string().starts_with("member type 2, "), "{error}");
    }
    let format = built(open.restrict_in(&context).enumeration(["p:gif"]));
    assert_eq!(list_of(&format).validate_in("p:gif p:gif", &context), Ok(()));
    assert_eq!(union_of([&format]).validate_in("p:gif", &context), Ok(()));
    // The pattern of the base type holds for the enumerated literal too.
    let error = refusal(open.restrict_in(&context.default_namespace("http://example.org/")).enumeration(["gif"]));
    assert_eq!(source(&error).facet(), Some(FacetKind::Pattern));
}

#[test]
fn lst_2_a_list_has_one_facet_and_a_restriction_keeps_its_item_type() {
    let list = list_of(Datatype::Decimal);
    assert_eq!(list.base_type(), Some(SimpleType::from(Datatype::AnySimpleType)));
    let facets = list.facets();
    assert_eq!(facets.white_space(), Some(WhiteSpace::Collapse));
    assert!(facets.is_fixed(FacetKind::WhiteSpace));
    assert_eq!((facets.length(), facets.min_length(), facets.max_length()), (None, None, None));
    assert!(facets.patterns().is_empty() && facets.enumeration().is_none());
    let pair = built(list.restrict().length(2));
    assert_eq!((pair.base_type(), pair.item_type()), (Some(list), Some(Datatype::Decimal.into())));
    assert_eq!((pair.variety(), pair.primitive()), (Some(Variety::List), None));
    let one = built(Datatype::NmTokens.restrict().max_length(1));
    assert_eq!(
        (one.base_type(), one.item_type()),
        (Some(Datatype::NmTokens.into()), Some(Datatype::NmToken.into()))
    );
}

#[test]
fn lst_3_a_list_behaves_as_the_built_in_ones_do() {
    // Rebuilt, a built-in list says the same about every text.
    for (datatype, item) in [
        (Datatype::NmTokens, Datatype::NmToken),
        (Datatype::IdRefs, Datatype::IdRef),
        (Datatype::Entities, Datatype::Entity),
    ] {
        let rebuilt = built(list_of(item).restrict().min_length(1));
        for text in ["", "a", "a b", " a", "a ", "a  b", "a\tb", "a:b", "a 1", "-"] {
            assert_eq!(rebuilt.validate(text).is_ok(), datatype.validate(text).is_ok(), "{text:?} as {datatype}");
        }
    }
    let mixed = list_of(union_of([Datatype::Integer, Datatype::Date]));
    let value = mixed.parse("1 2002-10-10").unwrap();
    let primitives = value.items().iter().filter_map(Value::primitive).map(Datatype::from).collect::<Vec<_>>();
    assert_eq!(primitives, [Datatype::Decimal, Datatype::Date]);
}

#[test]
fn list_1_a_value_is_any_number_of_items() {
    let days = list_of(Datatype::Date);
    for count in [0, 1, 2, 100] {
        let literal = vec!["2002-10-10"; count].join(" ");
        assert_eq!(days.parse(&literal).unwrap().items().len(), count);
    }
    let texts = list_of(Datatype::String);
    let two_words = Datatype::String.parse("a b").unwrap();
    assert_eq!(texts.contains(&two_words), Ok(false));
}

#[test]
fn list_2_a_literal_is_a_sequence_of_literals_of_the_item_type() {
    let numbers = list_of(Datatype::Decimal);
    assert_valid(&numbers, &["", "1", "8 10.5 12", "+1 -.5"]);
    let error = numbers.validate("8 ten 12").unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(2)));
    assert_eq!(*error.simple_type(), Datatype::Decimal);
}

#[cfg(feature = "patterns")]
#[test]
fn list_3_the_facets_of_a_list_are_about_the_whole_sequence() {
    let pair = built(list_of(Datatype::Byte).restrict().length(2).pattern("1 .*").enumeration(["1 2", "1 3"]));
    assert_valid(&pair, &["1 2", "1 3", "1 +2"]);
    assert_refused_by(&pair, FacetKind::Pattern, &["2 1", "+1 2", "1", ""]);
    assert_refused_by(&pair, FacetKind::Length, &["1 2 3"]);
    assert_refused_by(&pair, FacetKind::Enumeration, &["1 4"]);
    let error = pair.validate("1 128").unwrap_err();
    assert_eq!((error.kind(), error.position(), error.item_range()), (ErrorKind::Lexical, None, Some(2..5)));
}

#[test]
fn list_4_items_have_one_space_between_them_and_none_outside() {
    let numbers = list_of(Datatype::Integer);
    for text in [" 1", "1 ", "1  2", "1\t2", "1\n2", " ", "\r"] {
        assert_eq!(numbers.validate(text).unwrap_err().kind(), ErrorKind::Lexical, "{text:?}");
        assert_eq!(numbers.validate(&numbers.normalize_white_space(text)), Ok(()), "{text:?}");
    }
}

/// The value of a literal of a list of doubles.
fn doubles(literal: &str) -> Value {
    list_of(Datatype::Double).parse(literal).unwrap()
}

#[test]
fn list_7_two_lists_are_identical_item_by_item() {
    for (one, other, is_identical) in [
        ("NaN 1", "NaN 1.0", true),
        ("0 1", "-0 1", false),
        ("1 2", "2 1", false),
        ("1", "1 1", false),
        ("", "", true),
    ] {
        assert_eq!(doubles(one).identical(&doubles(other)), is_identical, "{one:?} and {other:?}");
    }
    let empty = list_of(Datatype::Date).parse("").unwrap();
    assert!(empty.identical(&doubles("")));
    let times = |literal| list_of(Datatype::Time).parse(literal).unwrap();
    assert!(!times("12:00:00Z").identical(&times("13:00:00+01:00")));
}

#[test]
fn list_8_two_lists_are_equal_item_by_item() {
    for (one, other, is_equal) in [("NaN 1", "NaN 1", false), ("0 1", "-0 1", true), ("1 2", "2 1", false), ("1", "1 1", false)] {
        assert_eq!(doubles(one) == doubles(other), is_equal, "{one:?} and {other:?}");
    }
    assert_eq!(list_of(Datatype::Date).parse("").unwrap(), doubles(""));
    let times = |literal| list_of(Datatype::Time).parse(literal).unwrap();
    assert_eq!(times("12:00:00Z 01:00:00"), times("13:00:00+01:00 01:00:00.0"));
    assert_ne!(list_of(Datatype::Decimal).parse("1 1").unwrap(), doubles("1 1"));
}

#[test]
fn list_10_the_canonical_text_is_that_of_the_items() {
    let days = list_of(Datatype::Date);
    assert_eq!(days.canonicalize("2002-10-10+00:00 2002-10-11").as_deref(), Ok("2002-10-10Z 2002-10-11"));
    let mixed = built(list_of(union_of([Datatype::Integer, Datatype::Double])).restrict().max_length(3));
    assert_eq!(mixed.canonicalize("007 1e2 INF").as_deref(), Ok("7 1.0E2 INF"));
    assert_eq!(days.canonicalize("").as_deref(), Ok(""));
}

#[test]
fn list_12_a_length_counts_items_and_an_enumeration_has_whole_lists() {
    let list = list_of(Datatype::Token);
    let most = built(list.restrict().max_length(2));
    assert_valid(&most, &["", "a-long-word another-long-word"]);
    assert_refused_by(&most, FacetKind::MaxLength, &["a b c"]);
    let pairs = built(list.restrict().enumeration(["a b", ""]));
    assert_valid(&pairs, &["a b", ""]);
    assert_refused_by(&pairs, FacetKind::Enumeration, &["a", "b", "b a"]);
}

#[test]
fn list_16_the_mapping_of_a_list_is_that_of_its_items() {
    let one_of = |member_types: [Datatype; 2]| list_of(union_of(member_types));
    let (number_first, text_first) = (one_of([Datatype::Integer, Datatype::Token]), one_of([Datatype::Token, Datatype::Integer]));
    // One literal has another value under each order of the member types.
    assert_ne!(number_first.parse("1 a").unwrap(), text_first.parse("1 a").unwrap());
    assert_eq!(number_first.parse("a b").unwrap(), text_first.parse("a b").unwrap());
}
