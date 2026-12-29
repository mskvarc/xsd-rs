//! The reason of a refusal by a definition, as a sentence for a user.

use crate::{
    definition::{list_of, union_of},
    facet::built,
};
use xsd_rs::{Datatype, SimpleType};

/// What a refusal says about whitespace around the literal.
const AROUND: &str = "the literal has whitespace around it, and none is allowed there";

/// The reason of the refusal of a literal.
fn reason(simple_type: &SimpleType, literal: &str) -> String {
    simple_type.validate(literal).unwrap_err().reason().to_string()
}

#[test]
fn err_10_the_unit_of_a_length_is_that_of_the_datatype() {
    for (restriction, literal, unit) in [
        (Datatype::AnyUri.restrict(), "a", "characters"),
        (Datatype::HexBinary.restrict(), "00", "octets"),
        (Datatype::Base64Binary.restrict(), "AQ==", "octets"),
        (Datatype::NmTokens.restrict(), "a", "items"),
        (list_of(Datatype::Integer).restrict(), "1", "items"),
    ] {
        let expected = format!("the number of {unit} has to be 2");
        assert_eq!(reason(&built(restriction.length(2)), literal), expected);
    }
}

#[test]
fn err_10_the_reason_of_an_enumeration_shows_the_values() {
    let sizes = |values: &[&str]| built(Datatype::Token.restrict().enumeration(values.iter().copied()));
    assert_eq!(reason(&sizes(&[]), "XL"), "no value is allowed");
    assert_eq!(reason(&sizes(&["unknown"]), "XL"), "the value is not `unknown`");
    assert_eq!(reason(&sizes(&["S", "M", "L"]), "XL"), "the value is none of `S`, `M` and `L`");
    let long = "a".repeat(101);
    assert_eq!(reason(&sizes(&[&long]), "XL"), format!("the value is not `{}`…", "a".repeat(100)));
    assert_eq!(reason(&sizes(&[&long, "S"]), "XL"), "the value is none of the 2 values allowed");
    let numbers = built(Datatype::Integer.restrict().enumeration(1..=250));
    assert_eq!(reason(&numbers, "0"), "the value is none of the 250 values allowed");
}

#[test]
fn err_10_the_reason_of_a_pattern_tells_alternatives_from_steps() {
    // Two patterns of one step are alternatives, and those of two steps hold together.
    let code = built(Datatype::Token.restrict().pattern("[A-Z]{3}").pattern("[0-9]{3}"));
    assert_eq!(reason(&code, "x"), "the literal does not match the pattern `[A-Z]{3}|[0-9]{3}`");
    let word = built(Datatype::NmToken.restrict().pattern("[a-z]*"));
    assert_eq!(reason(&word, "A"), "the literal does not match the pattern `[a-z]*`");
    let short = built(word.restrict().pattern(".{3}"));
    for (literal, pattern) in [("ABC", "[a-z]*"), ("AB", "[a-z]*"), ("ab", ".{3}")] {
        assert_eq!(reason(&short, literal), format!("the literal does not match the pattern `{pattern}`"));
    }
    let long = "b".repeat(101);
    let steps = built(word.restrict().pattern(&long));
    assert_eq!(reason(&steps, "ab"), format!("the literal does not match the pattern `{}`…", "b".repeat(100)));
}

#[test]
fn err_10_the_reason_of_several_assertions_names_the_one_that_refuses() {
    let steps = built(Datatype::Integer.restrict().assertion("$value > 0").assertion("1 idiv ($value - 5) < 9"));
    assert_eq!(reason(&steps, "0"), "the value does not pass the test `$value > 0`");
    assert_eq!(reason(&steps, "5"), "the test `1 idiv ($value - 5) < 9` ends with the error FOAR0001");
    let lines = built(Datatype::Integer.restrict().assertion("$value > 0\n  and $value < 9"));
    assert_eq!(reason(&lines, "9"), r"the value does not pass the test `$value > 0\n  and $value < 9`");
}

#[test]
fn err_10_whitespace_around_a_literal_is_the_reason() {
    for (datatype, literals) in [
        (Datatype::Boolean, [" true", "true\n"]),
        (Datatype::Decimal, ["\t1.5", "1.5 "]),
        (Datatype::Integer, [" 42", "42 \r\n"]),
        (Datatype::Byte, [" 42", "42 "]),
        (Datatype::Double, [" 1E3", "INF "]),
        (Datatype::Date, [" 2002-10-10", "2002-10-10 "]),
        (Datatype::DateTimeStamp, [" 2002-10-10T12:00:00Z", "2002-10-10T12:00:00Z "]),
        (Datatype::GDay, [" ---31", "---31 "]),
        (Datatype::Duration, [" P1Y", "P1Y "]),
        (Datatype::HexBinary, [" 00", "00 "]),
        (Datatype::Base64Binary, [" AQID", "AQID "]),
        (Datatype::Base64Binary, ["\nAQ==", "AQ==  "]),
        (Datatype::Language, [" en", "en-US "]),
        (Datatype::Name, [" a:b", "a:b "]),
        (Datatype::NcName, [" a", "a "]),
        (Datatype::NmToken, [" 1", "1 "]),
        (Datatype::QName, [" a:b", "a:b "]),
        (Datatype::NmTokens, [" a b", "a b "]),
    ] {
        let definition = built(datatype.restrict().pattern("x"));
        for literal in literals {
            assert_eq!(datatype.validate(&datatype.normalize_white_space(literal)), Ok(()), "{datatype}");
            for simple_type in [&SimpleType::from(datatype), &definition] {
                assert_eq!(reason(simple_type, literal), AROUND, "{literal:?} as {simple_type}");
            }
        }
    }
    // Whitespace inside a literal stays with the grammar, and so does another kind of space.
    for (datatype, literal) in [
        (Datatype::DateTime, "2002-10-10 12:00:00"),
        (Datatype::Integer, "10 000"),
        (Datatype::Integer, "42\u{a0}"),
        (Datatype::QName, "a: b"),
        (Datatype::NmTokens, "a  b"),
        (Datatype::NmTokens, ""),
    ] {
        assert_ne!(reason(&datatype.into(), literal), AROUND, "{literal:?} as {datatype}");
    }
}

#[test]
fn err_10_whitespace_between_two_items_is_not_around_the_literal() {
    let numbers = union_of([list_of(Datatype::Integer)]);
    assert_eq!(reason(&numbers, " 1 2"), AROUND);
    assert_eq!(reason(&numbers, "1  2"), "no member type of the union accepts the literal");
}

#[test]
fn err_10_a_union_names_whitespace_that_keeps_a_literal_from_a_member_type() {
    let unknown = built(Datatype::Token.restrict().enumeration(["unknown"]));
    let size = union_of([SimpleType::from(Datatype::Integer), unknown]);
    let nested = union_of([size.clone(), Datatype::Boolean.into()]);
    let restricted = built(nested.restrict().pattern(".*"));
    let refused = "no member type of the union accepts the literal";
    for union in [&size, &nested, &restricted] {
        for literal in [" 42", "42\n", " unknown "] {
            assert_eq!(reason(union, literal), AROUND, "{literal:?} as {union}");
            assert_ne!(union.normalize_white_space(literal), literal);
            assert_eq!(union.assess(literal).unwrap_err(), union.validate(literal).unwrap_err());
        }
        for literal in ["x", " x", "4 2", ""] {
            assert_eq!(reason(union, literal), refused, "{literal:?} as {union}");
        }
    }
    // A text keeps its whitespace, so no normalization brings the literal to this member type.
    let text = built(Datatype::String.restrict().enumeration(["a"]));
    assert_eq!(reason(&union_of([text, Datatype::Integer.into()]), " a"), refused);
}
