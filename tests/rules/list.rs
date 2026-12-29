//! `xs:NMTOKENS`, `xs:IDREFS` and `xs:ENTITIES`.

use crate::registry::assert_countless_without_order;
use roxmltree::Document;
use xsd_rs::{
    Context,
    Datatype,
    SimpleType,
    XsdType,
    error::ErrorKind,
    literal::Lexical,
    name::{Entities, Entity, IdRef, IdRefs, NmToken, NmTokens},
};

/// The three datatypes.
const LISTS: [Datatype; 3] = [Datatype::NmTokens, Datatype::IdRefs, Datatype::Entities];

/// The context in which `a`, `b` and `c` are unparsed entities.
fn declared() -> Context<'static> {
    ["a", "b", "c"].into_iter().fold(Context::new(), Context::unparsed_entity)
}

/// The value of a literal.
fn read<T: XsdType>(literal: &str) -> T {
    xsd_rs::parse_in(literal, &declared()).unwrap()
}

/// The place of the fault and the datatype that refuses, or `None` for a literal.
fn fault<T: XsdType>(text: &str) -> Option<(usize, Datatype)> {
    let error = Lexical::<T>::new(text).err()?;
    assert_eq!(error.kind(), ErrorKind::Lexical, "{text:?}");
    assert_eq!(xsd_rs::parse_in::<T>(text, &declared()).unwrap_err(), error);
    error.position().map(|position| (position, error.simple_type().nearest_built_in()))
}

/// Asserts what the three datatypes have in common, given the datatype of the items.
fn assert_lists<T: XsdType + PartialEq>(item: Datatype) {
    let list = T::DATATYPE;
    for literal in ["a", "a b", "a b a c", "b b"] {
        assert_eq!(fault::<T>(literal), None, "{literal:?} as {list}");
        assert_eq!(read::<T>(literal).to_string(), literal);
    }
    for (text, position, refused) in [
        ("", 0, list),
        (" ", 0, list),
        (" a", 0, list),
        ("a ", 2, list),
        ("a  b", 2, list),
        ("a\tb", 1, list),
        ("a b\nc", 3, list),
        ("a \rb", 2, list),
        ("a \u{a0}", 2, item),
        ("a b,c", 3, item),
    ] {
        assert_eq!(fault::<T>(text), Some((position, refused)), "{text:?} as {list}");
    }
    for literal in [" a\t b\n", "a  b", "\r\na\u{20}b"] {
        assert_eq!(read::<T>(&list.normalize_white_space(literal)), read::<T>("a b"));
    }
    let literals = ["a", "b", "a b", "b a", "a a", "a b a"];
    for first in literals {
        for second in literals {
            let (value, other) = (read::<T>(first), read::<T>(second));
            let is_same = first == second;
            assert_eq!((value == other, value.identical(&other)), (is_same, is_same), "{first:?} and {second:?}");
        }
    }
}

#[test]
fn list_1_the_three_lists_are_items_with_a_single_space_between_them() {
    assert_lists::<NmTokens>(Datatype::NmToken);
    assert_lists::<IdRefs>(Datatype::IdRef);
    assert_lists::<Entities>(Datatype::Entity);
}

#[test]
fn an_item_is_a_literal_of_the_item_type() {
    assert_eq!(read::<NmTokens>("1 2 3").iter().map(NmToken::as_str).collect::<Vec<_>>(), ["1", "2", "3"]);
    assert_eq!(fault::<IdRefs>("a:b c"), Some((1, Datatype::IdRef)));
    assert_eq!(fault::<IdRefs>("c 1"), Some((2, Datatype::IdRef)));
    assert_eq!(fault::<Entities>("a b -"), Some((4, Datatype::Entity)));
    assert_eq!(fault::<NmTokens>("a:b -"), None);
}

#[test]
fn list_6_the_three_lists_have_an_item_at_least() {
    for (list, item) in LISTS.into_iter().zip([Datatype::NmToken, Datatype::IdRef, Datatype::Entity]) {
        assert_eq!(list.item_type(), Some(item));
    }
    let lengths = [fault::<NmTokens>(""), fault::<IdRefs>(""), fault::<Entities>("")];
    assert_eq!(lengths, LISTS.map(|list| Some((0, list))));
    let refused = [
        NmTokens::try_from(Vec::<NmToken>::new()).unwrap_err(),
        IdRefs::try_from(Vec::<IdRef>::new()).unwrap_err(),
        Entities::try_from(Vec::<Entity>::new()).unwrap_err(),
    ];
    assert_eq!(refused.each_ref().map(xsd_rs::Error::kind), [ErrorKind::ValueSpace; 3]);
    assert_eq!(refused.map(|error| error.simple_type().nearest_built_in()), LISTS);
    let one = NmTokens::try_from(vec!["a".parse::<NmToken>().unwrap()]).unwrap();
    assert_eq!((one.len(), one), (1, read("a")));
}

/// XSD 1.1 Part 2 section 3.4.5 derives `NMTOKENS` from an anonymous list of `NMTOKEN` without `minLength`, and sections
/// 3.4.10 and 3.4.12 do the same for the other two. So this list may be empty.
#[test]
fn the_anonymous_list_below_each_of_the_three_may_be_empty_and_checks_its_items() {
    for datatype in LISTS {
        let list = SimpleType::from(datatype).base_type().unwrap();
        assert_eq!((datatype.validate("").is_ok(), list.validate("")), (false, Ok(())), "{datatype}");
        assert_eq!(list.validate("a b"), Ok(()), "{datatype}");
        let error = list.validate("a ,").unwrap_err();
        assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(2)), "{datatype}");
    }
}

#[test]
fn list_11_the_three_lists_are_countless_and_without_an_order() {
    LISTS.into_iter().for_each(assert_countless_without_order);
}

/// A width counts the whole text and not each item. A precision has no effect, because a part of the text is another list.
#[test]
fn a_width_applies_to_the_text_of_a_list() {
    let names = read::<NmTokens>("a b");
    assert_eq!(format!("{names:>5}|{names:<5}|{names:*^5}|{names:1}|{names:.2}"), "  a b|a b  |*a b*|a b|a b");
}

/// Asserts that a text is refused by its grammar, at the same place whatever the context knows.
fn assert_refused_everywhere<T: XsdType>(text: &str, position: usize) {
    let error = Lexical::<T>::new(text).unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(position)), "{text:?}");
    assert!(error.is_violation());
    let unknown = Context::partial().unparsed_entity("logo");
    let nothing = Context::new().unparsed_entity("logo");
    for context in [Context::partial(), Context::new(), unknown, nothing] {
        assert_eq!(xsd_rs::parse_in::<T>(text, &context).as_ref(), Err(&error), "{text:?} in {context:?}");
    }
}

#[test]
fn a_fault_behind_an_item_without_a_declaration_is_told_first() {
    for (text, position) in [("logo 1a", 5), ("logo  photo", 5), ("logo photo ", 11), ("photo logo -", 11)] {
        assert_refused_everywhere::<Entities>(text, position);
        assert_refused_everywhere::<IdRefs>(text, position);
    }
    for (text, position) in [("logo a,b", 6), ("logo  photo", 5), ("logo photo ", 11)] {
        assert_refused_everywhere::<NmTokens>(text, position);
    }
}

/// Whether the referents exist is a question to the document, and the crate is not told where a literal stands. What can
/// go wrong here is that a list asks the context for its names.
#[test]
fn list_14_a_reference_may_lead_nowhere_and_stand_in_an_element() {
    let document = Document::parse(r#"<list><item id="a"/><see items="a z"/><see>a z</see></list>"#).unwrap();
    let attribute = document.descendants().find_map(|node| node.attribute("items")).unwrap();
    let content = document.descendants().find_map(|node| node.text()).unwrap();
    for literal in [attribute, content] {
        assert_eq!(xsd_rs::parse::<IdRefs>(literal).unwrap()[..], ["a", "z"]);
        assert_eq!(xsd_rs::parse_in::<IdRefs>(literal, &Context::new()).unwrap().len(), 2);
        assert_eq!(xsd_rs::parse::<NmTokens>(literal).unwrap().len(), 2);
    }
}

#[test]
fn list_15_every_item_of_entities_is_declared() {
    assert_eq!(read::<Entities>("a b c").len(), 3);
    let refusal = |literal: &str, context: &Context<'_>| {
        let error = xsd_rs::parse_in::<Entities>(literal, context).unwrap_err();
        assert_eq!(*error.simple_type(), Datatype::Entity);
        assert_eq!(error.position(), None, "{literal:?}");
        (error.kind(), error.item_range())
    };
    assert_eq!(refusal("a z", &declared()), (ErrorKind::Undeclared, Some(2..3)));
    assert_eq!(refusal("z a", &declared()), (ErrorKind::Undeclared, Some(0..1)));
    let some = Context::partial().unparsed_entity("a");
    assert_eq!(refusal("a a b", &some), (ErrorKind::NeedsContext, Some(4..5)));
    assert_eq!(xsd_rs::parse::<Entities>("a").unwrap_err().kind(), ErrorKind::NeedsContext);
}
