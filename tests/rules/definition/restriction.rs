//! Restrictions, and which facets a definition has then.

use crate::{
    definition::{list_of, union_of},
    facet::{assert_breaks, assert_refused_by, assert_valid, built, datatypes, names, refusal, source},
};
use xsd_rs::{
    Context,
    Datatype,
    SimpleType,
    Value,
    definition::{DefinitionErrorKind, Restriction},
    error::ErrorKind,
    facet::{ExplicitTimezone, FacetKind, WhiteSpace},
    name::{Notation, QName},
};

/// A datatype with each facet, its facet, a literal that it accepts and one that the facet alone refuses.
fn each_facet() -> Vec<(FacetKind, SimpleType, &'static str, &'static str)> {
    let decimal = || Datatype::Decimal.restrict();
    let of = |facet, restriction: Restriction<'_>, accepted, refused| (facet, built(restriction), accepted, refused);
    vec![
        of(FacetKind::Length, Datatype::String.restrict().length(2), "ab", "a"),
        of(FacetKind::MinLength, Datatype::HexBinary.restrict().min_length(1), "0F", ""),
        of(FacetKind::MaxLength, Datatype::NmTokens.restrict().max_length(1), "a", "a b"),
        of(FacetKind::Pattern, decimal().pattern("[0-9]"), "1", "01"),
        of(FacetKind::Enumeration, decimal().enumeration(["1"]), "1.0", "2"),
        of(FacetKind::WhiteSpace, Datatype::String.restrict().white_space(WhiteSpace::Collapse), "a", " a"),
        of(FacetKind::MaxInclusive, decimal().max_inclusive(1), "1", "1.1"),
        of(FacetKind::MaxExclusive, decimal().max_exclusive(1), "0", "1"),
        of(FacetKind::MinExclusive, decimal().min_exclusive(1), "2", "1"),
        of(FacetKind::MinInclusive, decimal().min_inclusive(1), "1", "0.9"),
        of(FacetKind::TotalDigits, decimal().total_digits(1), "0.10", "11"),
        of(FacetKind::FractionDigits, decimal().fraction_digits(1), "1.10", "1.11"),
        of(
            FacetKind::ExplicitTimezone,
            Datatype::Date.restrict().explicit_timezone(ExplicitTimezone::Prohibited),
            "2002-10-10",
            "2002-10-10Z",
        ),
        of(FacetKind::Assertions, decimal().assertion("$value mod 2 = 0"), "4", "3"),
    ]
}

#[test]
fn fac_1_every_one_of_the_fourteen_facets_is_enforced() {
    assert_eq!(FacetKind::all().len(), 14);
    let datatypes = each_facet();
    for facet in FacetKind::all() {
        assert!(datatypes.iter().any(|(kind, ..)| *kind == facet), "{facet}");
    }
    for (facet, simple_type, accepted, refused) in datatypes {
        assert_valid(&simple_type, &[accepted]);
        assert_refused_by(&simple_type, facet, &[refused]);
    }
}

#[test]
fn fac_2_a_pattern_is_about_literals_and_the_other_facets_about_values() {
    for (facet, simple_type, accepted, refused) in each_facet() {
        let base_type = simple_type.base_type().unwrap();
        let (value, other) = (base_type.parse(accepted).unwrap(), base_type.parse(refused).unwrap());
        assert_eq!(simple_type.contains(&value), Ok(true), "{facet}");
        // The literals `1` and `01` have one value, so nothing but the literal can break the pattern.
        assert_eq!(simple_type.contains(&other), Ok(facet == FacetKind::Pattern), "{facet}");
    }
}

#[test]
fn fac_3_the_base_type_is_no_special_datatype() {
    for datatype in datatypes() {
        let copy = built(datatype.restrict());
        assert_eq!(copy.base_type(), Some(SimpleType::from(datatype)));
        assert_ne!(copy, datatype);
        assert_eq!((copy.variety(), copy.primitive()), (datatype.variety(), datatype.primitive()));
    }
    for special in [Datatype::AnySimpleType, Datatype::AnyAtomicType] {
        let error = refusal(special.restrict());
        assert_eq!((error.kind(), error.code()), (DefinitionErrorKind::BaseType, Some("cos-st-restricts")));
        let message = format!("the base type, {special}, is refused, because xs:anySimpleType and xs:anyAtomicType have no restriction");
        assert_eq!(error.to_string(), message);
    }
}

/// What a step gives.
type Give = fn(Restriction<'_>) -> Restriction<'_>;

/// Each facet with a value, the same value written in another way and a narrower one.
const SAME_AND_NARROWER: [(FacetKind, Datatype, [Give; 3]); 10] = [
    (
        FacetKind::MinLength,
        Datatype::String,
        [|step| step.min_length(2), |step| step.min_length(2), |step| step.min_length(3)],
    ),
    (
        FacetKind::MaxLength,
        Datatype::String,
        [|step| step.max_length(3), |step| step.max_length(3), |step| step.max_length(2)],
    ),
    (
        FacetKind::WhiteSpace,
        Datatype::String,
        [
            |step| step.white_space(WhiteSpace::Replace),
            |step| step.white_space(WhiteSpace::Replace),
            |step| step.white_space(WhiteSpace::Collapse),
        ],
    ),
    (
        FacetKind::MaxInclusive,
        Datatype::Decimal,
        [|step| step.max_inclusive(9), |step| step.max_inclusive("9.0"), |step| step.max_inclusive(8)],
    ),
    (
        FacetKind::MaxExclusive,
        Datatype::Decimal,
        [|step| step.max_exclusive(9), |step| step.max_exclusive("9.0"), |step| step.max_exclusive(8)],
    ),
    (
        FacetKind::MinExclusive,
        Datatype::Decimal,
        [|step| step.min_exclusive(1), |step| step.min_exclusive("+1"), |step| step.min_exclusive(2)],
    ),
    (
        FacetKind::MinInclusive,
        Datatype::Decimal,
        [|step| step.min_inclusive(1), |step| step.min_inclusive("+1"), |step| step.min_inclusive(2)],
    ),
    (
        FacetKind::TotalDigits,
        Datatype::Decimal,
        [|step| step.total_digits(3), |step| step.total_digits(3), |step| step.total_digits(2)],
    ),
    (
        FacetKind::FractionDigits,
        Datatype::Decimal,
        [|step| step.fraction_digits(3), |step| step.fraction_digits(3), |step| step.fraction_digits(2)],
    ),
    (
        FacetKind::ExplicitTimezone,
        Datatype::Date,
        [
            |step| step.explicit_timezone(ExplicitTimezone::Optional),
            |step| step.explicit_timezone(ExplicitTimezone::Optional),
            |step| step.explicit_timezone(ExplicitTimezone::Required),
        ],
    ),
];

#[test]
fn fac_5_a_fixed_facet_keeps_its_value() {
    for (facet, datatype, [give, same, narrower]) in SAME_AND_NARROWER {
        let open = built(give(datatype.restrict()));
        let fixed = built(give(datatype.restrict()).fix(facet));
        assert_eq!((open.facets().is_fixed(facet), fixed.facets().is_fixed(facet)), (false, true), "{facet}");
        // A step that says nothing about the facet inherits its value and that it is fixed.
        assert!(built(fixed.restrict().pattern(".*")).facets().is_fixed(facet), "{facet}");
        assert!(same(fixed.restrict()).build().is_ok(), "{facet}");
        assert!(narrower(open.restrict()).build().is_ok(), "{facet}");
        let error = refusal(narrower(fixed.restrict()));
        assert_eq!(
            (error.kind(), error.facet(), error.code()),
            (DefinitionErrorKind::FacetFixed, Some(facet), None)
        );
        let start = format!("the facet {facet} of a restriction of {datatype} is refused, because the base type fixes the value ");
        assert!(error.to_string().starts_with(&start), "{error}");
    }
    let nan = built(Datatype::Double.restrict().max_exclusive("NaN").fix(FacetKind::MaxExclusive));
    assert!(nan.restrict().max_exclusive("NaN").build().is_ok());
    // The mark belongs to the step that gives the facet, so a step that repeats the value without it leaves the facet open.
    let nine = built(Datatype::Decimal.restrict().max_inclusive(9).fix(FacetKind::MaxInclusive));
    let same = built(nine.restrict().max_inclusive(9));
    assert!(!same.facets().is_fixed(FacetKind::MaxInclusive));
    assert!(same.restrict().max_inclusive(8).build().is_ok());
    let five = built(Datatype::Token.restrict().max_length(5).fix(FacetKind::MaxLength));
    assert_eq!(refusal(five.restrict().max_length(3)).kind(), DefinitionErrorKind::FacetFixed);
    let three = built(built(five.restrict().max_length(5)).restrict().max_length(3));
    assert_refused_by(&three, FacetKind::MaxLength, &["abcd"]);
    let kept = built(five.restrict().max_length(5).fix(FacetKind::MaxLength));
    assert_eq!(refusal(kept.restrict().max_length(3)).kind(), DefinitionErrorKind::FacetFixed);
    // The facets that a built-in datatype fixes behave in the same way.
    let whole = built(Datatype::Integer.restrict().fraction_digits(0));
    assert!(!whole.facets().is_fixed(FacetKind::FractionDigits));
    let day = built(Datatype::Date.restrict().white_space(WhiteSpace::Collapse));
    assert!(!day.facets().is_fixed(FacetKind::WhiteSpace));
    let five = built(Datatype::String.restrict().length(5).fix(FacetKind::Length));
    assert!(five.facets().is_fixed(FacetKind::Length) && five.restrict().length(5).build().is_ok());
    assert_eq!(refusal(five.restrict().length(4)).kind(), DefinitionErrorKind::FacetFixed);
}

#[test]
fn fac_5_only_a_given_facet_with_a_single_value_can_be_fixed() {
    let before = Datatype::Token.restrict().fix(FacetKind::MaxLength).max_length(3);
    assert!(built(before).facets().is_fixed(FacetKind::MaxLength));
    let error = refusal(Datatype::Token.restrict().fix(FacetKind::MaxLength));
    assert_eq!(
        (error.kind(), error.facet()),
        (DefinitionErrorKind::FacetNotFixable, Some(FacetKind::MaxLength))
    );
    assert_eq!(
        error.to_string(),
        "the facet maxLength of a restriction of xs:token cannot be fixed, because the restriction does not give it"
    );
    let all = Datatype::Token.restrict().pattern("a").enumeration(["a"]);
    for facet in [FacetKind::Pattern, FacetKind::Enumeration, FacetKind::Assertions] {
        let error = refusal(all.clone().fix(facet));
        assert_eq!((error.kind(), error.facet()), (DefinitionErrorKind::FacetNotFixable, Some(facet)));
        assert!(!built(all.clone()).facets().is_fixed(facet));
    }
}

#[test]
fn fac_6_a_facet_replaces_that_of_its_kind_and_the_others_stay() {
    let base = built(
        Datatype::Decimal
            .restrict()
            .min_inclusive(0)
            .max_inclusive(100)
            .fraction_digits(2)
            .pattern("[0-9.]*"),
    );
    let narrow = built(base.restrict().max_exclusive(40).pattern(".{1,4}"));
    let facets = narrow.facets();
    let number = |number: u8| Value::from(number);
    assert_eq!(facets.max_inclusive(), Some(&number(100)));
    assert_eq!(facets.max_exclusive(), Some(&number(40)));
    assert_eq!((facets.min_inclusive(), facets.min_exclusive()), (Some(&number(0)), None));
    assert_eq!((facets.fraction_digits(), facets.patterns().len()), (Some(2), 2));
    let narrower = built(narrow.restrict().max_exclusive(30));
    assert_eq!(narrower.facets().max_exclusive(), Some(&number(30)));
    assert_eq!(narrow.facets().max_exclusive(), Some(&number(40)));
}

#[test]
fn fac_6_one_step_gives_most_facets_once() {
    let code = "st-props-correct";
    let repeated = |facet, restriction| assert_breaks(code, DefinitionErrorKind::FacetRepeated, facet, restriction);
    let text = || Datatype::String.restrict();
    let decimal = || Datatype::Decimal.restrict();
    repeated(FacetKind::Length, text().length(1).length(1));
    repeated(FacetKind::MinLength, text().min_length(1).min_length(2));
    repeated(FacetKind::MaxLength, text().max_length(1).max_length(2));
    repeated(FacetKind::WhiteSpace, text().white_space(WhiteSpace::Replace).white_space(WhiteSpace::Replace));
    repeated(FacetKind::MaxInclusive, decimal().max_inclusive(1).max_inclusive(1));
    repeated(FacetKind::MaxExclusive, decimal().max_exclusive(1).max_exclusive(1));
    repeated(FacetKind::MinExclusive, decimal().min_exclusive(1).min_exclusive(1));
    repeated(FacetKind::MinInclusive, decimal().min_inclusive(1).min_inclusive(1));
    repeated(FacetKind::TotalDigits, decimal().total_digits(1).total_digits(1));
    repeated(FacetKind::FractionDigits, decimal().fraction_digits(1).fraction_digits(1));
    let date = Datatype::Date.restrict().explicit_timezone(ExplicitTimezone::Required);
    repeated(FacetKind::ExplicitTimezone, date.explicit_timezone(ExplicitTimezone::Required));
}

#[test]
fn fac_7_a_restriction_has_no_literal_and_no_value_that_its_base_type_lacks() {
    let texts = [
        "",
        "a",
        " a",
        "1",
        "01",
        "1.0",
        "-1",
        "12",
        "1 2",
        "0F",
        "true",
        "2002-10-10",
        "2002-10-10Z",
        "P1M",
        "NaN",
    ];
    for (_, simple_type, _, _) in each_facet() {
        let base_type = simple_type.base_type().unwrap();
        for text in texts {
            let (narrow, wide) = (simple_type.parse(text), base_type.parse(text));
            assert!(narrow.is_err() || wide.is_ok(), "{text:?} as {simple_type}");
            if let (Ok(narrow), Ok(wide)) = (narrow, wide) {
                assert!(narrow.identical(&wide), "{text:?} as {simple_type}");
            }
        }
    }
}

#[test]
fn fac_8_every_definition_has_a_known_base_type() {
    for (_, simple_type, _, _) in each_facet() {
        let (mut current, mut steps) = (simple_type, 0);
        while let Some(base_type) = current.base_type() {
            (current, steps) = (base_type, steps + 1);
        }
        assert_eq!(current, Datatype::AnySimpleType);
        assert!(steps >= 3);
    }
}

#[test]
fn fac_13_every_datatype_can_be_restricted_listed_and_united() {
    for (_, simple_type, _, _) in each_facet() {
        for definition in [simple_type.clone(), simple_type.named("", "name").unwrap(), built(simple_type.restrict())] {
            assert!(definition.restrict().build().is_ok());
            assert!(SimpleType::union_of([&definition]).is_ok());
            assert_eq!(SimpleType::list_of(&definition).is_ok(), definition.item_type().is_none());
        }
    }
}

#[test]
fn fac_9_a_literal_is_valid_when_the_pattern_the_parts_and_the_value_are() {
    let atomic = built(Datatype::Decimal.restrict().pattern("[0-9]*").max_inclusive(9));
    let list = built(list_of(&atomic).restrict().pattern("[^2]*").max_length(2));
    let union = built(
        union_of([list.clone(), Datatype::Date.into()])
            .restrict()
            .pattern("[^3]*")
            .enumeration(["1 4", "2002-10-10"]),
    );
    for (simple_type, valid, refused) in [
        (&atomic, "7", ["+7", "10", "x"]),
        (&list, "1 4", ["1 2", "1 10", "1 4 5"]),
        (&union, "1 4", ["3", "1 5", "2002-10-11"]),
    ] {
        assert_valid(simple_type, &[valid]);
        for literal in refused {
            assert!(simple_type.validate(literal).unwrap_err().is_violation(), "{literal:?} as {simple_type}");
        }
    }
}

#[test]
fn fac_10_a_union_normalizes_as_its_active_member_type_does() {
    let words = built(Datatype::String.restrict().white_space(WhiteSpace::Collapse).pattern("[a-z ]*"));
    let either = union_of([words, Datatype::String.into()]);
    assert_eq!(either.normalize_white_space(" a  b "), "a b");
    assert_eq!(either.normalize_white_space(" A  b "), " A  b ");
    // A pattern on the union is held to the text that the member type leaves.
    let narrow = built(either.restrict().pattern("[a-z]( [a-z])*"));
    assert_eq!(narrow.validate(&narrow.normalize_white_space(" a  b ")), Ok(()));
    let list = built(list_of(Datatype::Integer).restrict().pattern("1 2"));
    assert_eq!(list.normalize_white_space("\n1\t2 "), "1 2");
}

#[test]
fn fac_10_a_name_that_is_not_declared_is_normalized_all_the_same() {
    let nothing = Context::new();
    let name = union_of([Datatype::QName]);
    let nested = union_of([&name]);
    let entity = union_of([Datatype::Integer, Datatype::Entity]);
    for (union, text, expected) in [(&name, " q:a ", "q:a"), (&nested, "\tq:a", "q:a"), (&entity, " zz\n", "zz")] {
        for context in [&nothing, &Context::partial()] {
            assert_eq!(union.normalize_white_space_in(text, context), expected, "{text:?}");
        }
        assert_eq!(union.validate(expected), Ok(()), "{text:?}");
        assert_eq!(union.validate_in(expected, &nothing).unwrap_err().kind(), ErrorKind::Undeclared, "{text:?}");
        assert_eq!(union.parse_in(expected, &nothing).unwrap_err().kind(), ErrorKind::Undeclared, "{text:?}");
    }
    // Another member type that accepts the text goes first, and what no member type has stays as it is.
    let either = union_of([Datatype::QName, Datatype::String]);
    assert_eq!(either.normalize_white_space_in(" q:a ", &nothing), " q:a ");
    assert_eq!(either.normalize_white_space_in(" q:a ", &names().namespace("q", "http://example.org/")), "q:a");
    assert_eq!(name.normalize_white_space_in(" 1 ", &nothing), " 1 ");
}

#[test]
fn ctx_5_names_in_facets_are_resolved_by_the_context_of_the_restriction() {
    let schema = names();
    let colour = built(Datatype::QName.restrict_in(&schema).enumeration(["p:red"]));
    let document = Context::new().namespace("q", "http://example.org/").namespace("p", "http://example.com/");
    assert_eq!(colour.validate_in("q:red", &document), Ok(()));
    assert_eq!(colour.validate_in("p:red", &document).unwrap_err().facet(), Some(FacetKind::Enumeration));
    assert_eq!(colour.validate("p:red").unwrap_err().kind(), ErrorKind::NeedsContext);
    assert_eq!(colour.validate_in("r:red", &document).unwrap_err().kind(), ErrorKind::Undeclared);
    assert_eq!(
        refusal(Datatype::QName.restrict().enumeration(["p:red"])).kind(),
        DefinitionErrorKind::NeedsContext
    );
    // Values need no bindings.
    let red = QName::new("http://example.org/", "red").unwrap();
    assert_eq!(
        built(Datatype::QName.restrict().enumeration([red])).facets().enumeration(),
        colour.facets().enumeration()
    );
}

#[test]
fn not_4_an_enumerated_literal_names_a_declared_notation() {
    let context = names();
    let format = built(Datatype::Notation.restrict_in(&context).enumeration(["p:gif"]));
    assert_eq!(
        format.facets().enumeration(),
        Some(&[Value::from(Notation::resolve("p:gif", &context).unwrap())][..])
    );
    for (literal, kind) in [("p:tiff", ErrorKind::Undeclared), ("q:gif", ErrorKind::Undeclared), ("p:", ErrorKind::Lexical)] {
        let error = refusal(Datatype::Notation.restrict_in(&context).enumeration([literal]));
        assert_eq!(source(&error).kind(), kind, "{literal:?}");
    }
}

#[test]
fn not_10_a_literal_of_a_notation_asks_for_its_prefix_alone() {
    let format = built(Datatype::Notation.restrict_in(&names()).enumeration(["p:gif", "p:png"]));
    // The document declares no notation, and the definition knows that these two are.
    let document = Context::new().namespace("p", "http://example.org/");
    let gif = Notation::assume_declared(QName::new("http://example.org/", "gif").unwrap());
    assert_eq!(format.parse_in("p:gif", &document), Ok(Value::from(gif)));
    let one = built(format.restrict_in(&document).enumeration(["p:png"]));
    assert_eq!(one.validate_in("p:gif", &document).unwrap_err().facet(), Some(FacetKind::Enumeration));
}
