//! `xs:language`, `xs:NMTOKEN`, `xs:Name` and the datatypes derived from it.

use crate::{literals::fault, registry::assert_countless_without_order, text_type::assert_identity};
use roxmltree::Document;
use std::borrow::Cow;
use xsd_rs::{
    Context,
    Datatype,
    XsdType,
    error::ErrorKind,
    name::{Entity, Id, IdRef, Name, NcName, NmToken},
    text::Language,
};

/// Asserts which texts are literals of `T`, and at which byte each other text is refused.
fn assert_literals<T: XsdType>(literals: &[&str], refused: &[(&str, usize)]) {
    for literal in literals {
        assert_eq!(fault::<T>(literal), None, "{literal:?} as {}", T::DATATYPE);
    }
    for (text, position) in refused {
        assert_eq!(fault::<T>(text), Some(*position), "{text:?} as {}", T::DATATYPE);
    }
}

/// Texts that a datatype of names without a colon refuses, each with the place of the fault.
const NO_NC_NAMES: [(&str, usize); 10] = [
    ("", 0),
    ("a:b", 1),
    (":a", 0),
    ("1a", 0),
    ("-a", 0),
    (".a", 0),
    ("a b", 1),
    ("a ", 1),
    ("\u{e9}\u{d7}", 2),
    ("a\u{0}", 1),
];

/// Asserts that `T` has the literals of `xs:NCName` and derives from it, and that each of them is a value.
fn assert_nc_names<T: XsdType + From<NcName> + Into<NcName> + PartialEq<str>>() {
    assert_eq!(T::DATATYPE.base_type(), Some(Datatype::NcName));
    let literals = ["a", "_a", "a-b.c1", "\u{e9}\u{b7}", "\u{10000}"];
    assert_literals::<T>(&literals, &NO_NC_NAMES);
    for literal in literals {
        let name = xsd_rs::parse::<NcName>(literal).unwrap();
        let value = T::from(name.clone());
        assert!(value == *literal, "{value} and {literal}");
        let back: NcName = value.into();
        assert_eq!(back, name);
    }
}

#[test]
fn lang_1_a_tag_is_parts_of_up_to_eight_letters_or_digits() {
    assert_eq!(Datatype::Language.base_type(), Some(Datatype::Token));
    assert_literals::<Language>(
        &["en", "en-US", "x-klingon", "MN", "i-navajo", "zh-Hant-TW", "abcdefgh-12345678", "a-1-b-2"],
        &[
            ("abcdefghi", 8),
            ("abcdefgh1", 8),
            ("en-", 3),
            ("-en", 0),
            ("en--US", 3),
            ("1en", 0),
            ("en_US", 2),
            ("en-abcdefghi", 11),
            ("\u{e9}", 0),
            ("en-U\u{301}", 4),
            ("e1", 1),
            (" en", 0),
            ("en ", 2),
        ],
    );
    let accepted = |start: &str| {
        let is_accepted = |character: &char| fault::<Language>(&format!("{start}{character}")).is_none();
        ('\0'..=char::MAX).filter(is_accepted).collect::<String>()
    };
    let letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    assert_eq!([accepted(""), accepted("a")], [letters, letters]);
    assert_eq!(accepted("a-"), format!("0123456789{letters}"));
}

#[test]
fn lang_2_a_tag_that_is_not_registered_is_a_literal() {
    // BCP 47 has no language of one letter, no variant and no singleton twice in a tag, and no singleton at its end.
    assert_literals::<Language>(&["q", "qqqqqqqq", "en-x", "de-1996-1996", "en-a-bbb-a-ccc", "xx-YY-zz-1"], &[]);
}

#[test]
fn lang_3_the_case_of_a_letter_counts() {
    let [upper, lower] = ["MN", "mn"].map(|literal| xsd_rs::parse::<Language>(literal).unwrap());
    assert!(upper != lower && !upper.identical(&lower));
    assert_eq!((upper.to_string(), lower.to_string()), ("MN".to_owned(), "mn".to_owned()));
}

#[test]
fn lang_4_no_language_is_empty() {
    assert_eq!(fault::<Language>(""), Some(0));
    let error = Language::try_from("").unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::ValueSpace, Some(0)));
}

#[test]
fn nmt_1_a_name_token_is_one_character_of_a_name_or_more() {
    assert_eq!(Datatype::NmToken.base_type(), Some(Datatype::Token));
    assert_literals::<NmToken>(
        &["a", "1a", "-a", ".", "a:b", ":", "\u{b7}", "\u{300}"],
        &[("", 0), ("a b", 1), ("a,b", 1), (" a", 0), ("\u{e9}\u{f7}", 2)],
    );
}

#[test]
fn name_1_a_name_starts_with_a_letter_a_colon_or_an_underscore() {
    assert_eq!(Datatype::Name.base_type(), Some(Datatype::Token));
    assert_literals::<Name>(
        &["a", "_a", ":a", "a:b:c", "\u{e9}", "a:", "a.-1\u{b7}"],
        &[("", 0), ("1a", 0), ("-a", 0), (".a", 0), ("a b", 1), ("\u{b7}a", 0), ("a\u{2030}", 1)],
    );
}

#[test]
fn ncn_1_a_name_without_a_colon_is_an_nc_name() {
    assert_eq!(Datatype::NcName.base_type(), Some(Datatype::Name));
    assert_literals::<NcName>(&["a", "_a", "a-b.c1", "\u{e9}\u{b7}"], &NO_NC_NAMES);
    for text in ["a", "a:b", ":", "a:", "_.", "1"] {
        let is_name = fault::<Name>(text).is_none();
        assert_eq!(fault::<NcName>(text).is_none(), is_name && !text.contains(':'), "{text:?}");
    }
}

#[test]
fn id_1_every_nc_name_is_an_id() {
    assert_nc_names::<Id>();
}

/// The crate reads one literal at a time and has no place for this constraint of a document. The test documents that both
/// values exist beside each other.
#[test]
fn id_2_two_elements_may_have_one_id() {
    let document = Document::parse(r#"<list><item id="a"/><item id="a"/></list>"#).unwrap();
    let ids = document.descendants().filter_map(|node| node.attribute("id")).map(xsd_rs::parse::<Id>);
    let ids = ids.collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(ids, ["a", "a"]);
}

#[test]
fn idref_1_every_nc_name_is_an_idref() {
    assert_nc_names::<IdRef>();
}

#[test]
fn idref_2_a_reference_may_lead_nowhere() {
    let document = Document::parse(r#"<list><item id="a"/><see item="b"/></list>"#).unwrap();
    let reference = document.descendants().find_map(|node| node.attribute("item")).unwrap();
    for context in [Context::partial(), Context::new()] {
        assert_eq!(xsd_rs::parse_in::<IdRef>(reference, &context).unwrap(), "b");
    }
}

#[test]
fn ent_1_the_literals_of_entity_are_those_of_nc_name() {
    assert_eq!(Datatype::Entity.base_type(), Some(Datatype::NcName));
    assert_literals::<Entity>(&["a", "_a", "a-b.c1", "\u{e9}\u{b7}", "\u{10000}"], &NO_NC_NAMES);
}

#[test]
fn ent_2_an_entity_is_a_value_where_its_name_is_declared() {
    let logo = Context::new().unparsed_entity("logo");
    assert_eq!(xsd_rs::parse_in::<Entity>("logo", &logo).unwrap(), "logo");
    let kind = |literal, context: &Context<'_>| xsd_rs::parse_in::<Entity>(literal, context).unwrap_err().kind();
    for (literal, context, expected) in [
        ("logo", Context::new(), ErrorKind::Undeclared),
        ("logo", Context::partial(), ErrorKind::NeedsContext),
        ("Logo", logo.clone(), ErrorKind::Undeclared),
        ("photo", logo, ErrorKind::Undeclared),
        ("1a", Context::partial().unparsed_entity("1a"), ErrorKind::Lexical),
    ] {
        assert_eq!(kind(literal, &context), expected, "{literal} in {context:?}");
        let refusal = Datatype::Entity.validate_in(literal, &context).err().map(|error| error.kind());
        assert_eq!(
            refusal,
            Some(expected).filter(|kind| *kind != ErrorKind::NeedsContext),
            "{literal} in {context:?}"
        );
    }
    assert_eq!(xsd_rs::parse::<Entity>("logo").unwrap_err().kind(), ErrorKind::NeedsContext);
    assert_eq!(Datatype::Entity.parse("logo").unwrap_err().kind(), ErrorKind::NeedsContext);
    // Without a context the lexical space alone decides.
    assert_eq!(Datatype::Entity.validate("logo"), Ok(()));
    assert_eq!(Datatype::Entity.validate("1a").unwrap_err().kind(), ErrorKind::Lexical);
}

#[test]
fn ent_3_the_name_of_an_entity_is_its_canonical_representation_in_every_context() {
    for (datatype, literal) in [(Datatype::Entity, "logo"), (Datatype::Entities, "logo photo")] {
        assert!(matches!(datatype.canonicalize(literal), Ok(Cow::Borrowed(text)) if text == literal));
        let value = Datatype::NmTokens.parse(literal).unwrap();
        assert_eq!(datatype.canonical_text(&value).as_deref(), Ok(literal));
    }
    for (datatype, text, position) in [(Datatype::Entity, "lo go", 2), (Datatype::Entities, "logo 1a", 5)] {
        let error = datatype.canonicalize(text).unwrap_err();
        assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(position)), "{text:?}");
    }
}

#[test]
fn ent_4_a_caller_can_take_a_declaration_on_trust() {
    let name = xsd_rs::parse::<NcName>("logo").unwrap();
    let assumed = Entity::assume_declared(name);
    let declared = xsd_rs::parse_in::<Entity>("logo", &Context::new().unparsed_entity("logo")).unwrap();
    assert!(assumed == declared && assumed.identical(&declared));
}

#[test]
fn names_1_the_characters_are_those_of_the_fifth_edition() {
    // `Letter` in appendix B of XML 1.0 (Fourth Edition) has none of these.
    for character in [
        '\u{132}',
        '\u{13f}',
        '\u{1c4}',
        '\u{220}',
        '\u{1200}',
        '\u{2c00}',
        '\u{a000}',
        '\u{10000}',
        '\u{effff}',
    ] {
        let text = character.to_string();
        let faults = [fault::<Name>(&text), fault::<NcName>(&text), fault::<NmToken>(&text)];
        assert_eq!(faults, [None; 3], "U+{:04X}", u32::from(character));
    }
    for text in ["\u{d7}", "\u{f0000}"] {
        let faults = [fault::<Name>(text), fault::<NcName>(text), fault::<NmToken>(text)];
        assert_eq!(faults, [Some(0); 3], "{text:?}");
    }
}

/// Asserts that a value of `T` is its literal, and that the datatype has the fundamental facets of `xs:string`.
fn assert_as_string<T: XsdType>(literals: &[&str]) {
    assert_identity::<T>(literals);
    assert_countless_without_order(T::DATATYPE);
}

#[test]
fn names_2_the_seven_datatypes_have_the_mappings_and_relations_of_string() {
    assert_as_string::<Language>(&["en", "EN", "en-GB", "en-gb"]);
    // The two letters with an accent look alike and differ in their characters.
    let names = ["a", "A", "a-b", "\u{e9}", "e\u{301}"];
    assert_as_string::<NmToken>(&names);
    assert_as_string::<Name>(&names);
    assert_as_string::<NcName>(&names);
    assert_as_string::<Id>(&names);
    assert_as_string::<IdRef>(&names);
    assert_as_string::<Entity>(&names);
}

/// Asserts that a value is the same whether its literal is the content of an element or an attribute.
fn assert_read_anywhere<T: XsdType>() {
    let document = Document::parse(r#"<item name="logo"><name>logo</name></item>"#).unwrap();
    let logo = Context::new().unparsed_entity("logo");
    let attribute = document.root_element().attribute("name").unwrap();
    let content = document.root_element().first_element_child().and_then(|element| element.text()).unwrap();
    let [first, second] = [attribute, content].map(|literal| xsd_rs::parse_in::<T>(literal, &logo));
    assert!(first.is_ok() && first == second, "{first:?} and {second:?}");
}

/// The advice to use the datatypes for attributes alone is for schemas. The crate is not told where a literal stands, and
/// the test documents that it reads both.
#[test]
fn names_3_a_value_is_no_less_one_in_an_element() {
    assert_read_anywhere::<NmToken>();
    assert_read_anywhere::<Id>();
    assert_read_anywhere::<IdRef>();
    assert_read_anywhere::<Entity>();
}
