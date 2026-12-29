//! What a definition accepts and why one is refused (XSD 1.1 Part 2 sections 4.1 to 4.3).

use std::collections::HashSet;
use xsd_rs::{
    Context,
    Datatype,
    Error,
    SimpleType,
    Value,
    definition::{DefinitionError, DefinitionErrorKind, Restriction},
    error::ErrorKind,
    facet::{Cardinality, ExplicitTimezone, FacetKind, Ordered, WhiteSpace},
    name::NcName,
    numeric::{Decimal, Double},
};

/// The datatype of a step.
fn built(step: Restriction<'_>) -> SimpleType {
    step.build().unwrap_or_else(|error| panic!("{error}"))
}

/// The list of these items.
fn list_of(item_type: impl Into<SimpleType>) -> SimpleType {
    SimpleType::list_of(item_type).unwrap()
}

/// The union of these built-in datatypes.
fn union_of(member_types: &[Datatype]) -> SimpleType {
    SimpleType::union_of(member_types.iter().copied()).unwrap()
}

/// What a step gives.
type Give = fn(Restriction<'static>) -> Restriction<'static>;

/// Each facet with a value that every base type which allows the facet has.
const GIVEN: &[(FacetKind, Give)] = &[
    (FacetKind::Length, |step| step.length(1)),
    (FacetKind::MinLength, |step| step.min_length(1)),
    (FacetKind::MaxLength, |step| step.max_length(9)),
    (FacetKind::Pattern, |step| step.pattern(".*")),
    (FacetKind::Enumeration, |step| step.enumeration([] as [&str; 0])),
    (FacetKind::WhiteSpace, |step| step.white_space(WhiteSpace::Collapse)),
    (FacetKind::MaxInclusive, |step| step.max_inclusive("0")),
    (FacetKind::MaxExclusive, |step| step.max_exclusive("0")),
    (FacetKind::MinExclusive, |step| step.min_exclusive("0")),
    (FacetKind::MinInclusive, |step| step.min_inclusive("0")),
    (FacetKind::TotalDigits, |step| step.total_digits(9)),
    (FacetKind::FractionDigits, |step| step.fraction_digits(0)),
    (FacetKind::Assertions, |step| step.assertion("true()")),
    (FacetKind::ExplicitTimezone, |step| step.explicit_timezone(ExplicitTimezone::Required)),
];

/// The facets that every datatype but a union allows.
const OF_ALL: &[FacetKind] = &[FacetKind::Pattern, FacetKind::WhiteSpace, FacetKind::Assertions];

/// The facets of length.
const LENGTHS: &[FacetKind] = &[FacetKind::Length, FacetKind::MinLength, FacetKind::MaxLength];

/// The four bounds.
const BOUNDS: &[FacetKind] = &[
    FacetKind::MaxInclusive,
    FacetKind::MaxExclusive,
    FacetKind::MinExclusive,
    FacetKind::MinInclusive,
];

/// The two facets of digits.
const DIGITS: &[FacetKind] = &[FacetKind::TotalDigits, FacetKind::FractionDigits];

#[test]
fn a_restriction_may_give_the_facets_that_section_4_1_5_allows_and_no_other() {
    let (one, zone) = (&[FacetKind::Enumeration][..], &[FacetKind::ExplicitTimezone][..]);
    let row = |simple_type: SimpleType, facets: &[&[FacetKind]]| (simple_type, facets.concat());
    let rows = [
        row(Datatype::Token.into(), &[OF_ALL, one, LENGTHS]),
        row(Datatype::HexBinary.into(), &[OF_ALL, one, LENGTHS]),
        row(Datatype::AnyUri.into(), &[OF_ALL, one, LENGTHS]),
        row(Datatype::QName.into(), &[OF_ALL, one, LENGTHS]),
        row(Datatype::Boolean.into(), &[OF_ALL]),
        row(Datatype::Integer.into(), &[OF_ALL, one, BOUNDS, DIGITS]),
        row(Datatype::Double.into(), &[OF_ALL, one, BOUNDS]),
        row(Datatype::Duration.into(), &[OF_ALL, one, BOUNDS]),
        row(Datatype::DateTime.into(), &[OF_ALL, one, BOUNDS, zone]),
        row(Datatype::GDay.into(), &[OF_ALL, one, BOUNDS, zone]),
        row(Datatype::NmTokens.into(), &[OF_ALL, one, LENGTHS]),
        row(list_of(Datatype::Integer), &[OF_ALL, one, LENGTHS]),
        row(union_of(&[Datatype::Integer]), &[&[FacetKind::Pattern, FacetKind::Assertions], one]),
    ];
    assert_eq!(GIVEN.len(), FacetKind::all().len());
    for (base, allowed) in rows {
        for (facet, give) in GIVEN {
            let refusal = give(base.restrict())
                .build()
                .err()
                .filter(|error| error.kind() == DefinitionErrorKind::FacetNotApplicable);
            assert_eq!(refusal.is_none(), allowed.contains(facet), "{facet} for {base}");
            if let Some(error) = refusal {
                assert_eq!((error.facet(), error.code()), (Some(*facet), Some("cos-applicable-facets")));
            }
        }
    }
}

#[test]
fn each_facet_accepts_and_refuses_what_the_recommendation_says() {
    let decimal = || Datatype::Decimal.restrict();
    let date = || Datatype::Date.restrict();
    let days = || list_of(Datatype::Date).restrict();
    let rows: &[(FacetKind, Restriction<'_>, &[&str], &[&str])] = &[
        // A text counts its characters, octets count as octets and a list counts its items.
        (
            FacetKind::Length,
            Datatype::String.restrict().length(2),
            &["ab", "\u{1F600}\u{e9}"],
            &["a", "abc"],
        ),
        (FacetKind::MinLength, Datatype::HexBinary.restrict().min_length(2), &["0F0F"], &["0F", ""]),
        (FacetKind::MaxLength, days().max_length(1), &["", "2002-10-10"], &["2002-10-10 2002-10-10"]),
        (FacetKind::Pattern, decimal().pattern("[0-9]"), &["1"], &["01", "1.0", "+1"]),
        (FacetKind::Enumeration, decimal().enumeration(["1.0", "2"]), &["1", "+01.00", "2"], &["3", "-1"]),
        (
            FacetKind::Enumeration,
            Datatype::Double.restrict().enumeration(["NaN", "0"]),
            &["NaN", "0", "-0"],
            &["1", "INF"],
        ),
        (
            FacetKind::WhiteSpace,
            Datatype::String.restrict().white_space(WhiteSpace::Collapse),
            &["a b"],
            &[" a", "a  b", "a\tb"],
        ),
        (FacetKind::MaxInclusive, decimal().max_inclusive(9), &["9", "9.0", "-10"], &["9.01"]),
        (FacetKind::MaxExclusive, decimal().max_exclusive(9), &["8.99"], &["9", "9.0"]),
        (FacetKind::MinExclusive, decimal().min_exclusive(1), &["1.01"], &["1", "0"]),
        (FacetKind::MinInclusive, decimal().min_inclusive(1), &["1", "1.0"], &["0.99"]),
        // A value that cannot be compared with a bound is refused.
        (
            FacetKind::MaxInclusive,
            Datatype::Duration.restrict().max_inclusive("P1M"),
            &["P27D"],
            &["P30D", "P32D"],
        ),
        (FacetKind::MinInclusive, Datatype::Double.restrict().min_inclusive(0), &["-0", "INF"], &["NaN"]),
        (FacetKind::TotalDigits, decimal().total_digits(2), &["0012.0", "0.1"], &["123", "1.23"]),
        (FacetKind::FractionDigits, decimal().fraction_digits(1), &["1.10", "12"], &["1.11"]),
        (
            FacetKind::ExplicitTimezone,
            date().explicit_timezone(ExplicitTimezone::Required),
            &["2002-10-10Z"],
            &["2002-10-10"],
        ),
        (
            FacetKind::ExplicitTimezone,
            date().explicit_timezone(ExplicitTimezone::Prohibited),
            &["2002-10-10"],
            &["2002-10-10Z"],
        ),
        (FacetKind::Assertions, decimal().assertion("$value mod 2 = 0"), &["4", "4.0"], &["3"]),
    ];
    for facet in FacetKind::all() {
        assert!(rows.iter().any(|(row, ..)| *row == facet), "{facet}");
    }
    for (facet, step, accepted, refused) in rows {
        let simple_type = built(step.clone());
        for literal in *accepted {
            assert_eq!(simple_type.validate(literal), Ok(()), "{facet} and {literal:?}");
        }
        for literal in *refused {
            let error = simple_type.validate(literal).unwrap_err();
            assert_eq!((error.kind(), error.facet()), (ErrorKind::Facet, Some(*facet)), "{literal:?}");
        }
    }
}

#[test]
fn a_restriction_has_the_facets_of_its_base_type_that_it_does_not_replace() {
    let base = built(
        Datatype::Decimal
            .restrict()
            .min_inclusive(0)
            .max_inclusive(100)
            .fraction_digits(2)
            .pattern("[0-9.]*"),
    );
    let narrow = built(base.restrict().max_inclusive(50).pattern(".{1,4}"));
    for literal in ["50", "0", "12.5"] {
        assert_eq!(narrow.validate(literal), Ok(()), "{literal:?}");
    }
    let refused = |literal| narrow.validate(literal).unwrap_err().facet();
    assert_eq!(refused("60"), Some(FacetKind::MaxInclusive));
    assert_eq!(refused("1.234"), Some(FacetKind::Pattern));
    assert_eq!(refused("+1"), Some(FacetKind::Pattern));
    assert_eq!(refused(".123"), Some(FacetKind::FractionDigits));
    assert_eq!(narrow.facets().min_inclusive(), Some(&Value::from(0)));
    assert_eq!(base.validate("60"), Ok(()));
}

#[test]
fn several_patterns_of_a_step_are_alternatives_and_those_of_several_steps_all_hold() {
    let code = built(Datatype::Token.restrict().pattern("[A-Z]{3}").pattern("[0-9]{3}"));
    let accepts = |simple_type: &SimpleType, literal| simple_type.validate(literal).is_ok();
    assert_eq!(["EUR", "978", "EU1"].map(|literal| accepts(&code, literal)), [true, true, false]);
    let narrow = built(code.restrict().pattern("[E9].*"));
    assert_eq!(
        ["EUR", "978", "USD", "840", "E9"].map(|literal| accepts(&narrow, literal)),
        [true, true, false, false, false]
    );
}

#[test]
fn an_unknown_block_stands_for_every_character_unless_the_definition_says_otherwise() {
    let step = || Datatype::String.restrict().pattern(r"\p{IsNoSuchBlock}");
    assert_eq!(built(step()).validate("a"), Ok(()));
    let strict = built(step().unknown_blocks_match_nothing());
    assert_eq!(strict.validate("a").unwrap_err().facet(), Some(FacetKind::Pattern));
}

#[test]
fn an_empty_enumeration_allows_no_value() {
    let none = built(Datatype::Token.restrict().enumeration([] as [&str; 0]));
    assert_eq!(none.validate("a").unwrap_err().facet(), Some(FacetKind::Enumeration));
    assert_eq!(none.facets().enumeration(), Some(&[][..]));
    // Several calls of one step add up, and another step replaces them.
    let two = built(Datatype::Integer.restrict().enumeration([1]).enumeration([2]));
    assert_eq!((two.validate("1"), two.validate("2")), (Ok(()), Ok(())));
    assert!(built(two.restrict().enumeration([2])).validate("1").is_err());
}

#[test]
fn an_enumerated_value_is_a_literal_or_a_value_of_the_base_type() {
    let price = built(Datatype::Decimal.restrict().pattern(r"[0-9]+\.[0-9]{2}"));
    // A text and a number of Rust are literals, and `5` is none here.
    assert!(price.restrict().enumeration(["5.00"]).build().is_ok());
    for step in [price.restrict().enumeration([5]), price.restrict().enumeration(["5"])] {
        let error = step.build().unwrap_err();
        assert_eq!((error.kind(), error.is_violation()), (DefinitionErrorKind::FacetValue, true));
    }
    // A value of the crate is taken as it is, so the text `007` stays a text.
    let agent = Datatype::Token.parse("007").unwrap();
    let agents = built(union_of(&[Datatype::Integer, Datatype::Token]).restrict().enumeration([&agent]));
    assert_eq!(agents.facets().enumeration(), Some(&[agent][..]));
}

#[test]
fn a_bound_is_a_value_that_the_facets_of_the_base_type_but_its_patterns_accept() {
    let price = built(Datatype::Decimal.restrict().fraction_digits(2).pattern(r"[0-9]+\.[0-9]{2}"));
    let steps = [
        price.restrict().max_inclusive(100),
        price.restrict().max_inclusive("100"),
        price.restrict().max_inclusive(Decimal::from(100)),
    ];
    for step in steps {
        let cheap = built(step);
        assert_eq!(cheap.facets().max_inclusive(), Some(&Value::from(100)));
        assert_eq!((cheap.validate("99.99").is_ok(), cheap.validate("100.01").is_ok()), (true, false));
    }
    let kind = |step: Restriction<'_>| step.build().map(|_| ()).map_err(|error| (error.kind(), error.is_violation()));
    let refused = Err((DefinitionErrorKind::FacetValue, true));
    assert_eq!(kind(price.restrict().max_inclusive("0.125")), refused);
    assert_eq!(kind(price.restrict().max_inclusive("many")), refused);
    assert_eq!(kind(price.restrict().max_inclusive(Double::new(1.0))), refused);
    // An exclusive bound may repeat the one of the base type, which is no value of it.
    let share = built(Datatype::Decimal.restrict().max_exclusive(1));
    assert_eq!(kind(share.restrict().max_exclusive(1)), Ok(()));
}

#[test]
fn a_fixed_facet_keeps_its_value_in_the_next_step() {
    let five = built(Datatype::Token.restrict().max_length(5).fix(FacetKind::MaxLength));
    assert!(five.facets().is_fixed(FacetKind::MaxLength));
    let error = five.restrict().max_length(3).build().unwrap_err();
    assert_eq!((error.kind(), error.facet()), (DefinitionErrorKind::FacetFixed, Some(FacetKind::MaxLength)));
    assert!(built(five.restrict().pattern("a*")).facets().is_fixed(FacetKind::MaxLength));
    // A step that gives the same value has a facet of its own, and that one is not fixed.
    let same = built(five.restrict().max_length(5));
    assert!(!same.facets().is_fixed(FacetKind::MaxLength));
    assert!(same.restrict().max_length(3).build().is_ok());
}

/// The kind of an error with the name of the broken rule.
type Refusal = (DefinitionErrorKind, Option<&'static str>);

/// A definition that is refused, with its error.
type Row = (Result<SimpleType, DefinitionError>, Refusal);

/// Definitions that break one rule about the four bounds. An inclusive bound beyond the opposite bound of the base type is
/// left out, because it also leaves no room between the two.
fn wrong_bounds() -> Vec<Row> {
    let number = || Datatype::Decimal.restrict();
    let range = built(number().min_inclusive(5).max_inclusive(9));
    let open = built(number().min_exclusive(5).max_exclusive(9));
    vec![
        (
            range.restrict().max_inclusive(10).build(),
            (DefinitionErrorKind::FacetTooWide, Some("maxInclusive-valid-restriction")),
        ),
        (
            range.restrict().max_exclusive(10).build(),
            (DefinitionErrorKind::FacetTooWide, Some("maxExclusive-valid-restriction")),
        ),
        (
            open.restrict().max_exclusive(5).build(),
            (DefinitionErrorKind::FacetConflict, Some("maxExclusive-valid-restriction")),
        ),
        (
            open.restrict().min_exclusive(4).build(),
            (DefinitionErrorKind::FacetTooWide, Some("minExclusive-valid-restriction")),
        ),
        (
            open.restrict().min_exclusive(9).build(),
            (DefinitionErrorKind::FacetConflict, Some("minExclusive-valid-restriction")),
        ),
        (
            open.restrict().min_inclusive(5).build(),
            (DefinitionErrorKind::FacetTooWide, Some("minInclusive-valid-restriction")),
        ),
        (
            number().max_inclusive(1).max_exclusive(1).build(),
            (DefinitionErrorKind::FacetConflict, Some("maxInclusive-maxExclusive")),
        ),
        (
            number().min_inclusive(1).min_exclusive(1).build(),
            (DefinitionErrorKind::FacetConflict, Some("minInclusive-minExclusive")),
        ),
        (
            number().min_inclusive(2).max_inclusive(1).build(),
            (DefinitionErrorKind::FacetConflict, Some("minInclusive-less-than-equal-to-maxInclusive")),
        ),
        (
            number().min_exclusive(2).max_exclusive(1).build(),
            (DefinitionErrorKind::FacetConflict, Some("minExclusive-less-than-equal-to-maxExclusive")),
        ),
        (
            number().min_exclusive(1).max_inclusive(1).build(),
            (DefinitionErrorKind::FacetConflict, Some("minExclusive-less-than-maxInclusive")),
        ),
        (
            number().min_inclusive(1).max_exclusive(1).build(),
            (DefinitionErrorKind::FacetConflict, Some("minInclusive-less-than-maxExclusive")),
        ),
    ]
}

/// Definitions that break any other rule.
fn wrong_definitions() -> Vec<Row> {
    let text = || Datatype::Token.restrict();
    let number = || Datatype::Decimal.restrict();
    let from = |step: Restriction<'_>| built(step).restrict();
    let (short, few) = (built(text().max_length(5)), built(number().total_digits(4).fraction_digits(2)));
    let any = || SimpleType::from(Datatype::AnySimpleType);
    vec![
        (any().restrict().build(), (DefinitionErrorKind::BaseType, Some("cos-st-restricts"))),
        (any().named("", "a"), (DefinitionErrorKind::BaseType, Some("cos-st-restricts"))),
        (
            SimpleType::list_of(Datatype::NmTokens),
            (DefinitionErrorKind::ItemType, Some("cos-st-restricts")),
        ),
        (
            SimpleType::list_of(Datatype::Notation),
            (DefinitionErrorKind::ItemType, Some("enumeration-required-notation")),
        ),
        (SimpleType::union_of([any()]), (DefinitionErrorKind::MemberType, Some("cos-st-restricts"))),
        (
            SimpleType::union_of([Datatype::Notation]),
            (DefinitionErrorKind::MemberType, Some("enumeration-required-notation")),
        ),
        (short.named("", "a b"), (DefinitionErrorKind::Name, None)),
        (
            text().max_length(1).max_length(1).build(),
            (DefinitionErrorKind::FacetRepeated, Some("st-props-correct")),
        ),
        (
            from(text().length(5)).length(4).build(),
            (DefinitionErrorKind::FacetTooWide, Some("length-valid-restriction")),
        ),
        (
            text().length(5).min_length(5).build(),
            (DefinitionErrorKind::FacetConflict, Some("length-minLength-maxLength")),
        ),
        (
            from(text().min_length(5)).min_length(4).build(),
            (DefinitionErrorKind::FacetTooWide, Some("minLength-valid-restriction")),
        ),
        (
            short.restrict().min_length(6).build(),
            (DefinitionErrorKind::FacetConflict, Some("minLength-less-than-equal-to-maxLength")),
        ),
        (
            short.restrict().max_length(6).build(),
            (DefinitionErrorKind::FacetTooWide, Some("maxLength-valid-restriction")),
        ),
        (
            text().enumeration([" a"]).build(),
            (DefinitionErrorKind::FacetValue, Some("enumeration-valid-restriction")),
        ),
        (
            text().white_space(WhiteSpace::Replace).build(),
            (DefinitionErrorKind::FacetTooWide, Some("whiteSpace-valid-restriction")),
        ),
        (
            few.restrict().total_digits(5).build(),
            (DefinitionErrorKind::FacetTooWide, Some("totalDigits-valid-restriction")),
        ),
        (
            few.restrict().fraction_digits(3).build(),
            (DefinitionErrorKind::FacetTooWide, Some("fractionDigits-valid-restriction")),
        ),
        (
            few.restrict().total_digits(1).build(),
            (DefinitionErrorKind::FacetConflict, Some("fractionDigits-totalDigits")),
        ),
        (number().total_digits(0).build(), (DefinitionErrorKind::FacetValue, None)),
        (
            from(Datatype::Date.restrict().explicit_timezone(ExplicitTimezone::Required))
                .explicit_timezone(ExplicitTimezone::Optional)
                .build(),
            (DefinitionErrorKind::FacetTooWide, Some("timezone-valid-restriction")),
        ),
        (Datatype::Integer.restrict().fraction_digits(1).build(), (DefinitionErrorKind::FacetFixed, None)),
        (text().fix(FacetKind::MaxLength).build(), (DefinitionErrorKind::FacetNotFixable, None)),
        (
            text().pattern("a").fix(FacetKind::Pattern).build(),
            (DefinitionErrorKind::FacetNotFixable, None),
        ),
        (text().pattern("(").build(), (DefinitionErrorKind::Pattern, None)),
        (text().assertion("$value >").build(), (DefinitionErrorKind::Assertion, Some("XPST0003"))),
        (text().assertion("$other").build(), (DefinitionErrorKind::Assertion, Some("XPST0008"))),
    ]
}

#[test]
fn a_broken_rule_has_its_kind_and_the_name_that_the_recommendation_gives_it() {
    for (place, (answer, expected)) in wrong_definitions().into_iter().chain(wrong_bounds()).enumerate() {
        let error = answer.unwrap_err();
        assert_eq!((error.kind(), error.code()), expected, "in row {place}");
        assert!(error.is_violation(), "in row {place}");
    }
}

#[test]
fn an_error_has_the_number_of_the_part_and_the_byte_at_fault() {
    let token = || Datatype::Token.restrict();
    let of_union = SimpleType::union_of([Datatype::Date, Datatype::AnyAtomicType]).map_err(|error| (error.index(), error.position()));
    assert_eq!(of_union.err(), Some((Some(1), None)));
    for (step, expected) in [
        (token().pattern("a").pattern("b)"), (Some(1), Some(1))),
        (Datatype::Integer.restrict().enumeration(["1"]).enumeration(["2", "3x"]), (Some(2), Some(1))),
        (token().assertion("true()").assertion("1 +"), (Some(1), Some(3))),
        (Datatype::Date.restrict().max_inclusive("2002-02-30"), (None, Some(8))),
        (token().min_length(2).max_length(1), (None, None)),
    ] {
        let error = step.build().unwrap_err();
        assert_eq!((error.index(), error.position()), expected, "{error}");
    }
}

#[test]
fn the_form_of_a_literal_is_enough_for_a_pattern_an_offset_and_the_length_of_a_list() {
    let far = "99999999999-01-01";
    let day = built(Datatype::Date.restrict().pattern("[0-9-]*").explicit_timezone(ExplicitTimezone::Prohibited));
    assert_eq!(day.validate(far), Ok(()));
    assert_eq!(day.validate("99999999999-01-01Z").unwrap_err().facet(), Some(FacetKind::Pattern));
    let names = built(list_of(Datatype::QName).restrict().min_length(1).max_length(2));
    assert_eq!(names.validate("p:a q:a"), Ok(()));
    for context in [&Context::partial(), &Context::new()] {
        assert_eq!(names.validate_in("p:a q:a p:b", context).unwrap_err().facet(), Some(FacetKind::MaxLength));
    }
    let days = built(list_of(Datatype::Date).restrict().length(2));
    assert_eq!(days.validate(&[far, far].join(" ")), Ok(()));
}

#[test]
fn a_restriction_with_a_stricter_white_space_refuses_what_that_would_change() {
    let line = built(Datatype::String.restrict().white_space(WhiteSpace::Replace));
    assert_eq!((line.validate(" a  b "), line.validate("a\tb").is_err()), (Ok(()), true));
    assert_eq!(line.normalize_white_space("a\tb"), "a b");
    let words = built(line.restrict().white_space(WhiteSpace::Collapse));
    assert!([" a", "a  b", "a "].into_iter().all(|literal| words.validate(literal).is_err()));
    assert_eq!(words.normalize_white_space(" a \n b "), "a b");
    // An item of a list ends at every whitespace, whatever its datatype allows.
    let texts = list_of(Datatype::String);
    let error = texts.validate("a\tb").unwrap_err();
    assert_eq!((error.kind(), error.position(), error.simple_type()), (ErrorKind::Lexical, Some(1), &texts));
    assert_eq!(texts.normalize_white_space("a\tb"), "a b");
}

#[test]
fn a_pattern_refuses_a_text_and_no_value_that_has_another_literal() {
    let postcode = built(Datatype::Token.restrict().pattern("[0-9]{5}"));
    let text = |text: &str| Datatype::Token.parse(text).unwrap();
    assert_eq!(postcode.contains(&text("1234 AB")), Ok(false));
    assert_eq!(postcode.contains(&text("10115")), Ok(true));
    // `12.50` is a literal of the value, although its canonical text is `12.5`.
    let price = built(Datatype::Decimal.restrict().pattern(r"[0-9]+\.[0-9]{2}"));
    let value = price.parse("12.50").unwrap();
    assert_ne!(price.contains(&value), Ok(false));
    let kind = |error: Error| (error.kind(), error.is_violation());
    assert_eq!(price.canonical_text(&value).map_err(kind), Err((ErrorKind::NoCanonicalForm, false)));
    assert_eq!(price.canonicalize("12.50").map_err(kind), Err((ErrorKind::NoCanonicalForm, false)));
}

#[test]
fn a_name_for_an_entity_in_a_definition_needs_no_declaration() {
    let logo = "logo".parse::<NcName>().unwrap();
    for base in [
        SimpleType::from(Datatype::Entity),
        list_of(Datatype::Entity),
        union_of(&[Datatype::Entity]),
        union_of(&[Datatype::Integer, Datatype::Entity]),
    ] {
        for context in [&Context::partial(), &Context::new()] {
            let of_literal = built(base.restrict_in(context).enumeration(["logo"]));
            let of_value = built(base.restrict_in(context).enumeration([&logo]));
            assert_eq!(of_literal.facets().enumeration(), of_value.facets().enumeration(), "{base}");
        }
    }
}

#[test]
fn a_definition_has_the_fundamental_facets_that_section_4_2_gives_it() {
    let row = |simple_type: SimpleType| (simple_type.ordered(), simple_type.bounded(), simple_type.cardinality(), simple_type.numeric());
    let some = |ordered, bounded, cardinality, numeric| (Some(ordered), Some(bounded), Some(cardinality), Some(numeric));
    let (finite, infinite) = (Cardinality::Finite, Cardinality::CountablyInfinite);
    let percentage = built(Datatype::Integer.restrict().min_inclusive(0).max_inclusive(100));
    assert_eq!(row(percentage), some(Ordered::Total, true, finite, true));
    assert_eq!(
        row(built(Datatype::Integer.restrict().min_inclusive(0))),
        some(Ordered::Total, false, infinite, true)
    );
    assert_eq!(row(built(Datatype::Token.restrict().max_length(3))), some(Ordered::False, false, finite, false));
    assert_eq!(
        row(built(Datatype::Date.restrict().pattern(".*Z"))),
        some(Ordered::Partial, false, infinite, false)
    );
    assert_eq!(row(list_of(Datatype::Byte)), some(Ordered::False, false, infinite, false));
    assert_eq!(
        row(built(list_of(Datatype::Byte).restrict().length(2))),
        some(Ordered::False, false, finite, false)
    );
    assert_eq!(row(union_of(&[Datatype::Byte, Datatype::Short])), some(Ordered::Total, true, finite, true));
    assert_eq!(
        row(union_of(&[Datatype::Integer, Datatype::Date])),
        some(Ordered::Partial, false, infinite, false)
    );
}

#[test]
fn two_definitions_built_alike_are_two_datatypes() {
    let percentage = || built(Datatype::Integer.restrict().min_inclusive(0).max_inclusive(100));
    let (one, other) = (percentage(), percentage());
    assert_eq!((one == one.clone(), one == other), (true, false));
    assert_eq!(HashSet::from([one.clone(), one.clone(), other]).len(), 2);
    // They have the same values all the same.
    assert_eq!(one.parse("7"), percentage().parse("+7"));
    assert_eq!((one.nearest_built_in(), one.base_type()), (Datatype::Integer, Some(Datatype::Integer.into())));
}

#[test]
fn a_definition_has_the_name_that_it_is_given() {
    let day = built(Datatype::Date.restrict().min_inclusive("2002-01-01"));
    assert_eq!(day.expanded_name(), None);
    let named = day.named("http://example.org/", "day").unwrap();
    assert_eq!((named.to_string().as_str(), named == day), ("{http://example.org/}day", false));
    assert_eq!(day.named("", "day").unwrap().to_string(), "day");
    let name = named
        .expanded_name()
        .map(|name| (name.namespace().map(String::from), name.local_part().to_owned()));
    assert_eq!(name, Some((Some(String::from("http://example.org/")), String::from("day"))));
    assert_eq!(built(named.restrict()).expanded_name(), None);
    // An error of the datatype names it.
    assert_eq!(*named.validate("2001-01-01").unwrap_err().simple_type(), named);
}

#[test]
fn a_definition_is_derived_from_the_chain_of_its_base_types() {
    let percentage = built(Datatype::UnsignedByte.restrict().max_inclusive(100));
    let discount = built(percentage.restrict().max_inclusive(50));
    assert!(discount.is_derived_from(&percentage) && discount.is_derived_from(Datatype::UnsignedByte));
    assert!(discount.is_derived_from(Datatype::Integer) && discount.is_derived_from(Datatype::AnySimpleType));
    assert!(!discount.is_derived_from(&discount) && !percentage.is_derived_from(&discount));
    for made in [list_of(&percentage), SimpleType::union_of([&percentage]).unwrap()] {
        assert!(made.is_derived_from(Datatype::AnySimpleType));
        assert!(!made.is_derived_from(&percentage) && !made.is_derived_from(Datatype::AnyAtomicType));
    }
}
