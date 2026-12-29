//! What a test sees as `$value` (XSD 1.1 Part 2 section 4.3.13.3, XDM representation).

use crate::{
    assertion::{answer, asserted, test},
    definition::{list_of, union_of},
    facet::{built, datatypes, names},
};
use std::iter;
use xsd_rs::{Context, Datatype, SimpleType, error::ErrorKind, facet::Variety};

/// Literals of the primitive datatypes, some of which are literals of the datatypes below them too.
const LITERALS: [&str; 16] = [
    "1",
    "-1",
    "a",
    "p:gif",
    "P1Y",
    "P1D",
    "2002-10-10T12:00:00Z",
    "12:00:00",
    "2002-10-10",
    "2002-10",
    "2002",
    "--10-10",
    "---10",
    "--10",
    "0F",
    "AQ==",
];

#[test]
fn ast_3_an_atomic_value_has_the_nearest_built_in_datatype() {
    let context = names().unparsed_entity("a");
    let is_atomic = |datatype: &Datatype| datatype.variety() == Some(Variety::Atomic);
    let mut asked = 0;
    for datatype in datatypes().filter(is_atomic) {
        let below = datatypes().filter(|lower| lower.base_type() == Some(datatype));
        let is_none_below = below.map(|lower| format!("not($value instance of {lower})"));
        let parts = iter::once(format!("$value instance of {datatype}")).chain(is_none_below).collect::<Vec<_>>();
        // Two steps between the assertion and the built-in datatype change nothing.
        let step = datatype.restrict_in(&context);
        let base = built(if datatype == Datatype::Notation { step.enumeration(["p:gif"]) } else { step });
        let base = base.named("http://example.org/", "base").unwrap();
        let simple_type = asserted(&base, &parts.join(" and "));
        let literals = LITERALS.iter().filter(|literal| base.parse_in(literal, &context).is_ok());
        let literals = literals.collect::<Vec<_>>();
        assert!(!literals.is_empty(), "no literal of {datatype}");
        for literal in literals {
            assert_eq!(simple_type.validate_in(literal, &context), Ok(()), "{literal:?} as {datatype}");
            let value = simple_type.parse_in(literal, &context).unwrap();
            assert_eq!(simple_type.contains_in(&value, &context), Ok(true), "{literal:?} as {datatype}");
        }
        asked += 1;
    }
    assert_eq!(asked, 44);
}

#[test]
fn ast_3_a_list_is_the_sequence_of_its_items() {
    let shorts = list_of(built(Datatype::Short.restrict().min_inclusive(0)));
    let (tokens, references) = (Datatype::NmTokens.into(), Datatype::IdRefs.into());
    for (base, expression, literal) in [
        (&shorts, "$value instance of xs:short+", "1 2 3"),
        (&shorts, "deep-equal($value, (1, 2, 3))", "1 2 3"),
        (&shorts, "$value[2] = 2 and count($value) = 3", "1 2 3"),
        (&shorts, "$value instance of xs:short", "1"),
        (&shorts, "empty($value)", ""),
        (&tokens, "$value instance of xs:NMTOKEN+ and not($value[1] instance of xs:Name)", "a b"),
        (&references, "$value[2] instance of xs:IDREF and $value[2] = 'b'", "a b"),
    ] {
        assert_eq!(answer(&asserted(base, expression), literal), Ok(true), "{expression}");
        let opposite = asserted(base, &format!("not({expression})"));
        assert_eq!(answer(&opposite, literal), Ok(false), "{expression}");
    }
}

#[test]
fn ast_3_a_union_has_the_value_of_its_active_basic_member() {
    let percentage = built(Datatype::UnsignedByte.restrict().max_inclusive(100));
    let inner = union_of([percentage, Datatype::Date.into()]);
    let union = union_of([inner, list_of(Datatype::Integer), Datatype::Token.into()]);
    for (literal, sequence_type) in [
        ("7", "xs:unsignedByte"),
        ("2002-10-10", "xs:date"),
        // A list of one item, because it is above 100.
        ("101", "xs:integer"),
        ("7 7", "xs:integer+"),
        ("7 a", "xs:token"),
    ] {
        let is_one = |other: &str| asserted(&union, &format!("$value instance of {other}"));
        assert_eq!(answer(&is_one(sequence_type), literal), Ok(true), "{literal:?}");
        let others = ["xs:unsignedByte", "xs:date", "xs:token"].into_iter().filter(|other| *other != sequence_type);
        for other in others {
            assert_eq!(answer(&is_one(other), literal), Ok(false), "{literal:?} as {other}");
        }
    }
    // Each item of a list has a member type of its own.
    let list = list_of(union_of([Datatype::Integer, Datatype::Token]));
    let mixed = asserted(list, "$value[1] instance of xs:integer and $value[2] instance of xs:token");
    assert_eq!([answer(&mixed, "1 a"), answer(&mixed, "a 1")], [Ok(true), Ok(false)]);
    // A union without member types has no active basic member, so not even this test lets a value pass.
    let nothing = asserted(union_of::<SimpleType>([]), "true()");
    assert_eq!(nothing.validate("a").unwrap_err().kind(), ErrorKind::Lexical);
    assert_eq!(nothing.contains(&Datatype::String.parse("a").unwrap()), Ok(false));
}

#[test]
fn ast_3_a_value_goes_without_its_spelling() {
    let price = asserted(Datatype::Decimal, "string($value) = '1.5'");
    assert_eq!([answer(&price, "+01.50"), answer(&price, "1.51")], [Ok(true), Ok(false)]);
    let words = asserted(Datatype::String, "$value = ' a '");
    assert_eq!([answer(&words, " a "), answer(&words, "a")], [Ok(true), Ok(false)]);
}

#[test]
fn val_13_a_text_has_the_member_type_that_reads_it_first() {
    let words = asserted(union_of([Datatype::Token, Datatype::String]), "not($value instance of xs:token)");
    let text = |text: &str| Datatype::String.parse(text).unwrap();
    // `xs:token` reads the text `a`, and only `xs:string` reads two spaces.
    assert_eq!([answer(&words, "a"), answer(&words, "a  b")], [Ok(false), Ok(true)]);
    assert_eq!([words.contains(&text("a")), words.contains(&text("a  b"))], [Ok(false), Ok(true)]);
    // `xs:integer` reads another value from `1`. No literal has the text `1`, which `xs:string` has as a value.
    let number_or_text = asserted(union_of([Datatype::Integer, Datatype::String]), "not($value instance of xs:integer)");
    assert_eq!(answer(&number_or_text, "1"), Ok(false));
    assert_eq!(number_or_text.contains(&text("1")), Ok(true));
    assert_eq!(number_or_text.contains(&Datatype::Integer.parse("1").unwrap()), Ok(false));
}

#[test]
fn val_13_an_open_member_type_leaves_open_what_an_assertion_sees_of_a_text() {
    let union = asserted(union_of([Datatype::Entity, Datatype::String]), "string-length($value) = 1");
    let text = Datatype::String.parse("a").unwrap();
    let contains = |context: &Context<'_>| union.contains_in(&text, context).map_err(|error| error.kind());
    assert_eq!(contains(&Context::partial()), Err(ErrorKind::NeedsContext));
    assert_eq!(contains(&Context::new()), Ok(true));
    assert_eq!(contains(&Context::new().unparsed_entity("a")), Ok(true));
}

#[test]
fn val_13_another_member_type_is_asked_for_a_value_with_several_literals() {
    let union = union_of([Datatype::YearMonthDuration, Datatype::Duration]);
    let span = asserted(&union, "not($value instance of xs:yearMonthDuration)");
    // The literal has one active basic member. The value is in the value space of the second member type too.
    assert_eq!(answer(&span, "P1Y"), Ok(false));
    let year = Datatype::Duration.parse("P1Y").unwrap();
    assert_eq!(span.contains(&year), Ok(true));
    assert_eq!(*union.assess("P1Y").unwrap().member_type(), Datatype::YearMonthDuration);
    // Of a list the first member type of each item is asked alone, so its refusal decides nothing.
    let list = asserted(list_of(union), "every $i in $value satisfies not($i instance of xs:yearMonthDuration)");
    let years = list_of(Datatype::Duration).parse("P1Y P2Y").unwrap();
    assert_eq!(list.contains(&years).map_err(|error| error.kind()), Err(ErrorKind::NoCanonicalForm));
    let days = list_of(Datatype::Duration).parse("P1D P2D").unwrap();
    assert_eq!(list.contains(&days), Ok(true));
}

#[test]
fn a_member_type_and_an_item_type_have_their_own_assertions() {
    let even = asserted(Datatype::Integer, "$value mod 2 = 0");
    let union = union_of([even.clone(), Datatype::Token.into()]);
    let member_type = |literal: &str| union.assess(literal).unwrap().member_type().clone();
    assert_eq!((member_type("4"), member_type("3")), (even.clone(), Datatype::Token.into()));
    let large = built(list_of(&even).restrict().assertion(test("sum($value) > 10")));
    let error = large.validate("4 5 6").unwrap_err();
    assert_eq!((error.simple_type(), error.item_range()), (&even, Some(2..3)));
    assert_eq!([answer(&large, "4 4"), answer(&large, "6 6")], [Ok(false), Ok(true)]);
}
