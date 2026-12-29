//! Which datatype and which facet an error names.

use crate::{
    definition::{list_of, union_of},
    facet::{built, names, refusal},
};
use std::ops::Range;
use xsd_rs::{
    Context,
    Datatype,
    Error,
    SimpleType,
    TypedValue,
    Value,
    definition::Restriction,
    error::ErrorKind,
    facet::{ExplicitTimezone, FacetKind, WhiteSpace},
    numeric::Double,
};

/// The datatype that refused, the kind, the facet, the place of the fault and that of the item of a list.
type Parts = (SimpleType, ErrorKind, Option<FacetKind>, Option<usize>, Option<Range<usize>>);

/// The parts of an error.
fn parts(error: &Error) -> Parts {
    (error.simple_type().clone(), error.kind(), error.facet(), error.position(), error.item_range())
}

#[test]
fn err_7_lists_and_unions_are_looked_into_and_restrictions_are_not() {
    let percentage = built(Datatype::Integer.restrict().min_inclusive(0).max_inclusive(100));
    let share = percentage.named("http://example.org/", "share").unwrap();
    let odd = built(share.restrict().pattern(".*[13579]"));
    let lexical = |simple_type: &SimpleType, position, item| (simple_type.clone(), ErrorKind::Lexical, None, position, item);
    let facet = |simple_type: &SimpleType, facet, item| (simple_type.clone(), ErrorKind::Facet, Some(facet), None, item);
    // A restriction is named itself, also when a rule of a base type refused.
    for simple_type in [&percentage, &share, &odd] {
        assert_eq!(parts(&simple_type.validate("many").unwrap_err()), lexical(simple_type, Some(0), None));
        assert_eq!(
            parts(&simple_type.validate("101").unwrap_err()),
            facet(simple_type, FacetKind::MaxInclusive, None)
        );
    }
    let union = union_of([share.clone(), Datatype::Date.into()]);
    let list = list_of(&union);
    let pair = built(list.restrict().length(2));
    // An item of a list, and the union when no member type accepts it.
    assert_eq!(
        parts(&list_of(&share).validate("1 101").unwrap_err()),
        facet(&share, FacetKind::MaxInclusive, Some(2..5))
    );
    for simple_type in [&list, &pair] {
        assert_eq!(parts(&simple_type.validate("1 101").unwrap_err()), lexical(&union, None, Some(2..5)));
        assert_eq!(parts(&simple_type.validate("1  2").unwrap_err()), lexical(simple_type, Some(2), None));
    }
    assert_eq!(parts(&pair.validate("1").unwrap_err()), facet(&pair, FacetKind::Length, None));
    let narrow = built(union.restrict().pattern("[0-9]*"));
    assert_eq!(parts(&narrow.validate("101").unwrap_err()), lexical(&narrow, None, None));
    assert_eq!(parts(&narrow.validate("2002-10-10").unwrap_err()), facet(&narrow, FacetKind::Pattern, None));
}

#[test]
fn err_9_the_item_is_the_one_of_a_list_that_is_refused() {
    let numbers = SimpleType::list_of(Datatype::Integer).unwrap();
    let percentage = Datatype::Integer.restrict().max_inclusive(100).build().unwrap();
    let percentages = SimpleType::list_of(percentage).unwrap();
    for (simple_type, literal, position, item) in [
        (&SimpleType::from(Datatype::Integer), "4x", Some(1), None),
        (&numbers, "10 4x 3", Some(4), Some(3..5)),
        (&numbers, "4x", Some(1), Some(0..2)),
        (&numbers, "10  3", Some(3), None),
        (&percentages, "10 25 165", None, Some(6..9)),
        (&Datatype::NmTokens.into(), "a  b", Some(2), None),
        (&Datatype::IdRefs.into(), "one é:b", Some(6), Some(4..8)),
    ] {
        let error = simple_type.validate(literal).unwrap_err();
        assert_eq!((error.position(), error.item_range()), (position, item), "{literal:?}");
        assert_eq!(simple_type.parse(literal).unwrap_err(), error, "{literal:?}");
    }
}

/// A facet and the step that gives it.
struct Given {
    /// The facet that the literal breaks.
    facet: FacetKind,
    /// Whether the first of two steps gives it. Two facets that exclude each other in one step need two of them.
    is_inherited: bool,
    /// What the step does.
    give: fn(Restriction<'_>) -> Restriction<'_>,
}

/// A facet that the second step gives.
fn own(facet: FacetKind, give: fn(Restriction<'_>) -> Restriction<'_>) -> Given {
    Given {
        facet,
        is_inherited: false,
        give,
    }
}

/// A facet that the first step gives.
fn inherited(facet: FacetKind, give: fn(Restriction<'_>) -> Restriction<'_>) -> Given {
    Given {
        is_inherited: true,
        ..own(facet, give)
    }
}

/// Asserts that a literal that breaks all of these facets is refused by the first one, and by the next one without it.
#[track_caller]
fn assert_order(datatype: impl Into<SimpleType>, literal: &str, order: &[Given]) {
    let datatype = datatype.into();
    for (place, first) in order.iter().enumerate() {
        let step = |base: &SimpleType, is_inherited| {
            let given = order[place..].iter().filter(|given| given.is_inherited == is_inherited);
            built(given.fold(base.restrict(), |step, given| (given.give)(step)))
        };
        let simple_type = step(&step(&datatype, true), false);
        for error in [simple_type.validate(literal).unwrap_err(), simple_type.parse(literal).unwrap_err()] {
            assert_eq!(error.facet(), Some(first.facet), "{literal:?} with the facets from {place} on");
        }
    }
}

#[test]
fn fac_14_the_first_facet_that_refuses_is_named() {
    let shortest = || inherited(FacetKind::MinLength, |step| step.min_length(2));
    let longest = || inherited(FacetKind::MaxLength, |step| step.max_length(4));
    let length = || own(FacetKind::Length, |step| step.length(3));
    // A text, whose length is checked on the literal.
    for (literal, other) in [(" ", shortest()), (" xxxx", longest())] {
        assert_order(
            Datatype::String,
            literal,
            &[
                own(FacetKind::WhiteSpace, |step| step.white_space(WhiteSpace::Collapse)),
                own(FacetKind::Pattern, |step| step.pattern("x*")),
                length(),
                other,
                own(FacetKind::Enumeration, |step| step.enumeration(["xxx"])),
                own(FacetKind::Assertions, |step| step.assertion("$value = 'xxx'")),
            ],
        );
    }
    // Octets and a list, whose length is checked on the value.
    for (literal, other) in [("0F", shortest()), ("0F0F0F0F0F", longest())] {
        assert_order(
            Datatype::HexBinary,
            literal,
            &[
                own(FacetKind::Pattern, |step| step.pattern("(0A)*")),
                length(),
                other,
                own(FacetKind::Enumeration, |step| step.enumeration(["0A0A0A"])),
                own(FacetKind::Assertions, |step| step.assertion("string($value) = '0A0A0A'")),
            ],
        );
    }
    for (literal, other) in [("2", shortest()), ("2 2 2 2 2", longest())] {
        assert_order(
            list_of(Datatype::Integer),
            literal,
            &[
                own(FacetKind::Pattern, |step| step.pattern("[1 ]*")),
                length(),
                other,
                own(FacetKind::Enumeration, |step| step.enumeration(["1 1 1"])),
                own(FacetKind::Assertions, |step| step.assertion("$value = 1")),
            ],
        );
    }
    let bounds_above = [
        own(FacetKind::MaxInclusive, |step| step.max_inclusive(50)),
        inherited(FacetKind::MaxExclusive, |step| step.max_exclusive(100)),
    ];
    let bounds_below = [
        inherited(FacetKind::MinExclusive, |step| step.min_exclusive(-100)),
        own(FacetKind::MinInclusive, |step| step.min_inclusive(-50)),
    ];
    for (literal, [first, second]) in [("1234.567", bounds_above), ("-1234.567", bounds_below)] {
        assert_order(
            Datatype::Decimal,
            literal,
            &[
                own(FacetKind::Pattern, |step| step.pattern("[0-9]*")),
                own(FacetKind::Enumeration, |step| step.enumeration([12])),
                first,
                second,
                own(FacetKind::TotalDigits, |step| step.total_digits(3)),
                own(FacetKind::FractionDigits, |step| step.fraction_digits(1)),
                own(FacetKind::Assertions, |step| step.assertion("$value = 12")),
            ],
        );
    }
    assert_order(
        Datatype::Date,
        "2010-01-01",
        &[
            own(FacetKind::Pattern, |step| step.pattern(".*Z")),
            own(FacetKind::ExplicitTimezone, |step| step.explicit_timezone(ExplicitTimezone::Required)),
            own(FacetKind::Enumeration, |step| step.enumeration(["2002-10-09Z"])),
            own(FacetKind::MaxInclusive, |step| step.max_inclusive("2002-10-10Z")),
        ],
    );
}

#[test]
fn fac_14_a_value_with_one_literal_is_refused_by_the_facet_that_refuses_the_literal() {
    const ENDLESS: &str = "every $i in 1 to 100000000 satisfies $i > 0";
    let list = list_of(Datatype::Token);
    let union = union_of([Datatype::Token, Datatype::String]);
    let step = |base: &SimpleType| base.restrict().pattern("[a-z ]*");
    for (base, restriction, literal) in [
        (&list, step(&list).max_length(1), "A B"),
        (&list, step(&list).assertion("count($value) = 1"), "A B"),
        (&list, step(&list).assertion(ENDLESS), "A B"),
        (&union, step(&union).assertion("$value = 'a'"), "A"),
        (&union, step(&union).assertion(ENDLESS), "A"),
        (&Datatype::Token.into(), Datatype::Token.restrict().pattern("[a-z ]*").assertion(ENDLESS), "A"),
    ] {
        let simple_type = built(restriction);
        let error = simple_type.parse(literal).unwrap_err();
        assert_eq!((error.kind(), error.facet()), (ErrorKind::Facet, Some(FacetKind::Pattern)), "{simple_type}");
        let error = TypedValue::new(&simple_type, base.parse(literal).unwrap()).unwrap_err();
        assert_eq!(
            (error.kind(), error.facet()),
            (ErrorKind::ValueSpace, Some(FacetKind::Pattern)),
            "{simple_type}"
        );
    }
    // A number has other literals than the one that the pattern refuses, so the refusal of the assertion decides.
    let odd = built(Datatype::Integer.restrict().pattern("0.*").assertion("$value mod 2 = 1"));
    let refusal = |number: i32| {
        let error = TypedValue::new(&odd, number).unwrap_err();
        (error.kind(), error.facet())
    };
    assert_eq!(refusal(2), (ErrorKind::ValueSpace, Some(FacetKind::Assertions)));
    assert_eq!(refusal(3), (ErrorKind::NoCanonicalForm, Some(FacetKind::Pattern)));
}

#[test]
fn fac_14_a_built_in_datatype_refuses_before_a_facet() {
    let small = built(Datatype::UnsignedByte.restrict().max_inclusive(100).pattern("[0-9]*"));
    let kind = |literal| {
        let error = small.validate(literal).unwrap_err();
        assert_eq!(*error.simple_type(), small);
        (error.kind(), error.facet())
    };
    assert_eq!(kind("300"), (ErrorKind::Lexical, None));
    assert_eq!(kind("-1"), (ErrorKind::Lexical, None));
    assert_eq!(kind("101"), (ErrorKind::Facet, Some(FacetKind::MaxInclusive)));
    assert_eq!(kind("+101"), (ErrorKind::Facet, Some(FacetKind::Pattern)));
    let error = Datatype::UnsignedByte.validate("300").unwrap_err();
    assert_eq!((error.kind(), error.facet()), (ErrorKind::Lexical, None));
    // The facets of the base types count as those of the last step do.
    let base = built(Datatype::Integer.restrict().max_inclusive(100));
    let even = built(base.restrict().pattern(".*[02468]"));
    assert_eq!(even.validate("101").unwrap_err().facet(), Some(FacetKind::Pattern));
}

#[test]
fn a_literal_that_a_pattern_refuses_is_invalid_whatever_its_value_is() {
    let year = built(Datatype::Date.restrict().pattern("[0-9]{4}-.*").min_inclusive("2000-01-01"));
    let far = "2147483648-01-01";
    assert_eq!(year.validate(far).unwrap_err().facet(), Some(FacetKind::Pattern));
    let open = built(Datatype::Date.restrict().min_inclusive("2000-01-01"));
    assert_eq!(open.validate(far).unwrap_err().kind(), ErrorKind::Unsupported);
    let plain = built(Datatype::Date.restrict().pattern("[0-9]*-.*"));
    assert_eq!(plain.validate(far), Ok(()));
    let name = built(Datatype::QName.restrict_in(&names()).enumeration(["p:gif"]).pattern("p:.*"));
    assert_eq!(name.validate("q:gif").unwrap_err().facet(), Some(FacetKind::Pattern));
    assert_eq!(name.validate("p:gif").unwrap_err().kind(), ErrorKind::NeedsContext);
}

/// A date and an instant that the crate has no value for.
const BEYOND: [&str; 2] = ["99999999999-01-01T00:00:00Z", "2000-01-01T00:00:00.1234567891Z"];

#[test]
fn err_2_a_restriction_accepts_what_its_base_type_does_whatever_the_value_is() {
    let stamp = Datatype::DateTimeStamp;
    let same = built(stamp.restrict().explicit_timezone(ExplicitTimezone::Required));
    for simple_type in [built(stamp.restrict()), built(stamp.restrict().pattern(".*")), built(same.restrict())] {
        for literal in BEYOND {
            assert_eq!(stamp.validate(literal), Ok(()), "{literal:?}");
            assert_eq!(simple_type.validate(literal), Ok(()), "{literal:?}");
            assert_eq!(simple_type.parse(literal).unwrap_err().kind(), ErrorKind::Unsupported, "{literal:?}");
        }
        let error = simple_type.validate("2000-01-01T00:00:00").unwrap_err();
        assert_eq!((error.kind(), error.facet()), (ErrorKind::Lexical, None));
    }
}

#[test]
fn err_2_the_end_of_a_literal_decides_about_the_offset() {
    let step = |datatype: Datatype, timezone| built(datatype.restrict().explicit_timezone(timezone));
    // Each with a year beyond the limit where there is one, and a text that is close to an offset.
    for (datatype, local) in [
        (Datatype::DateTime, "99999999999-01-01T00:00:00"),
        (Datatype::DateTime, "2000-01-01T00:00:00.1234567891"),
        (Datatype::Time, "12:00:00"),
        (Datatype::Time, "12:00:00.1234567891"),
        (Datatype::Date, "99999999999-10-10"),
        (Datatype::GYearMonth, "-99999999999-10"),
        (Datatype::GYear, "-99999999999"),
        (Datatype::GYear, "-0001"),
        (Datatype::GMonthDay, "--10-10"),
        (Datatype::GDay, "---10"),
        (Datatype::GMonth, "--10"),
    ] {
        let (required, prohibited) = (step(datatype, ExplicitTimezone::Required), step(datatype, ExplicitTimezone::Prohibited));
        assert_eq!(prohibited.validate(local), Ok(()), "{local:?} as {datatype}");
        let refused = |simple_type: &SimpleType, literal: &str| {
            for error in [simple_type.validate(literal).unwrap_err(), simple_type.parse(literal).unwrap_err()] {
                assert_eq!(
                    (error.kind(), error.facet()),
                    (ErrorKind::Facet, Some(FacetKind::ExplicitTimezone)),
                    "{literal:?} as {datatype}"
                );
            }
        };
        refused(&required, local);
        for offset in ["Z", "+01:00", "-14:00"] {
            let literal = [local, offset].concat();
            assert_eq!(required.validate(&literal), Ok(()), "{literal:?} as {datatype}");
            refused(&prohibited, &literal);
        }
    }
    // A facet that has to know the value leaves the answer open, and only behind those that need no value.
    let year = Datatype::DateTime.restrict().explicit_timezone(ExplicitTimezone::Prohibited);
    let year = built(year.min_inclusive("2000-01-01T00:00:00"));
    assert_eq!(year.validate("99999999999-01-01T00:00:00").unwrap_err().kind(), ErrorKind::Unsupported);
    assert_eq!(year.validate(BEYOND[0]).unwrap_err().facet(), Some(FacetKind::ExplicitTimezone));
}

#[test]
fn err_2_the_number_of_items_decides_about_the_length_of_a_list() {
    let far = "99999999999-01-01";
    let days = list_of(Datatype::Date);
    let most = built(days.restrict().max_length(3));
    assert_eq!(most.validate(&[far; 3].join(" ")), Ok(()));
    assert_eq!(most.validate(""), Ok(()));
    let least = built(days.restrict().min_length(1));
    assert_eq!(least.validate(far), Ok(()));
    assert_eq!(least.validate("").unwrap_err().facet(), Some(FacetKind::MinLength));
    let ends = built(most.restrict().enumeration(["2002-10-10"]));
    assert_eq!(ends.validate(far).unwrap_err().kind(), ErrorKind::Unsupported);
    for simple_type in [&most, &ends] {
        let literal = [far; 4].join(" ");
        assert_eq!(simple_type.validate(&literal).unwrap_err().facet(), Some(FacetKind::MaxLength));
        assert_eq!(simple_type.parse(&literal).unwrap_err().facet(), Some(FacetKind::MaxLength));
    }
}

#[test]
fn ctx_2_an_undeclared_name_is_refused_and_not_the_length_of_its_list() {
    let nothing = Context::new();
    let mixed = union_of([Datatype::Integer, Datatype::Entity]);
    for (list, item) in [(list_of(Datatype::QName), "q:a"), (list_of(Datatype::Entity), "logo"), (list_of(mixed), "logo")] {
        let short = built(list.restrict().min_length(1).max_length(5));
        for count in 1..=6 {
            let literal = vec![item; count].join(" ");
            let refusal = |context: &Context<'_>| {
                let error = short.validate_in(&literal, context).err()?;
                Some((error.kind(), error.facet(), error.item_range()))
            };
            // Too many names are too many in every context.
            let too_long = (count > 5).then_some((ErrorKind::Facet, Some(FacetKind::MaxLength), None));
            assert_eq!(refusal(&Context::partial()), too_long, "{count} of {item}");
            let undeclared = Some((ErrorKind::Undeclared, None, Some(0..item.len())));
            assert_eq!(refusal(&nothing), too_long.or(undeclared), "{count} of {item}");
        }
        assert_eq!(short.parse(item).unwrap_err().kind(), ErrorKind::NeedsContext, "{item}");
    }
}

#[test]
fn rel_6_a_facet_compares_by_equality_and_identity() {
    let zero = built(Datatype::Double.restrict().enumeration(["-0", "NaN"]));
    assert!(["0", "-0", "NaN"].into_iter().all(|literal| zero.validate(literal).is_ok()));
    let noon = built(Datatype::Time.restrict().max_inclusive("12:00:00Z"));
    assert_eq!(noon.validate("13:00:00+01:00"), Ok(()));
    assert!(refusal(Datatype::Time.restrict().min_inclusive("12:00:01Z").max_inclusive("13:00:00+01:00")).is_violation());
}

/// The reason of the refusal of a literal, as a caller ends a sentence with it.
fn reason(simple_type: &SimpleType, literal: &str) -> String {
    simple_type.validate(literal).unwrap_err().reason().to_string()
}

#[test]
fn err_10_the_reason_of_a_facet_says_its_rule_in_words() {
    let number = || Datatype::Decimal.restrict();
    let text = || Datatype::Token.restrict();
    let day = || Datatype::Date.restrict();
    for (restriction, literal, expected) in [
        (number().max_inclusive("100.0"), "101", "the largest value is 100"),
        (number().max_exclusive(100), "100", "every value is below 100"),
        (number().min_inclusive("-0.5"), "-1", "the smallest value is -0.5"),
        (number().min_exclusive(0), "0", "every value is above 0"),
        (number().total_digits(3), "1.234", "the number of digits has to be at most 3"),
        (number().fraction_digits(2), "1.234", "the number of digits after the point has to be at most 2"),
        (text().length(5), "1234", "the number of characters has to be 5"),
        (text().min_length(2), "a", "the number of characters has to be at least 2"),
        (text().max_length(3), "abcd", "the number of characters has to be at most 3"),
        (day().max_inclusive("2030-12-31"), "2031-01-01", "the largest value is 2030-12-31"),
        (
            day().explicit_timezone(ExplicitTimezone::Required),
            "2002-10-10",
            "a time zone offset is required",
        ),
        (
            day().explicit_timezone(ExplicitTimezone::Prohibited),
            "2002-10-10Z",
            "a time zone offset is not allowed",
        ),
        (number().enumeration([1, 2]), "3", "the value is neither `1` nor `2`"),
        (text().pattern("[0-9]{5}"), "1234", "the literal does not match the pattern `[0-9]{5}`"),
    ] {
        assert_eq!(reason(&built(restriction), literal), expected);
    }
    // The bound of a base type counts as that of the last step does, and the value has the same reason as its literal.
    let percentage = built(Datatype::Integer.restrict().max_inclusive(100));
    let even = built(percentage.restrict().pattern("[0-9]*[02468]"));
    assert_eq!(reason(&even, "102"), "the largest value is 100");
    let error = TypedValue::new(&even, 102).unwrap_err();
    assert_eq!((error.kind(), error.reason().to_string()), (ErrorKind::ValueSpace, reason(&even, "102")));
    let word = built(Datatype::Token.restrict().pattern("[a-z]*"));
    let error = TypedValue::new(&word, Datatype::Token.parse("A").unwrap()).unwrap_err();
    assert_eq!(error.reason().to_string(), "the value does not match the pattern `[a-z]*`");
}

#[test]
fn err_10_a_long_bound_is_cut_with_a_mark() {
    let digits = "7".repeat(100_000);
    let large = built(Datatype::Integer.restrict().max_inclusive(digits.as_str()));
    assert_eq!(reason(&large, &"8".repeat(100_000)), format!("the largest value is {}…", "7".repeat(100)));
}

#[test]
fn err_10_the_reason_of_a_union_is_about_its_member_types() {
    let size = union_of([Datatype::Integer, Datatype::Boolean]);
    let limited = built(size.restrict().pattern("[0-9]+|true|x"));
    for union in [&size, &limited] {
        assert_eq!(reason(union, "x"), "no member type of the union accepts the literal");
        let error = TypedValue::new(union, Datatype::Date.parse("2002-10-10").unwrap()).unwrap_err();
        assert_eq!(error.reason().to_string(), "no member type of the union has the value");
    }
    assert_eq!(reason(&list_of(&size), "1 x"), "no member type of the union accepts the literal");
    assert_eq!(reason(&limited, "false"), "the literal does not match the pattern `[0-9]+|true|x`");
}

#[test]
fn err_10_a_value_whose_canonical_representation_reads_as_another_one_says_so() {
    let one = Value::from(Double::new(1.0));
    let inner = built(union_of([Datatype::Float, Datatype::Double]).restrict().enumeration([one.clone()]));
    let outer = union_of([inner.clone(), Datatype::Date.into()]);
    for (union, expected) in [
        (&inner, "the canonical representation stands for a value that the enumeration does not have"),
        (&outer, "an earlier member type reads the canonical representation as another value"),
    ] {
        // The literal is an `xs:float`, and the enumerated value is an `xs:double`.
        assert_eq!(union.contains(&one), Ok(true));
        let error = union.canonical_text(&one).unwrap_err();
        assert_eq!((error.kind(), error.reason().to_string()), (ErrorKind::NoCanonicalForm, expected.to_owned()));
    }
}
