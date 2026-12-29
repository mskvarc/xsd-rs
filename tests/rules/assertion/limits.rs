//! What a test may cost, and what is reported when nobody can tell whether it holds.

use crate::{
    assertion::{answer, asserted, test},
    definition::{list_of, union_of},
    facet::{built, refusal},
};
use std::thread;
use xsd_rs::{
    Context,
    Datatype,
    Error,
    SimpleType,
    TypedValue,
    Value,
    definition::{DefinitionError, DefinitionErrorKind, Limits, Restriction},
    error::{ErrorKind, Limit},
    facet::FacetKind,
};

/// A test that needs more steps than an assertion has.
const ENDLESS: &str = "every $i in 1 to 100000000 satisfies $i > 0";

/// The kind of an error, its limit, and whether it blames the literal or the value.
fn parts(error: &Error) -> (ErrorKind, Option<Limit>, bool) {
    (error.kind(), error.limit(), error.is_violation())
}

#[test]
fn ast_7_a_test_that_uses_up_its_budget_is_unsupported_and_not_false() {
    let one = Value::from(1);
    for expression in [ENDLESS, "not(every $i in 1 to 100000000 satisfies $i > 0)"] {
        let endless = asserted(Datatype::Integer, expression);
        for error in [
            endless.validate("1").unwrap_err(),
            endless.parse("1").unwrap_err(),
            endless.parse_typed("1").unwrap_err(),
            endless.canonicalize("1").unwrap_err(),
            endless.contains(&one).unwrap_err(),
            TypedValue::new(&endless, one.clone()).unwrap_err(),
            endless.canonical_text(&one).unwrap_err(),
        ] {
            assert_eq!(parts(&error), (ErrorKind::Unsupported, Some(Limit::AssertionBudget), false), "{expression}");
            assert_eq!((error.simple_type(), error.facet()), (&endless, None));
        }
    }
    let generous = Datatype::Integer.restrict().assertion("every $i in 1 to 1000 satisfies $i > 0");
    let refused = built(generous.clone().limits(Limits::new().assertion_steps(1_000)));
    assert_eq!([answer(&refused, "1"), answer(&built(generous), "1")], [Err(ErrorKind::Unsupported), Ok(true)]);
}

#[test]
fn ast_7_a_value_beyond_a_limit_of_the_crate_is_unsupported() {
    let year = "xs:date('9999999999-01-01') > xs:date('2002-10-10')";
    let digits = format!("$value * {} > 0", "7".repeat(5_000));
    let limit = |expression: &str| parts(&asserted(Datatype::Integer, expression).validate("1").unwrap_err());
    assert_eq!(limit(year), (ErrorKind::Unsupported, Some(Limit::Year), false));
    assert_eq!(limit(&digits), (ErrorKind::Unsupported, Some(Limit::AssertionDigits), false));
    // The specification asks for these errors, so the tests are false.
    for expression in ["$value div 0 > 0", "xs:dayTimeDuration('P1D') div 0 = xs:dayTimeDuration('P1D')"] {
        assert_eq!(answer(&asserted(Datatype::Integer, expression), "1"), Ok(false), "{expression}");
    }
}

#[test]
fn ast_7_a_test_that_is_false_decides_whatever_another_one_costs() {
    for tests in [[ENDLESS, "$value = 1"], ["$value = 1", ENDLESS]] {
        let both = built(tests.into_iter().fold(Datatype::Integer.restrict(), Restriction::assertion));
        assert_eq!([answer(&both, "2"), answer(&both, "1")], [Ok(false), Err(ErrorKind::Unsupported)], "{tests:?}");
        assert_eq!(both.contains(&Value::from(2)), Ok(false), "{tests:?}");
    }
    // Every other facet comes first, so the test costs nothing.
    let small = built(Datatype::Integer.restrict().max_inclusive(9).assertion(ENDLESS));
    assert_eq!(small.validate("10").unwrap_err().facet(), Some(FacetKind::MaxInclusive));
}

#[test]
fn ast_7_a_member_type_that_cannot_tell_ends_the_search() {
    let endless = asserted(Datatype::Integer, ENDLESS);
    let union = union_of([endless.clone(), Datatype::String.into()]);
    let error = union.validate("1").unwrap_err();
    assert_eq!((error.kind(), error.simple_type()), (ErrorKind::Unsupported, &endless));
    assert_eq!(*union.assess("a").unwrap().member_type(), Datatype::String);
    let error = list_of(&endless).validate("1 2").unwrap_err();
    assert_eq!((error.kind(), error.simple_type()), (ErrorKind::Unsupported, &endless));
}

#[test]
fn ast_7_an_item_that_no_member_type_surely_has_leaves_the_list_open() {
    let words = union_of([Datatype::Token, Datatype::String]);
    let value = Datatype::NmTokens.parse("a b").unwrap();
    let tokens = |item_type: &SimpleType| asserted(list_of(item_type), "every $item in $value satisfies $item instance of xs:token");
    // `xs:token` reads both items, and nobody can tell whether the assertion of the item type holds for them.
    let endless = asserted(words.clone(), ENDLESS);
    for error in [
        tokens(&endless).contains(&value).unwrap_err(),
        TypedValue::new(tokens(&endless), value.clone()).unwrap_err(),
        tokens(&endless).parse("a b").unwrap_err(),
    ] {
        assert_eq!(parts(&error), (ErrorKind::Unsupported, Some(Limit::AssertionBudget), false));
        assert_eq!((error.simple_type(), error.facet()), (&endless, None));
    }
    assert_eq!(tokens(&asserted(words, "true()")).contains(&value), Ok(true));
}

#[test]
fn ctx_2_a_limit_never_lets_a_name_pass_that_the_context_says_is_not_declared() {
    let context = Context::new().unparsed_entity("a").namespace("p", "http://example.org/");
    let hard = asserted(Datatype::Token, ENDLESS);
    // A name that is not declared leaves the answer to the next member type, and nobody can tell that of this one.
    for (datatype, declared, undeclared) in [(Datatype::Entity, "a", "zz"), (Datatype::QName, "p:a", "q:a")] {
        for name in [SimpleType::from(datatype), asserted(datatype, "true()"), union_of([datatype])] {
            let either = union_of([&name, &hard]);
            for simple_type in [&either, &union_of([&either]), &built(either.restrict().pattern(".*")), &list_of(&either)] {
                assert_eq!(simple_type.validate_in(declared, &context), Ok(()), "{simple_type}");
                let read = simple_type.parse_in(undeclared, &context).map(|_| ());
                assert_eq!(read.as_ref().map_err(parts), Err((ErrorKind::Unsupported, Some(Limit::AssertionBudget), false)));
                assert_eq!(simple_type.validate_in(undeclared, &context), read, "{undeclared} as {simple_type}");
                // Without a context the form of the name is enough, unless an assertion asks for the value of a `QName`.
                let is_enough = name.validate(undeclared).is_ok();
                assert_eq!(simple_type.validate(undeclared).is_ok(), is_enough, "{undeclared} as {simple_type}");
            }
        }
    }
    // The form of a literal shows that it is valid, also where its value is beyond a limit.
    let name_or_day = union_of([Datatype::Entity, Datatype::Date]);
    assert_eq!(name_or_day.parse_in("9999999999-01-01", &context).unwrap_err().limit(), Some(Limit::Year));
    assert_eq!(name_or_day.validate_in("9999999999-01-01", &context), Ok(()));
    // A name that is refused for certain counts, whatever another item leaves open.
    let error = list_of(&name_or_day).validate_in("9999999999-01-01 zz", &context).unwrap_err();
    assert_eq!((error.kind(), error.item_range()), (ErrorKind::Undeclared, Some(17..19)));
    let names = list_of(Datatype::QName);
    let error = names.validate_in("u:a q:a", &Context::partial().namespace("q", "")).unwrap_err();
    assert_eq!((error.kind(), error.item_range()), (ErrorKind::Undeclared, Some(4..7)));
}

#[test]
fn cost_6_each_item_of_a_list_has_a_budget_of_its_own() {
    // One item takes about a hundred steps, so all of them take more than an assertion has.
    let item = Datatype::Integer.restrict().assertion("every $i in 1 to 50 satisfies $i ne $value");
    let list = list_of(built(item.limits(Limits::new().assertion_steps(300))));
    let literal = vec!["99"; 1_000].join(" ");
    assert_eq!(list.validate(&literal), Ok(()));
    let error = list.validate(&format!("{literal} 7")).unwrap_err();
    assert_eq!((error.facet(), error.item_range()), (Some(FacetKind::Assertions), Some(3_000..3_001)));
    // An assertion of the list has one budget for all of its items.
    let whole = |literal: &str| {
        let step = list_of(Datatype::Integer).restrict().assertion("every $i in $value satisfies $i > 0");
        answer(&built(step.limits(Limits::new().assertion_steps(1_000))), literal)
    };
    assert_eq!([whole("1 2 3"), whole(&literal)], [Ok(true), Err(ErrorKind::Unsupported)]);
}

#[test]
fn cost_6_a_choice_between_quoted_texts_takes_steps_for_the_text_and_not_for_each_match() {
    let quoted = r#"string-length(replace($value, '"[^"]*"|''[^'']*''', 'x')) = 5000"#;
    let pairs = r#""ab"'cd'"#.repeat(2_500);
    assert_eq!(answer(&asserted(Datatype::String, quoted), &pairs), Ok(true));
    // Each `<` starts a way that reads up to the end of the text, because no `>` ends it.
    let open = "string-length(replace($value, '<[^>]*>|&[a-z]+;', 'x')) = 5000";
    assert_eq!(answer(&asserted(Datatype::String, open), &"<&a;".repeat(10_000)), Err(ErrorKind::Unsupported));
}

#[test]
fn a_test_can_compare_each_item_of_a_long_list_with_the_next_one() {
    let ascending = asserted(
        list_of(Datatype::Integer),
        "every $i in 2 to count($value) satisfies $value[$i - 1] lt $value[$i]",
    );
    let literal = |last: &str| {
        let numbers = (0..50_000).map(|number| number.to_string()).chain([last.to_owned()]);
        numbers.collect::<Vec<_>>().join(" ")
    };
    assert_eq!(answer(&ascending, &literal("50000")), Ok(true));
    assert_eq!(answer(&ascending, &literal("49999")), Ok(false));
}

/// Tests with their deepest part in the middle, which take the most of the stack for each level.
const NESTED: [(&str, &str); 3] = [("1 eq (", ")"), ("deep-equal(1, ", ")"), ("not(1 = (", "))")];

/// The test with so many constructs inside each other.
fn nested((before, behind): (&str, &str), levels: usize) -> String {
    format!("{}1{}", before.repeat(levels), behind.repeat(levels))
}

/// As many unions around a datatype as this test around them allows, or as many as there can be without a test. A mixed series
/// has one list among the unions, and a restriction around every third one.
fn wrapped(innermost: &SimpleType, is_mixed: bool, around: Option<&str>) -> SimpleType {
    let mut datatype = innermost.clone();
    for level in 1.. {
        let next = match level {
            20 if is_mixed => SimpleType::list_of(&datatype),
            _ if is_mixed && level % 3 == 0 => SimpleType::union_of([&datatype]).and_then(|union| union.restrict().pattern("[^x]*").build()),
            _ => SimpleType::union_of([&datatype]),
        };
        let fits = |next: &SimpleType| around.is_none_or(|around| next.restrict().assertion(test(around)).build().is_ok());
        match next {
            Ok(next) if fits(&next) => datatype = next,
            Ok(_) => break,
            Err(error) => {
                assert_eq!((error.kind(), error.limit()), (DefinitionErrorKind::Unsupported, Some(Limit::Nesting)));
                break;
            }
        }
    }
    around.map_or(datatype.clone(), |around| asserted(&datatype, around))
}

/// Asserts that every operation on a literal and on its value ends with an answer.
fn assert_answers(datatype: &SimpleType, literal: &str, value: &Value) {
    let limits = [
        datatype.validate(literal).err(),
        datatype.parse_typed(literal).err(),
        datatype.canonicalize(literal).err(),
        datatype.contains(value).err(),
        TypedValue::new(datatype, value.clone()).err(),
        datatype.canonical_text(value).err(),
    ];
    assert!(limits.iter().flatten().all(|error| error.limit() != Some(Limit::Nesting)), "{limits:?}");
}

#[test]
fn cost_7_unions_around_an_assertion_leave_a_part_of_one_mebibyte_to_the_caller() {
    // The main thread of a program on Windows has 1024 KiB, and 300 of them are left for the caller.
    let small_stack = thread::Builder::new().stack_size((1_024 - 300) << 10);
    let check = || {
        for construct in NESTED {
            for levels in [1, 15, 30] {
                let expression = nested(construct, levels);
                let tested = asserted(Datatype::Integer, &expression);
                for is_mixed in [false, true] {
                    let value = Value::from(1);
                    assert_answers(&wrapped(&tested, is_mixed, None), "1", &value);
                    assert_answers(&wrapped(&Datatype::Integer.into(), is_mixed, Some(&expression)), "1", &value);
                }
            }
        }
        // The compiler of a regular expression takes the most, and the budget ends it before its result gets large.
        let pattern = format!(r"{}[^\w\s]{{2,}}{}", "(a|b".repeat(12), "c|d){2,}".repeat(12));
        let compiled = format!("matches(string($value[1]), concat('{pattern}', ''))");
        let text = Datatype::String.parse("a").unwrap();
        let tested = asserted(Datatype::String, &compiled);
        for datatype in [
            wrapped(&tested, false, None),
            wrapped(&Datatype::String.into(), false, Some(&compiled)),
            wrapped(&Datatype::String.into(), true, Some(&compiled)),
        ] {
            assert_eq!(datatype.validate("a").unwrap_err().limit(), Some(Limit::PatternSize));
            assert_eq!(datatype.contains(&text).unwrap_err().limit(), Some(Limit::PatternSize));
        }
    };
    small_stack.spawn(check).unwrap().join().unwrap();
}

#[test]
fn cost_7_the_levels_of_unions_lists_and_a_test_count_together() {
    // The number is a level of the test, and so is each `not`.
    let deep = |levels: usize| format!("{}1{}", "not(".repeat(levels - 1), ")".repeat(levels - 1));
    let unions = |base: SimpleType, count: usize| (0..count).try_fold(base, |inner, _| SimpleType::union_of([inner]));
    let integer = || SimpleType::from(Datatype::Integer);
    let limit = |error: DefinitionError| (error.kind(), error.facet(), error.limit());
    let beyond = (DefinitionErrorKind::Unsupported, None, Some(Limit::Nesting));
    let by_test = (DefinitionErrorKind::Unsupported, Some(FacetKind::Assertions), Some(Limit::Nesting));
    let alone = |levels| integer().restrict().assertion(test(&deep(levels))).build();
    assert!(alone(64).is_ok());
    assert_eq!(alone(65).map_err(limit).err(), Some(by_test));
    let around = |levels| unions(integer(), 20).unwrap().restrict().assertion(test(&deep(levels))).build();
    assert!(around(44).is_ok());
    assert_eq!(around(45).map_err(limit).err(), Some(by_test));
    let below = |levels| unions(asserted(integer(), &deep(levels)), 20);
    assert!(below(44).is_ok());
    assert_eq!(below(45).map_err(limit).err(), Some(beyond));
    let list = |count| unions(list_of(asserted(integer(), &deep(40))), count);
    assert!(list(23).is_ok());
    assert_eq!(list(24).map_err(limit).err(), Some(beyond));
    // Without an assertion only the number of definitions below each other counts.
    assert!(unions(integer(), 256).is_ok());
    // A restriction adds nothing to the stack, so it only counts as a definition.
    let mut restricted = asserted(integer(), &deep(64));
    for _ in 0..255 {
        restricted = restricted.restrict().build().unwrap();
    }
    assert_eq!(restricted.restrict().build().map_err(limit).err(), Some(beyond));
}

#[test]
fn cost_9_a_test_has_a_largest_length_when_the_limits_set_one() {
    // The test has 17 characters, of which one takes two bytes.
    let test = "$value != 'é'    ";
    assert_eq!(test.len(), 18);
    let within = |bytes: u64| Datatype::String.restrict().assertion(test).limits(Limits::new().assertion_test_length(bytes));
    assert!(built(within(18)).validate("a").is_ok());
    for bytes in [0, 17] {
        let error = refusal(within(bytes));
        assert_eq!(
            (error.kind(), error.limit()),
            (DefinitionErrorKind::Unsupported, Some(Limit::AssertionTestLength))
        );
        assert_eq!(
            (error.facet(), error.position(), error.is_violation()),
            (Some(FacetKind::Assertions), None, false)
        );
    }
    // A longer test is not read, so its faults are not found.
    let faulty = Datatype::String.restrict().assertion("true(").limits(Limits::new().assertion_test_length(4));
    assert_eq!(refusal(faulty).limit(), Some(Limit::AssertionTestLength));
    // The place among the assertions of the step says which one it is.
    let second = Datatype::String
        .restrict()
        .assertion("1")
        .assertion("1 = 1")
        .limits(Limits::new().assertion_test_length(1));
    assert_eq!(refusal(second).index(), Some(1));
}

#[test]
fn cost_9_a_test_has_any_length_by_default() {
    let long = format!("true(){}", " ".repeat(1 << 20));
    assert!(built(Datatype::String.restrict().assertion(long)).validate("a").is_ok());
}
