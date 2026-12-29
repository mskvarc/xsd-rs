//! The expressions that build, filter and iterate over sequences (XPath 2.0 sections 2.3.4, 2.4, 3.2, 3.3 and 3.6 to 3.9).

use crate::{
    Context,
    definition::Limits,
    xpath::{
        clock::Clock,
        dynamic_context::DynamicContext,
        error_code::ErrorCode,
        failure::Failure,
        item::Item,
        sequence::Sequence,
        tests::{assert_results, read, result_with},
    },
};
use std::{format, vec};

#[test]
fn xp_5_only_a_predicate_defines_the_context() {
    for expression in [
        ".",
        "position()",
        "last()",
        "string()",
        ". + 1",
        "position() = 1",
        "for $x in 1 return .",
        "(., 1)[2]",
    ] {
        assert_results(&[(expression, "XPDY0002")]);
    }
    assert_results(&[
        ("(4, 5)[. = 5]", "(5)"),
        ("(4, 5)[position() = 1]", "(4)"),
        ("(4, 5, 6)[last()]", "(6)"),
        ("(4, 5, 6)[position() = last() - 1]", "(5)"),
        ("('a', 'b')[string() = 'b']", "(\"b\")"),
        // The context of an inner predicate ends with it.
        ("(4, 5, 6)[(1, 2)[. = 2] = position()]", "(5)"),
        ("(4, 5)[(1, 2, 3)[last() = 3][1] = position()]", "(4)"),
        ("(4, 5, 6)[(1, 2, 3)[. = 1] = position()]", "(4)"),
        ("(4)[.], .", "XPDY0002"),
        // A path that starts with an axis step has no context node. The error is a different one when the context item is
        // atomic.
        ("a", "XPDY0002"),
        ("1[a]", "XPTY0020"),
    ]);
}

#[test]
fn xp_6_an_operand_that_is_not_needed_is_not_evaluated() {
    assert_results(&[
        ("true() or 1 idiv 0", "(true)"),
        ("false() and 1 idiv 0", "(false)"),
        ("true() and 1 idiv 0", "FOAR0001"),
        ("if (true()) then 1 else 1 idiv 0", "(1)"),
        ("if (false()) then 1 idiv 0 else 2", "(2)"),
        ("if (true()) then $value > 1 else /a", "(true)"),
        ("some $x in (1, 0) satisfies 1 idiv $x = 1", "(true)"),
        ("every $x in (2, 0) satisfies 1 idiv $x = 1", "(false)"),
        ("some $x in (0, 1) satisfies 1 idiv $x = 1", "FOAR0001"),
        ("()/(1 idiv 0)", "()"),
        ("()[1 idiv 0]", "()"),
        ("for $x in () return 1 idiv 0", "()"),
    ]);
}

#[test]
fn xp_8_the_effective_boolean_value_depends_on_the_only_item() {
    for (expression, expected) in [
        ("()", "(false)"),
        ("true()", "(true)"),
        ("false()", "(false)"),
        ("''", "(false)"),
        ("' '", "(true)"),
        ("'false'", "(true)"),
        ("xs:token('')", "(false)"),
        ("xs:untypedAtomic('')", "(false)"),
        ("xs:untypedAtomic('0')", "(true)"),
        ("xs:anyURI('')", "(false)"),
        ("xs:anyURI('a')", "(true)"),
        ("0", "(false)"),
        ("-0.0", "(false)"),
        ("0.001", "(true)"),
        ("-0e0", "(false)"),
        ("xs:float('0')", "(false)"),
        ("xs:double('NaN')", "(false)"),
        ("xs:float('NaN')", "(false)"),
        ("xs:double('-INF')", "(true)"),
        ("xs:unsignedByte('1')", "(true)"),
        ("xs:date('2001-01-01')", "FORG0006"),
        ("xs:dayTimeDuration('PT0S')", "FORG0006"),
        ("xs:hexBinary('')", "FORG0006"),
        ("xs:QName('a')", "FORG0006"),
        ("(1, 2)", "FORG0006"),
        ("(true(), true())", "FORG0006"),
        ("1 to 2", "FORG0006"),
        ("1 to 1", "(true)"),
    ] {
        let converted = format!("boolean({expression})");
        assert_results(&[(converted.as_str(), expected)]);
        // An operand of `and` is converted in the same way.
        let operand = format!("({expression}) and true()");
        assert_results(&[(operand.as_str(), expected)]);
    }
}

#[test]
fn an_expression_holds_by_its_effective_boolean_value() {
    let holds = |expression: &str| {
        let values = [Sequence::from(Item::count(7))];
        read(expression).unwrap().holds(DynamicContext {
            variables: &values,
            limits: &Limits::new(),
            clock: &Clock::new(&Context::new()),
        })
    };
    assert_eq!(holds("$value mod 2 = 1"), Ok(true));
    assert_eq!(holds("$value mod 2 = 0"), Ok(false));
    assert_eq!(holds("()"), Ok(false));
    assert_eq!(holds("(1, 2)"), Err(Failure::Error(ErrorCode::new(*b"FORG0006"))));
    assert_eq!(holds(". mod 2 = 0"), Err(Failure::Error(ErrorCode::new(*b"XPDY0002"))));
    assert_eq!(holds("$value idiv 0 = 0"), Err(Failure::Error(ErrorCode::new(*b"FOAR0001"))));
}

#[test]
fn xp_13_a_path_never_finds_a_node() {
    assert_results(&[
        ("/", "XPDY0002"),
        ("/a", "XPDY0002"),
        ("//a[1]", "XPDY0002"),
        ("..", "XPDY0002"),
        ("@a", "XPDY0002"),
        ("a/b", "XPDY0002"),
        ("self::node()", "XPDY0002"),
        ("1[/]", "XPTY0020"),
        ("1[..]", "XPTY0020"),
        ("1[self::node()]", "XPTY0020"),
        ("1/2", "XPTY0019"),
        ("$value/a", "XPTY0019"),
        ("(1, 2)[1]//a", "XPTY0019"),
        ("()/a", "()"),
        ("()/a/b/1", "()"),
        ("()//1", "()"),
    ]);
}

#[test]
fn xp_14_a_predicate_selects_by_position_or_by_truth() {
    assert_results(&[
        ("(4, 5, 6)[2]", "(5)"),
        ("(4, 5, 6)[2.0]", "(5)"),
        ("(4, 5, 6)[2e0]", "(5)"),
        ("(4, 5, 6)[xs:float('2')]", "(5)"),
        ("(4, 5, 6)[1.5]", "()"),
        ("(4, 5, 6)[0]", "()"),
        ("(4, 5, 6)[-1]", "()"),
        ("(4, 5, 6)[4]", "()"),
        ("(4, 5, 6)[xs:double('NaN')]", "()"),
        ("(4, 5, 6)[99999999999999999999999999999999999999999999]", "()"),
        // The predicate has another number for each item.
        ("(3, 2, 1)[.]", "(2)"),
        ("(4, 5, 6)['a']", "(4, 5, 6)"),
        ("(4, 5, 6)['']", "()"),
        ("(4, 5, 6)[()]", "()"),
        ("(4, 5, 6)[. > 4]", "(5, 6)"),
        ("(4, 5, 6)[. > 4][1]", "(5)"),
        ("(4, 5, 6)[1, 2]", "FORG0006"),
        ("(21 to 29)[5]", "(25)"),
        ("(1 to 100)[. mod 5 eq 0][last()]", "(100)"),
        ("7[1]", "(7)"),
        // The items around a position are never computed, however many there are.
        ("(1 to 1000000000000)[999999999999]", "(999999999999)"),
        ("(-5 to 5)[6]", "(0)"),
    ]);
}

#[test]
fn xp_14_a_predicate_with_a_constant_value_selects_one_item_or_all_or_none() {
    assert_results(&[
        ("(4, 5, 6)[$value - 5]", "(5)"),
        ("(4, 5, 6)[$value - 6e0]", "(4)"),
        ("(4, 5, 6)[$value div 2]", "()"),
        ("(4, 5, 6)[$value gt 6]", "(4, 5, 6)"),
        ("(4, 5, 6)[$value lt 6]", "()"),
        ("(4, 5, 6)[(1 to 9)[last()] - 7]", "(5)"),
        ("(4, 5, 6)[last() - 1]", "(5)"),
        ("(4, 5, 6)[1 idiv 0]", "FOAR0001"),
        ("(4, 5, 6)[$value, 1]", "FORG0006"),
        ("()[$value, 1]", "()"),
        ("('a', 'b')[$value gt 6][2]", "(\"b\")"),
        ("(concat('a', 'b'), 'c', concat('d', 'e'))[$value gt 6]", "(\"ab\", \"c\", \"de\")"),
        ("(1 to 1000000000000)[$value gt 6][$value * 1e0]", "(7)"),
        // The predicate uses the first item or its position, and has another value for the next one.
        ("(4, 5, 6)[if (. = 4) then 3 else 2]", "(5)"),
        ("(4, 5, 6)[if (position() = 1) then 1 else 3]", "(4, 6)"),
        ("(4, 5, 6)[(.)[1] = 5]", "(5)"),
        ("(4, 5, 6)[(1, 2)[2] = position()]", "(5)"),
        // A predicate inside the predicate uses the items of another sequence.
        ("(4, 5)[(1, 2)[position() = 2] = 2]", "(4, 5)"),
        ("(4, 5)[(1, 2)[. = 2]]", "(5)"),
    ]);
}

#[test]
fn xp_14_a_floating_point_number_can_be_equal_to_several_positions() {
    // 16,777,217 is not an `xs:float`, and it is exactly between 16,777,216 and 16,777,218. So the predicate is evaluated for
    // each item.
    assert_results(&[
        ("(1 to 16777217)[xs:float('16777216')]", "AssertionBudget"),
        ("(1 to 16777217)[xs:float('16777215')]", "(16777215)"),
        ("(1 to 16777216)[xs:float('16777216')]", "(16777216)"),
        ("(1 to 16777217)[16777216]", "(16777216)"),
        ("(1 to 16777217)[xs:float('INF')]", "()"),
    ]);
}

#[test]
fn xp_15_sequences_are_flat_and_ranges_are_integers() {
    assert_results(&[
        ("(10, (1, 2), (), (3, 4))", "(10, 1, 2, 3, 4)"),
        ("(1, 'a', 1.5, true())", "(1, \"a\", xs:decimal(1.5), true)"),
        ("((), ())", "()"),
        ("($value, $value)", "(7, 7)"),
        ("(10, 1 to 4)", "(10, 1, 2, 3, 4)"),
        ("(1 to 3, 5)", "(1, 2, 3, 5)"),
        ("10 to 10", "(10)"),
        ("15 to 10", "()"),
        ("-2 to 1", "(-2, -1, 0, 1)"),
        ("() to 1", "()"),
        ("1 to ()", "()"),
        ("xs:untypedAtomic('1') to xs:byte('2')", "(1, 2)"),
        ("1.0 to 2", "XPTY0004"),
        ("1 to 2e0", "XPTY0004"),
        ("'1' to 2", "XPTY0004"),
        ("(1, 2) to 3", "XPTY0004"),
        ("xs:untypedAtomic('a') to 3", "FORG0001"),
        ("(1 to 2) instance of xs:integer+", "(true)"),
        // The range of all 128-bit integers has one item more than a `u128` can count.
        (
            "count(0 to 170141183460469231731687303715884105727)",
            "(170141183460469231731687303715884105728)",
        ),
        (
            "count(-170141183460469231731687303715884105728 to 170141183460469231731687303715884105726)",
            "(340282366920938463463374607431768211455)",
        ),
        (
            "for $i in (9, 170141183460469231731687303715884105727) return $i = -170141183460469231731687303715884105728 to 170141183460469231731687303715884105726",
            "(true, false)",
        ),
        (
            "-170141183460469231731687303715884105728 to 170141183460469231731687303715884105727",
            "AssertionDigits",
        ),
        // 2^127 does not fit an `i128`.
        (
            "170141183460469231731687303715884105726 to 170141183460469231731687303715884105727",
            "(170141183460469231731687303715884105726, 170141183460469231731687303715884105727)",
        ),
        (
            "170141183460469231731687303715884105728 to 170141183460469231731687303715884105728",
            "(170141183460469231731687303715884105728)",
        ),
        (
            "170141183460469231731687303715884105728 to 170141183460469231731687303715884105729",
            "AssertionDigits",
        ),
        // A range takes no memory for its items.
        ("count(1 to 100000000000000000000)", "(100000000000000000000)"),
        ("every $x in 5 to 1000000000000 satisfies $x < 5", "(false)"),
        ("exists(1 to 1000000000000)", "(true)"),
    ]);
}

#[test]
fn xp_16_the_operators_on_nodes_accept_only_empty_operands() {
    for operator in ["union", "|", "intersect", "except"] {
        for (operands, expected) in [
            (["()", "()"], "()"),
            (["1", "()"], "XPTY0004"),
            (["()", "1"], "XPTY0004"),
            (["$value", "$value"], "XPTY0004"),
            (["()", "a"], "XPDY0002"),
        ] {
            let expression = operands.join(&format!(" {operator} "));
            assert_results(&[(expression.as_str(), expected)]);
        }
    }
    assert_results(&[("() union () intersect () except () | ()", "()"), ("() | () | 1", "XPTY0004")]);
}

#[test]
fn xp_21_logical_conditional_and_loop_expressions_follow_their_sections() {
    assert_results(&[
        // Section 3.6, with the table of the operands.
        ("1 = 1 and 2 = 2", "(true)"),
        ("1 = 1 or 2 = 3", "(true)"),
        ("true() and false()", "(false)"),
        ("false() or false()", "(false)"),
        ("() or 'a'", "(true)"),
        ("(1, 2) and true()", "FORG0006"),
        // Section 3.7.
        ("for $i in (10, 20), $j in (1, 2) return ($i + $j)", "(11, 12, 21, 22)"),
        ("for $i in (1, 2) return ($i, 'a')", "(1, \"a\", 2, \"a\")"),
        ("for $i in 1 to 3 return ()", "()"),
        ("for $i in (1, 2) return for $j in $i to 2 return $i * $j", "(1, 2, 4)"),
        // Section 3.8.
        ("if ('a') then 1 else 2", "(1)"),
        ("if (0) then 1 else if (0) then 2 else 3", "(3)"),
        ("if (0) then 1 else if (1) then 2 else 3", "(2)"),
        ("if ((1, 2)) then 1 else 2", "FORG0006"),
        // The examples of section 3.9.
        ("some $x in (1, 2, 3), $y in (2, 3, 4) satisfies $x + $y = 4", "(true)"),
        ("every $x in (1, 2, 3), $y in (2, 3, 4) satisfies $x + $y = 4", "(false)"),
        ("some $x in () satisfies true()", "(false)"),
        ("every $x in () satisfies false()", "(true)"),
        ("every $x in (1, 2) satisfies $x", "(true)"),
        // The inner variable hides the outer one, even when that is `$value`.
        ("for $value in (1, 2) return $value", "(1, 2)"),
        ("(for $value in 1 return $value), $value", "(1, 7)"),
        ("for $x in 1 return ((for $x in 2 return $x), $x)", "(2, 1)"),
        ("some $value in 1 satisfies $value = 7", "(false)"),
    ]);
}

#[test]
fn strings_are_compared_only_by_code_points() {
    assert_results(&[
        ("compare('abc', 'abc')", "(0)"),
        ("compare('abc', 'abd')", "(-1)"),
        ("compare('b', 'abd')", "(1)"),
        ("compare('Strasse', 'Stra\u{df}e')", "(-1)"),
        ("compare('\u{ffee}', '\u{10000}')", "(-1)"),
        ("compare((), 'a')", "()"),
        ("compare('a', ())", "()"),
        ("compare(xs:anyURI('a'), xs:untypedAtomic('a'))", "(0)"),
        ("compare('a', 1)", "XPTY0004"),
        ("compare('a', 'b', 'http://www.w3.org/2005/xpath-functions/collation/codepoint')", "(-1)"),
        ("compare('a', 'b', 'http://www.example.com/collations/French')", "FOCH0002"),
        ("compare((), (), '')", "FOCH0002"),
        ("compare('a', 'b', ())", "XPTY0004"),
    ]);
}

#[test]
fn the_functions_on_sequences_follow_their_examples() {
    // Functions and Operators sections 15.1.7 and 15.1.8.
    let abc = Sequence::Owned(vec![Item::text("a".into()), Item::text("b".into()), Item::text("c".into())]);
    for (expression, expected) in [
        ("insert-before($value, 0, 'z')", "(\"z\", \"a\", \"b\", \"c\")"),
        ("insert-before($value, -1, 'z')", "(\"z\", \"a\", \"b\", \"c\")"),
        ("insert-before($value, 1, 'z')", "(\"z\", \"a\", \"b\", \"c\")"),
        ("insert-before($value, 2, 'z')", "(\"a\", \"z\", \"b\", \"c\")"),
        ("insert-before($value, 3, 'z')", "(\"a\", \"b\", \"z\", \"c\")"),
        ("insert-before($value, 4, 'z')", "(\"a\", \"b\", \"c\", \"z\")"),
        (
            "insert-before($value, 99999999999999999999999999999999999999999, 'z')",
            "(\"a\", \"b\", \"c\", \"z\")",
        ),
        ("insert-before((), 3, (1, 2))", "(1, 2)"),
        ("remove($value, 0)", "(\"a\", \"b\", \"c\")"),
        ("remove($value, 1)", "(\"b\", \"c\")"),
        ("remove($value, 3)", "(\"a\", \"b\")"),
        ("remove($value, 4)", "(\"a\", \"b\", \"c\")"),
        ("remove($value, 6)", "(\"a\", \"b\", \"c\")"),
        ("remove((), 3)", "()"),
        ("count($value)", "(3)"),
        ("count(())", "(0)"),
        ("empty($value), exists($value)", "(false, true)"),
        ("concat('un', 'grateful', (), 1.5, true())", "(\"ungrateful1.5true\")"),
        ("concat($value, 'a')", "XPTY0004"),
    ] {
        assert_eq!(result_with(expression, abc.clone(), &Limits::new()), expected, "{expression}");
    }
}
