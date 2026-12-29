//! `length`, `minLength` and `maxLength`.

use crate::facet::{assert_breaks, assert_refused_by, assert_valid, built, names, refusal};
use xsd_rs::{
    Datatype,
    SimpleType,
    definition::DefinitionErrorKind::{FacetConflict, FacetTooWide},
    facet::FacetKind,
};

/// The restriction of a datatype to one length.
fn of_length(base_type: impl Into<SimpleType>, length: u64) -> SimpleType {
    built(base_type.into().restrict().length(length))
}

#[test]
fn len_1_the_unit_is_the_character_the_octet_or_the_item() {
    for datatype in [Datatype::String, Datatype::Token, Datatype::AnyUri] {
        let three = of_length(datatype, 3);
        assert_valid(&three, &["abc", "é€\u{1F600}", "e\u{301}e"]);
        assert_refused_by(&three, FacetKind::Length, &["", "ab", "é€", "abcd", "\u{1F600}"]);
    }
    let three = of_length(Datatype::HexBinary, 3);
    assert_valid(&three, &["0FB700"]);
    assert_refused_by(&three, FacetKind::Length, &["", "0FB7", "0FB70000"]);
    let three = of_length(Datatype::Base64Binary, 3);
    assert_valid(&three, &["D7cA", "D 7 c A"]);
    assert_refused_by(&three, FacetKind::Length, &["", "D7c=", "D7cAAA=="]);
    for list in [SimpleType::from(Datatype::NmTokens), SimpleType::list_of(Datatype::Double).unwrap()] {
        let three = of_length(list, 3);
        assert_valid(&three, &["1 22 333"]);
        assert_refused_by(&three, FacetKind::Length, &["1", "1 22", "1 22 333 4444"]);
    }
    let most = of_length(Datatype::String, u64::MAX);
    assert_eq!(most.facets().length(), Some(u64::MAX));
    assert_refused_by(&most, FacetKind::Length, &["", "a"]);
}

#[test]
fn len_2_a_length_equals_that_of_the_facet() {
    assert_valid(&of_length(Datatype::String, 0), &[""]);
    assert_valid(&of_length(Datatype::HexBinary, 0), &[""]);
    let empty = of_length(SimpleType::list_of(Datatype::Integer).unwrap(), 0);
    assert_valid(&empty, &[""]);
    assert_refused_by(&empty, FacetKind::Length, &["1"]);
}

#[test]
fn len_3_a_length_is_between_the_two_others() {
    let name = built(Datatype::NcName.restrict().min_length(2).max_length(4));
    assert_eq!((name.facets().min_length(), name.facets().max_length()), (Some(2), Some(4)));
    assert_valid(&name, &["ab", "abc", "abcd"]);
    assert_refused_by(&name, FacetKind::MinLength, &["a"]);
    assert_refused_by(&name, FacetKind::MaxLength, &["abcde"]);
    let digest = built(Datatype::HexBinary.restrict().min_length(1).max_length(2));
    assert_valid(&digest, &["00", "0011"]);
    assert_refused_by(&digest, FacetKind::MinLength, &[""]);
    assert_refused_by(&digest, FacetKind::MaxLength, &["001122"]);
    let list = built(SimpleType::list_of(Datatype::Date).unwrap().restrict().max_length(1));
    assert_valid(&list, &["", "2002-10-10"]);
    assert_refused_by(&list, FacetKind::MaxLength, &["2002-10-10 2002-10-11"]);
}

#[test]
fn len_4_every_name_has_the_right_length() {
    let context = names();
    let name = built(Datatype::QName.restrict().length(1).fix(FacetKind::Length));
    for literal in ["p:gif", "a", "p:a-long-name"] {
        assert_eq!(name.validate(literal), Ok(()));
        assert!(name.parse_in(literal, &context).is_ok());
    }
    let format = built(Datatype::Notation.restrict_in(&context).enumeration(["p:gif"]).min_length(90).max_length(91));
    assert_eq!(format.validate_in("p:gif", &context), Ok(()));
    let short = built(Datatype::QName.restrict_in(&context).enumeration(["p:gif"]).max_length(0));
    assert_eq!(short.validate_in("p:gif", &context), Ok(()));
}

#[test]
fn str_7_the_unit_of_a_text_is_one_code_point() {
    let one = |datatype: Datatype| of_length(datatype, 1);
    for datatype in [Datatype::String, Datatype::NormalizedString, Datatype::Token] {
        assert_valid(&one(datatype), &["a", "\u{E9}", "\u{1F600}"]);
        assert_refused_by(&one(datatype), FacetKind::Length, &["e\u{301}", "ab"]);
    }
    for datatype in [
        Datatype::NmToken,
        Datatype::Name,
        Datatype::NcName,
        Datatype::Id,
        Datatype::IdRef,
        Datatype::Entity,
        Datatype::Language,
    ] {
        let one = one(datatype);
        assert_eq!(one.validate("a"), Ok(()), "{datatype}");
        assert_eq!(one.validate("ab").unwrap_err().facet(), Some(FacetKind::Length), "{datatype}");
    }
    assert!(one(Datatype::NcName).validate("\u{10000}").is_ok());
}

#[test]
fn hex_7_the_unit_of_a_binary_value_is_the_octet() {
    let two = of_length(Datatype::HexBinary, 2);
    assert_valid(&two, &["0FB7", "0fb7"]);
    assert_refused_by(&two, FacetKind::Length, &["0F", "0FB7FF"]);
    let two = of_length(Datatype::Base64Binary, 2);
    assert_valid(&two, &["D7c=", "D7 c="]);
    assert_refused_by(&two, FacetKind::Length, &["Dw==", "D7cA"]);
}

#[test]
fn uri_8_the_unit_of_an_iri_is_the_character() {
    let four = of_length(Datatype::AnyUri, 4);
    assert_valid(&four, &["a/é?", " a b", "%C3é"]);
    assert_refused_by(&four, FacetKind::Length, &["a/%C3%A9", "a/é"]);
}

#[test]
fn qn_13_the_three_facets_refuse_no_name() {
    let context = names();
    for datatype in [Datatype::QName, Datatype::Notation] {
        let name = datatype.restrict_in(&context).enumeration(["p:gif"]);
        for restriction in [name.clone().length(0), name.clone().min_length(99), name.max_length(0)] {
            assert_eq!(built(restriction).validate_in("p:gif", &context), Ok(()), "{datatype}");
        }
    }
}

#[test]
fn len_5_a_length_stands_beside_another_facet_only_when_that_is_older() {
    let code = "length-minLength-maxLength";
    let base = Datatype::String;
    assert_breaks(code, FacetConflict, FacetKind::Length, base.restrict().length(5).min_length(5));
    assert_breaks(code, FacetConflict, FacetKind::Length, base.restrict().length(5).max_length(5));
    let range = built(base.restrict().min_length(2).max_length(6));
    let five = built(range.restrict().length(5));
    assert_eq!(
        (five.facets().length(), five.facets().min_length(), five.facets().max_length()),
        (Some(5), Some(2), Some(6))
    );
    // The same value may be written again, and no other one.
    assert_valid(&built(range.restrict().length(5).min_length(2).max_length(6)), &["abcde"]);
    assert_valid(&built(five.restrict().min_length(2)), &["abcde"]);
    assert_breaks(code, FacetConflict, FacetKind::MinLength, five.restrict().min_length(3));
    assert_breaks(code, FacetConflict, FacetKind::MaxLength, five.restrict().max_length(5));
    // The `minLength` beside it is the one of the base type, so the other facet is at fault.
    assert_breaks(code, FacetConflict, FacetKind::MaxLength, five.restrict().min_length(2).max_length(5));
    assert_breaks(code, FacetConflict, FacetKind::Length, range.restrict().length(5).min_length(3));
    // The length is outside the range of the base type.
    assert_breaks(code, FacetConflict, FacetKind::Length, range.restrict().length(1));
    assert_breaks(code, FacetConflict, FacetKind::Length, range.restrict().length(7));
    let exact = built(base.restrict().length(5));
    assert_breaks(code, FacetConflict, FacetKind::MaxLength, exact.restrict().max_length(5));
    assert_breaks(code, FacetConflict, FacetKind::MinLength, exact.restrict().min_length(0));
    // The three built-in lists have a `minLength` of 1.
    assert_valid(&built(Datatype::NmTokens.restrict().length(2)), &["a b"]);
    assert_breaks(code, FacetConflict, FacetKind::Length, Datatype::NmTokens.restrict().length(0));
}

#[test]
fn len_6_a_length_stays_as_it_is() {
    let five = built(Datatype::String.restrict().length(5));
    assert_valid(&built(five.restrict().length(5)), &["abcde"]);
    for length in [4, 6] {
        assert_breaks("length-valid-restriction", FacetTooWide, FacetKind::Length, five.restrict().length(length));
    }
}

#[test]
fn len_7_a_smallest_length_grows_and_stays_below_the_largest() {
    let code = "minLength-less-than-equal-to-maxLength";
    assert_breaks(
        code,
        FacetConflict,
        FacetKind::MinLength,
        Datatype::Token.restrict().min_length(3).max_length(2),
    );
    let three = built(Datatype::Token.restrict().min_length(3).max_length(3));
    assert_valid(&three, &["abc"]);
    let base = built(Datatype::Token.restrict().min_length(3));
    assert_breaks(code, FacetConflict, FacetKind::MaxLength, base.restrict().max_length(2));
    let code = "minLength-valid-restriction";
    assert_breaks(code, FacetTooWide, FacetKind::MinLength, base.restrict().min_length(2));
    assert_refused_by(&built(base.restrict().min_length(4)), FacetKind::MinLength, &["abc"]);
    assert_breaks(code, FacetTooWide, FacetKind::MinLength, Datatype::IdRefs.restrict().min_length(0));
    let message = refusal(Datatype::Token.restrict().min_length(3).max_length(2)).to_string();
    assert_eq!(
        message,
        "the facet minLength of a restriction of xs:token is refused, because minLength is above maxLength"
    );
}

#[test]
fn len_8_a_largest_length_shrinks() {
    let base = built(Datatype::AnyUri.restrict().max_length(3));
    assert_breaks("maxLength-valid-restriction", FacetTooWide, FacetKind::MaxLength, base.restrict().max_length(4));
    for length in [3, 2] {
        assert_eq!(built(base.restrict().max_length(length)).facets().max_length(), Some(length));
    }
}
