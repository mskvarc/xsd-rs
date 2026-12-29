//! Expressions of any size and depth, and the limits for the work of an evaluation.

use crate::{
    Context,
    definition::Limits,
    xpath::{
        MAX_NESTING,
        clock::Clock,
        dynamic_context::DynamicContext,
        item::Item,
        lexer::BYTES_READ,
        sequence::Sequence,
        tests::{read, result, result_with},
    },
};
use std::{format, string::String, thread};

/// Constructs that contain an expression at the `~`, with the number of levels that each one adds.
const NESTED: &[(&str, usize)] = &[
    ("1 + (~)", 1),
    ("(~) + 1", 1),
    ("-(~)", 1),
    ("(~, 1)[1]", 2),
    ("1 to (~)", 1),
    ("(~) to 1", 1),
    ("1 = (~)", 1),
    ("(~) != 1", 1),
    ("1 eq (~)", 1),
    ("() is (~)", 1),
    ("() | (~)", 1),
    ("0 or (~)", 1),
    ("1 and (~)", 1),
    ("not(~)", 1),
    ("string(~)", 1),
    ("concat(1, ~)", 1),
    ("deep-equal(1, ~)", 1),
    ("remove(~, 9)", 1),
    ("insert-before(1, 1, ~)", 1),
    ("replace(~, 'a', 'b', 'i')", 1),
    ("(~)[1]", 1),
    ("1[~]", 1),
    ("1[true()][~]", 1),
    ("(1, 2)[. = (~)]", 2),
    ("if (~) then 1 else 2", 1),
    ("if (1) then (~) else 2", 1),
    ("if (0) then 1 else (~)", 1),
    ("for $x in (~) return $x", 1),
    ("for $x in 1 return ~", 1),
    ("for $x in 1, $y in $x return ~", 2),
    ("some $x in 1 satisfies ~", 1),
    ("every $x in (~) satisfies 1", 1),
    ("(~) instance of item()", 1),
    ("(~) treat as item()*", 1),
    ("(~) cast as xs:string?", 1),
    ("xs:string(~)", 1),
    ("(~) castable as xs:string", 1),
    ("(~)/a", 1),
];

/// This many nested constructs around an expression.
fn nested(construct: &str, depth: usize, innermost: &str) -> String {
    let (before, after) = construct.split_once('~').unwrap();
    format!("{}{innermost}{}", before.repeat(depth), after.repeat(depth))
}

#[test]
fn xp_24_the_deepest_expression_fits_the_stack_of_a_thread() {
    // Five eighths of the stack that the main thread of a program on Windows has. The rest is for the lists and unions around
    // the assertion and for the caller.
    let small_stack = thread::Builder::new().stack_size(640 << 10);
    // A regular expression takes more of the stack than a number does. It is either only matched at the deepest level, or
    // compiled there as well.
    let groups = format!("matches('ab', '{}a{}|b*')", "(".repeat(23), ")".repeat(23));
    let while_evaluated = format!("matches('ab', concat('{}a{}|b*', ''))", "(".repeat(12), "){2,}".repeat(12));
    let check = move || {
        assert_eq!(MAX_NESTING, 64);
        for (construct, levels) in NESTED {
            for (innermost, height) in [("1", 1), ("tokenize('a b', '\\s+')", 2), (&groups, 2), (&while_evaluated, 3)] {
                let deepest = (MAX_NESTING - height) / levels;
                assert!(!result(&nested(construct, deepest, innermost)).contains("Nesting"), "{construct} {innermost}");
                assert_eq!(result(&nested(construct, deepest + 1, innermost)), "Nesting", "{construct} {innermost}");
            }
            assert_eq!(result(&nested(construct, 50_000, "1")), "Nesting", "{construct}");
        }
    };
    small_stack.spawn(check).unwrap().join().unwrap();
}

#[test]
fn a_list_of_any_length_is_one_level() {
    let count = 20_000;
    let limits = Limits::new();
    for (start, item, end, expected) in [
        ("0", " + 1", "", "(20000)"),
        ("0", " - 1", "", "(-20000)"),
        ("0", " or 0", "", "(false)"),
        ("1", " and 1", "", "(true)"),
        ("()", " | ()", "", "()"),
        ("count((0", ", 0", "))", "(20001)"),
        ("5", "[1]", "", "(5)"),
        ("", "- ", "5", "(5)"),
        ("()", "/a", "", "()"),
        ("", "if (0) then 1 else ", "2", "(2)"),
        ("string-length(concat('a', 'b'", ", 'c'", "))", "(20002)"),
    ] {
        let expression = format!("{start}{}{end}", item.repeat(count));
        assert_eq!(result_with(&expression, Sequence::EMPTY, &limits), expected, "{start}{item}{end}");
    }
    // Parentheses add no levels, however many there are.
    assert_eq!(result(&format!("{}1{}", "(".repeat(100_000), ")".repeat(100_000))), "(1)");
    assert_eq!(result(&"(".repeat(100_000)), "XPST0003 at 100000");
    assert_eq!(result(&format!("{}1", "(:".repeat(100_000))), "XPST0003 at 200001");
}

#[test]
fn a_loop_of_many_variables_is_as_deep_as_it_has_variables() {
    let variables = |count: usize| format!("for {} return $x", ["$x in 1"].repeat(count).join(", "));
    assert_eq!(result(&variables(MAX_NESTING - 1)), "(1)");
    assert_eq!(result(&variables(MAX_NESTING)), "Nesting");
}

#[test]
fn xp_24_an_evaluation_ends_when_its_budget_is_used_up() {
    let beyond = "AssertionBudget";
    // Each of these would take minutes or gigabytes.
    for expression in [
        "every $i in 1 to 100000000 satisfies $i > 0",
        "count(for $i in 1 to 100000000 return $i)",
        "(1 to 100000000)[. = 0]",
        "count((1, 1 to 100000000))",
        "count((1 to 100000000, 1))",
        "count(for $i in 1 to 2 return 1 to 100000000)",
        "for $a in 1 to 10000, $b in 1 to 10000 return ()",
        "some $a in 1 to 10000, $b in 1 to 10000 satisfies $a = -$b",
        "insert-before(1 to 100000000, 2, 'a')",
        "remove(1 to 100000000, 2)",
        "every $i in 1 to 100000 satisfies 7 mod 1.00000000000000000000000000000000000000000000000000000000000000000000000000001 > 0",
    ] {
        assert_eq!(result(expression), beyond, "{expression}");
    }
    // A text that doubles again and again exceeds 16 MiB.
    let doubled = format!("{}concat('{}', '')", "for $x in concat($x, $x) return ".repeat(12), "a".repeat(10_000));
    let doubled = doubled.replacen("$x, $x", &format!("'{0}', '{0}'", "a".repeat(10_000)), 1);
    assert_eq!(result(&doubled), beyond);
    // Comparing long texts and long numbers costs steps too.
    let text = Item::text("a".repeat(1_000_000)).shared();
    let compare = "every $i in 1 to 10000 satisfies $value = $value";
    assert_eq!(result_with(compare, text.into(), &Limits::new()), beyond);
    let number = read(&"7".repeat(1_000_000)).unwrap();
    let limits = Limits::new();
    let context = DynamicContext {
        variables: &[],
        limits: &limits,
        clock: &Clock::new(&Context::new()),
    };
    let number = number.evaluate(context).unwrap();
    assert_eq!(result_with(compare, number, &Limits::new()), beyond);
}

#[test]
fn xp_24_the_caller_sets_each_part_of_the_budget() {
    let with = |expression: &str, limits: Limits| result_with(expression, Item::count(7).into(), &limits);
    let beyond = "AssertionBudget";
    let steps = "every $i in 1 to 1000 satisfies $i > 0";
    assert_eq!(with(steps, Limits::new().assertion_steps(1_000)), beyond);
    assert_eq!(with(steps, Limits::new().assertion_steps(10_000)), "(true)");
    let items = "count((1, 1 to 1000))";
    assert_eq!(with(items, Limits::new().assertion_items(1_000)), beyond);
    assert_eq!(with(items, Limits::new().assertion_items(1_001)), "(1001)");
    let text = format!("concat('{}', 'b') = 'a'", "a".repeat(100));
    assert_eq!(with(&text, Limits::new().assertion_built_text(100)), beyond);
    assert_eq!(with(&text, Limits::new().assertion_built_text(101)), "(false)");
    assert_eq!(with("$value mod 2 = 1", Limits::new().assertion_items(0).assertion_built_text(0)), "(true)");
    assert_eq!(with("1", Limits::new().assertion_steps(0)), beyond);
}

#[test]
fn each_byte_of_an_expression_is_read_a_few_times() {
    for (start, item, end) in [
        ("1", " + 1", ""),
        ("1", ", $value", ""),
        ("", "(", "1"),
        ("", "(:", ""),
        ("1", "(: a :)", ""),
        ("'", "''", "'"),
        ("'", "a", "'"),
        ("", "7", ""),
        ("", "a", ""),
        ("", "- ", "1"),
        ("concat(1", ", 1", ")"),
        ("a", "/ex:b[1]", ""),
        ("", "for $x in 1 return ", "$x"),
        ("for $x in 1", ", $x in $y", " return $x"),
        ("", "if (1) then 2 else ", "3"),
        ("1", " instance of item()", ""),
    ] {
        let expression = format!("{start}{}{end}", item.repeat(20_000 / item.len()));
        let before = BYTES_READ.get();
        let _outcome = read(&expression);
        let bytes = BYTES_READ.get() - before;
        // A name is followed by a lookahead for each question about the token after it.
        assert!(bytes <= 5 * expression.len(), "{bytes} bytes for {start}{item}{end}");
    }
}

#[test]
fn a_loop_with_too_many_variables_is_refused_at_the_first_one_that_is_too_many() {
    // To find a variable takes time for each one in scope, so the parser stops here and never sees the syntax error.
    let with_fault = |count: usize| format!("for {} return )", ["$x in 1"].repeat(count).join(", "));
    assert!(result(&with_fault(MAX_NESTING)).starts_with("XPST0003"));
    assert_eq!(result(&with_fault(MAX_NESTING + 1)), "Nesting");
}
