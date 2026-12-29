//! The limits for the work of a function call.

use crate::{
    definition::Limits,
    numeric::Decimal,
    xpath::{
        MAX_NESTING,
        item::Item,
        patterns::MAX_NESTING_WHILE_EVALUATED,
        sequence::Sequence,
        tests::{budget::least, result, result_with},
    },
};
use std::{
    format,
    string::String,
    thread,
    time::{Duration, Instant},
    vec,
};

#[test]
fn cost_6_no_function_builds_or_reads_more_than_the_budget_allows() {
    let long = Item::text("a".repeat(100_000)).shared();
    let of_long = |expression: &str| result_with(expression, long.reborrow().into(), &Limits::new());
    // Each of these would build gigabytes or take minutes.
    for expression in [
        "string-length(string-join(for $i in 1 to 100000 return $value, ''))",
        "string-length(string-join(for $i in 1 to 1000 return 'a', $value))",
        "for $i in 1 to 100000 return upper-case($value)",
        "for $i in 1 to 100000 return normalize-unicode(concat($value, '\u{fdfa}'), 'NFKD')",
        "for $i in 1 to 100000 return translate($value, 'a', 'b')",
        "for $i in 1 to 100000 return encode-for-uri(concat($value, ' '))",
        "for $i in 1 to 100000 return replace($value, 'a', '$0$0$0$0$0$0$0$0$0$0')",
        "replace($value, 'a', string-join(for $i in 1 to 100000 return '$1', ''))",
        "for $i in 1 to 100000 return tokenize($value, 'a')",
        "for $i in 1 to 100000 return string-to-codepoints($value)",
        "every $i in 1 to 100000 satisfies contains($value, 'a')",
        "every $i in 1 to 100000 satisfies matches($value, 'a$')",
        "every $i in 1 to 100000 satisfies not(matches('a', concat('b', $i)))",
        "every $i in 1 to 100000 satisfies matches(concat('a', $i), '^(a)[0-9]+|\\1b$')",
        "codepoints-to-string(for $i in 1 to 100000000 return 97)",
        "string-join(for $i in 1 to 100000000 return 'a', '')",
        "reverse(1 to 100000000)",
        "index-of(1 to 100000000, 0)",
        "deep-equal(1 to 100000000, 1 to 100000000)",
        // Each search reads up to the end of the text, because a `b` could follow.
        "tokenize($value, 'a.*b|a')",
        "matches($value, '(a*)*\\1b')",
    ] {
        assert_eq!(of_long(expression), "AssertionBudget", "{expression}");
    }
    // A single search through the same text fits the budget.
    for (expression, expected) in [
        ("string-length(upper-case($value))", "(100000)"),
        ("matches($value, '^\\p{Ll}+$')", "(true)"),
        ("count(tokenize($value, 'aaaaaaaaaa'))", "(10001)"),
        ("string-length(replace($value, 'a', 'bc'))", "(200000)"),
    ] {
        assert_eq!(of_long(expression), expected, "{expression}");
    }
}

#[test]
fn cost_6_each_piece_of_a_replacement_takes_a_step_for_each_match() {
    let text = Sequence::from(Item::text("a".repeat(10)).shared());
    // The regular expression has no group, so all of these pieces are empty.
    let steps = |pieces: usize| {
        let expression = format!("replace($value, 'a', '{}')", "$1".repeat(pieces));
        least(Limits::assertion_steps, &expression, &text)
    };
    // The replacement text is read once, which costs a step for each 64 bytes.
    assert_eq!(steps(1_024) - steps(0), 10 * 1_024 + 2 * 1_024 / 64);
}

#[test]
fn cost_6_the_caller_sets_the_limits_of_regular_expressions() {
    let with = |expression: &str, limits: Limits| result_with(expression, Item::count(7).into(), &limits);
    let reference = "matches('abcdefghijklmnopqrstuvwxyzz', '(.)\\1')";
    assert_eq!(with(reference, Limits::new()), "(true)");
    assert_eq!(with(reference, Limits::new().assertion_backtracking_steps(100)), "AssertionBudget");
    // Expressions without a back-reference use none of these steps.
    assert_eq!(with("matches('ab', '(.)b')", Limits::new().assertion_backtracking_steps(0)), "(true)");
    let large = "matches('a', '^\\w{1,20}$')";
    assert_eq!(with(large, Limits::new()), "(true)");
    assert_eq!(with(large, Limits::new().pattern_size(64 << 10)), "PatternSize");
}

#[test]
fn cost_6_a_slow_regular_expression_uses_its_steps_up_within_seconds() {
    let (all, fewer) = (Limits::new(), Limits::new().assertion_steps(10_000));
    for (expression, unit, length, limits) in [
        ("matches('a', '()((\\1{1000}){1000}){10}')", "a", 1, &all),
        ("matches('a', '()((\\1{1000}){1000}){100}')", "a", 1, &all),
        ("matches('a', '((((){1000}){1000}){100})\\1')", "a", 1, &all),
        ("matches($value, '()\\1(a?){20000}c')", "a", 200, &all),
        ("matches($value, '()\\1[ab]*a[ab]{500}c')", "ab", 2_000, &all),
        // Without a back-reference a step pays for more work. Each search reads up to the end of the text.
        ("count(tokenize($value, 'b|a.*c'))", "ab", 10_000, &fewer),
        ("count(tokenize($value, 'x(..)*?c'))", "xxcz", 5_000, &fewer),
    ] {
        let value = Item::text(unit.repeat(length)).shared();
        let start = Instant::now();
        assert_eq!(result_with(expression, value.into(), limits), "AssertionBudget", "{expression}");
        // If some work were not paid for, this would take minutes. The bound is generous because the machine may be busy.
        assert!(start.elapsed() < Duration::from_secs(10), "{expression}: {:?}", start.elapsed());
    }
}

#[test]
fn cost_6_a_search_pays_for_what_it_reads_past_its_match() {
    let value = Sequence::from(Item::text("a".repeat(640)).shared());
    let steps = |letters: usize| {
        let expression = format!("count(tokenize($value, 'a(a{{{letters}}}b)?'))");
        least(Limits::assertion_steps, &expression, &value)
    };
    // The longest match has 65 bytes and not 63, so each of the first 577 searches pays for a second block of 64 bytes. A
    // block costs one step, and one more for each 4 KiB of the 16 KiB that the compiled form may take.
    assert_eq!(steps(63) - steps(61), 577 * 5);
}

#[test]
fn cost_6_an_ordinary_regular_expression_fits_the_budget() {
    let sentences = "hello wood tree is a good letter. ";
    for (expression, unit, length, expected) in [
        (
            "matches('ac', '(a)?(\\1|b)?(\\1|b)?(\\1|b)?(\\1|b)?(\\1|b)?(\\1|b)?(\\1|b)?(\\1|b)?c')",
            "a",
            1,
            "(true)",
        ),
        ("matches($value, '(q)\\1') or matches($value, '(j)\\1')", "a", 15_000, "(false)"),
        // Each sentence has five double letters.
        ("string-length(replace($value, '(\\p{L})\\1', '$1'))", sentences, 1_000, "(29000)"),
        ("count(tokenize($value, '(\\p{L})\\1'))", sentences, 1_000, "(5001)"),
        ("count(tokenize($value, '(,|;)\\s*'))", "word, ", 10_000, "(10001)"),
        ("count(tokenize($value, '\\s*(,|;)\\s*'))", "word, ", 10_000, "(10001)"),
        ("count(tokenize($value, '(, )+'))", "word, ", 10_000, "(10001)"),
    ] {
        let value = Item::text(unit.repeat(length)).shared();
        assert_eq!(result_with(expression, value.into(), &Limits::new()), expected, "{expression}");
    }
    // A long text exceeds only this limit, and the caller can raise it.
    let long = Item::text("a".repeat(1_200_000)).shared();
    let of_long = |limits: Limits| result_with("matches($value, '^(a)[ab]*\\1$')", long.reborrow().into(), &limits);
    assert_eq!(of_long(Limits::new()), "AssertionBudget");
    assert_eq!(of_long(Limits::new().assertion_backtracking_steps(2_000_000)), "(true)");
}

#[test]
fn cost_6_a_regular_expression_and_its_flags_are_read_for_each_call() {
    let steps = |calls: usize, expression: &str, value: String| {
        let expression = format!("every $i in 1 to {calls} satisfies {expression}");
        least(Limits::assertion_steps, &expression, &Item::text(value).shared().into())
    };
    // The spaces are ignored. The first call compiles the expression, and the later ones find it in the cache.
    let of_expression = |spaces: usize| {
        let steps = |calls| steps(calls, "matches('a', $value, 'x')", format!("a{}", " ".repeat(spaces)));
        steps(11) - steps(1)
    };
    assert_eq!(of_expression(6_400) - of_expression(0), 10 * 100);
    let of_flags = |letters: usize| steps(1, "matches('a', 'a', $value)", "i".repeat(letters));
    assert_eq!(of_flags(6_401) - of_flags(1), 100);
}

#[test]
fn a_regular_expression_is_compiled_at_the_deepest_level_on_a_small_stack() {
    // Nested calls, of which the innermost one has a regular expression that no string literal gives.
    let nested = |calls: usize, groups: usize, after: &str| {
        let pattern = format!("{}a{}", "(".repeat(groups), ")*".repeat(groups));
        format!("{}matches('a', concat('{pattern}', '{after}')){}", "not(".repeat(calls), ")".repeat(calls))
    };
    let outcome = |expression: String| {
        thread::Builder::new()
            .stack_size(768 << 10)
            .spawn(move || result(&expression))
            .unwrap()
            .join()
            .unwrap()
    };
    // The call of `matches`, the one of `concat` and its arguments are three levels.
    let deepest = MAX_NESTING - 3;
    for calls in [0, 30, deepest] {
        let is_true = calls % 2 == 0;
        assert_eq!(outcome(nested(calls, MAX_NESTING_WHILE_EVALUATED, "")), format!("({is_true})"), "{calls}");
        assert_eq!(outcome(nested(calls, MAX_NESTING_WHILE_EVALUATED + 1, "")), "Nesting", "{calls}");
    }
    assert_eq!(outcome(nested(deepest + 1, 0, "")), "Nesting");
    // The limit is the same with a back-reference.
    assert_eq!(outcome(nested(deepest - 1, MAX_NESTING_WHILE_EVALUATED, "(b?)\\13")), "(true)");
    assert_eq!(outcome(nested(deepest - 1, MAX_NESTING_WHILE_EVALUATED + 1, "(b?)\\14")), "Nesting");
    // A regular expression in a string literal is compiled before the evaluation, so it can nest as deep as any other one.
    let literal = |calls: usize| {
        let pattern = format!("{}a{}", "(".repeat(24), ")*".repeat(24));
        format!("{}matches('a', '{pattern}'){}", "not(".repeat(calls), ")".repeat(calls))
    };
    assert_eq!(outcome(literal(MAX_NESTING - 2)), "(true)");
    assert_eq!(outcome(literal(MAX_NESTING - 1)), "Nesting");
}

/// Asserts that the cost of an expression is at least one unit for each `per` characters or items of its value. A value of
/// eight times the length has to cost about eight times as much.
fn assert_paid(expression: &str, value: fn(usize) -> Sequence<'static>, limited: fn(Limits, u64) -> Limits, per: usize) {
    let length = 6_400;
    let (short, long) = (least(limited, expression, &value(length)), least(limited, expression, &value(8 * length)));
    assert!(short >= (length / per) as u64, "{expression}: {short} for {length}");
    assert!((7 * short..=11 * short).contains(&long), "{expression}: {short} and {long}");
}

#[test]
fn cost_6_a_function_takes_steps_for_each_part_of_a_text_that_it_reads() {
    let text_of = |length: usize| Sequence::from(Item::text("a ".repeat(length / 2)).shared());
    for expression in [
        "count(string-to-codepoints($value))",
        "string-length($value)",
        "compare($value, $value)",
        "codepoint-equal($value, 'a')",
        "contains($value, 'b')",
        "starts-with($value, $value)",
        "ends-with($value, $value)",
        "substring-before($value, 'b')",
        "substring-after($value, 'b')",
        "substring($value, 1, 1)",
        "matches($value, 'b')",
        "matches($value, '\\n^b', 'm')",
        "tokenize($value, 'b')",
        "encode-for-uri($value) = ''",
        "normalize-unicode($value) = ''",
        "translate($value, 'b', 'c') = ''",
        "translate('a', $value, 'c')",
        "deep-equal($value, $value)",
        "index-of(($value, 'b'), $value)",
        "count(distinct-values(($value, $value)))",
        "doc-available(translate($value, ' ', 'a'))",
    ] {
        assert_paid(expression, text_of, Limits::assertion_steps, 64);
    }
    for expression in [
        "concat($value, '') = ''",
        "string-join($value, '') = ''",
        "upper-case($value) = ''",
        "lower-case($value) = ''",
        "normalize-space($value) = ''",
        "normalize-unicode($value, 'NFD') = ''",
        "translate($value, 'b', 'c') = ''",
        "encode-for-uri($value) = ''",
        "substring($value, 1) = ''",
        "substring-after($value, 'a') = ''",
        "replace($value, 'a', 'b') = ''",
        "count(tokenize($value, 'a'))",
        "matches(concat($value, codepoints-to-string(10)), '^b', 'm')",
        "string(resolve-uri(translate($value, ' ', 'a'))) = ''",
        "string-length(string(namespace-uri-from-QName(QName($value, 'a'))))",
    ] {
        // Half of the characters are spaces, which some of the functions remove.
        assert_paid(expression, text_of, Limits::assertion_built_text, 2);
    }
}

#[test]
fn cost_6_the_name_of_a_normalization_form_is_paid_for_as_a_text() {
    let form = |spaces: usize| {
        let form = Item::text(format!("nfc{}", " ".repeat(spaces))).shared();
        least(Limits::assertion_built_text, "normalize-unicode('a', $value)", &form.into())
    };
    // The upper case of a character has at most three characters, so each byte is paid for three times.
    assert_eq!(form(1_000) - form(10), 3 * 990);
}

#[test]
fn cost_6_equal_values_of_every_type_are_found_without_comparing_all_pairs() {
    let moment = "xs:dateTime('2000-01-01T00:00:00') + $i * xs:dayTimeDuration('PT1M')";
    for value in [
        "$i".into(),
        "if ($i mod 2 = 0) then $i else xs:float(concat($i, '.5'))".into(),
        "if ($i mod 2 = 0) then xs:double($i) else xs:decimal(concat($i, '.5'))".into(),
        "$i * xs:dayTimeDuration('PT1S')".into(),
        "$i * xs:yearMonthDuration('P1M')".into(),
        String::from(moment),
        format!("xs:time({moment})"),
        "xs:date('2000-01-01') + $i * xs:dayTimeDuration('P1D')".into(),
        "xs:gYear(concat(1000 + $i, 'Z'))".into(),
    ] {
        let steps = |count: usize, function: &str| {
            let expression = format!("count({function}(for $i in 1 to {count} return {value}))");
            least(Limits::assertion_steps, &expression, &Sequence::EMPTY)
        };
        for count in [100, 1_000] {
            // One step for each value, in addition to those for computing it.
            let more = steps(count, "distinct-values") - steps(count, "");
            assert!((count as u64..=count as u64 + 10).contains(&more), "{value}: {more} for {count}");
        }
    }
}

#[test]
fn cost_6_each_key_of_a_distinct_value_counts_as_an_item() {
    let items = |values: &str| {
        let of = |expression: &str| least(Limits::assertion_items, expression, &Sequence::EMPTY);
        of(&format!("count(distinct-values(({values})))")) - of(&format!("count(({values}))"))
    };
    // The items are stored once more, and each one that is kept has a key.
    assert_eq!(items("1, 2, 3, 3"), 4 + 3);
    // Among numbers of several types a decimal has three keys, a float has two and a double has one.
    assert_eq!(items("1, 2, xs:float('3'), 4e0, 1e0"), 5 + 3 + 3 + 2 + 1);
}

#[test]
fn cost_6_the_keys_of_mixed_numbers_cost_steps_for_their_digits() {
    let steps = |digits: usize| {
        let numbers = (0..15).map(|number| format!("{}{:02}", "7".repeat(digits - 2), number).parse::<Decimal>().unwrap());
        let items = numbers.map(Item::integer).chain([Item::from(1.0_f64)]).collect();
        least(Limits::assertion_steps, "count(distinct-values($value))", &Sequence::Owned(items))
    };
    // 6,400 digits cost 100 steps. Two promotions write them, and a lookup among 16 items reads them four times.
    assert_eq!(steps(6_400) - steps(10), 15 * (2 + 4) * 100);
}

#[test]
fn cost_6_a_function_pays_an_item_or_a_step_for_each_item_that_it_visits() {
    let list_of = |length: usize| {
        let items = (0..length as u128).map(|number| Item::integer(Decimal::from_integer(false, number % 5_000)));
        Sequence::Owned(items.collect())
    };
    for expression in [
        "count(distinct-values($value))",
        "count(index-of($value, 7))",
        "deep-equal($value, $value)",
        "count(subsequence(reverse($value), 2))",
        "codepoints-to-string($value) = ''",
    ] {
        assert_paid(
            expression,
            list_of,
            Limits::assertion_steps,
            if expression.starts_with("codepoints") { 64 } else { 1 },
        );
    }
    for expression in [
        "count(reverse($value))",
        "count(insert-before($value, 3, 1))",
        "count(insert-before(1, 3, $value))",
        "count(remove($value, 3))",
        "count(string-to-codepoints(string-join(for $i in $value return 'a', '')))",
        "count(tokenize(string-join(for $i in $value return 'a', '-'), '-'))",
    ] {
        assert_paid(expression, list_of, Limits::assertion_items, 1);
    }
    // The characters of `$value` are the members, the letters to translate and the variables. Nothing else costs anything
    // here.
    let more = |limited: fn(Limits, u64) -> Limits, expression: &str, unit: &str| {
        let taken = |count: usize| least(limited, expression, &Item::text(unit.repeat(count)).shared().into());
        taken(1_000) - taken(10)
    };
    assert_eq!(more(Limits::assertion_items, "translate('x', $value, '')", "a"), 990);
    assert_eq!(more(Limits::assertion_items, "count(tokenize($value, 'a'))", "a"), 990);
    assert_eq!(more(Limits::assertion_items, "replace('x', 'y', $value)", "$1"), 2 * 990);
    // An empty member costs only its step.
    let texts = |length: usize| Sequence::Owned(vec![Item::text(String::new()); length]);
    let joined = |length| least(Limits::assertion_steps, "string-join($value, '')", &texts(length));
    assert_eq!(joined(1_000) - joined(10), 2 * 990);
    // A slice of a borrowed list costs the same for a list of any length.
    let part = |length| least(Limits::assertion_steps, "subsequence($value, 2, 1)", &list_of(length));
    assert_eq!(part(100), part(10_000));
}
