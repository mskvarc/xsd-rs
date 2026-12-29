//! The aggregate functions (XQuery 1.0 and XPath 2.0 Functions and Operators section 15.4).

use crate::xpath::tests::assert_results;

#[test]
fn xp_41_the_examples_of_the_aggregates_hold() {
    assert_results(&[
        ("avg((3, 4, 5))", "(xs:decimal(4))"),
        (
            "avg((xs:yearMonthDuration('P20Y'), xs:yearMonthDuration('P10M')))",
            "(xs:yearMonthDuration(P10Y5M))",
        ),
        ("avg((xs:yearMonthDuration('P20Y'), 3, 4, 5))", "FORG0006"),
        ("avg(())", "()"),
        ("avg((xs:float('INF'), xs:float('-INF')))", "(xs:float(NaN))"),
        ("avg((3, 4, 5, xs:float('NaN')))", "(xs:float(NaN))"),
        ("max((3, 4, 5))", "(5)"),
        ("max((5, 5.0e0))", "(xs:double(5))"),
        ("max((3, 4, 'Zero'))", "FORG0006"),
        ("max((xs:date('2000-12-31'), xs:date('2001-01-01')))", "(xs:date(2001-01-01))"),
        ("max(('a', 'b', 'c'))", "(\"c\")"),
        ("min((3, 4, 5))", "(3)"),
        ("min((5, 5.0e0))", "(xs:double(5))"),
        ("min((3, 4, 'Zero'))", "FORG0006"),
        ("min(('a', 'b', 'c'))", "(\"a\")"),
        (
            "sum((xs:yearMonthDuration('P20Y'), xs:yearMonthDuration('P10M')))",
            "(xs:yearMonthDuration(P20Y10M))",
        ),
        (
            "sum((xs:yearMonthDuration('P20Y'), xs:yearMonthDuration('P10M'))[. lt xs:yearMonthDuration('P3M')], xs:yearMonthDuration('P0M'))",
            "(xs:yearMonthDuration(P0M))",
        ),
        ("sum((3, 4, 5))", "(12)"),
        ("sum(())", "(0)"),
        ("sum((), ())", "()"),
        ("sum((1 to 100)[. lt 0], 0)", "(0)"),
        ("sum((xs:yearMonthDuration('P20Y'), 9E1))", "FORG0006"),
    ]);
}

#[test]
fn xp_41_the_items_of_an_aggregate_are_of_one_kind() {
    assert_results(&[
        ("sum((1, 2.5))", "(xs:decimal(3.5))"),
        ("sum((1, xs:float('2')))", "(xs:float(3))"),
        ("sum((1, xs:float('2'), 3e0))", "(xs:double(6))"),
        ("sum((1, xs:untypedAtomic('2')))", "(xs:double(3))"),
        (
            "sum((xs:dayTimeDuration('PT1H'), xs:dayTimeDuration('PT30M')))",
            "(xs:dayTimeDuration(PT1H30M))",
        ),
        ("sum((xs:dayTimeDuration('PT1H'), xs:yearMonthDuration('P1M')))", "FORG0006"),
        ("sum(xs:duration('P1M'))", "FORG0006"),
        ("sum('a')", "FORG0006"),
        ("sum(true())", "FORG0006"),
        ("sum(xs:date('2000-01-01'))", "FORG0006"),
        ("avg(xs:time('12:00:00'))", "FORG0006"),
        // An item keeps its own type when it needs no conversion.
        ("sum(xs:byte('7'))", "(xs:byte(7))"),
        ("max((xs:byte('7'), xs:short('8')))", "(xs:short(8))"),
        ("max((1, 1.0)) instance of xs:decimal", "(true)"),
        ("max((xs:untypedAtomic('10'), 9))", "(xs:double(10))"),
        ("max((xs:untypedAtomic('10'), 'a'))", "FORG0006"),
        ("max((xs:untypedAtomic('a'), 1))", "FORG0001"),
        ("max((xs:anyURI('b'), 'a'))", "(\"b\")"),
        ("min((true(), false()))", "(false)"),
        ("max((3, xs:float('NaN'), 1e0))", "(xs:double(NaN))"),
        ("min((3, xs:float('NaN'), 1e0))", "(xs:double(NaN))"),
        ("max((xs:float('NaN'), 'a'))", "FORG0006"),
        ("max((xs:float('NaN'), xs:untypedAtomic('a')))", "FORG0001"),
        // These types have no order. This is an error even for a single item.
        ("max(xs:QName('a'))", "FORG0006"),
        ("max(xs:hexBinary('00'))", "FORG0006"),
        ("max(xs:gYear('2000'))", "FORG0006"),
        ("max(xs:duration('P1M'))", "FORG0006"),
        ("max((xs:date('2000-01-01'), xs:dateTime('2000-01-01T00:00:00')))", "FORG0006"),
        ("max(())", "()"),
        // A time without an offset is treated as if it had the implicit one, which is UTC here.
        ("max((xs:time('12:00:00'), xs:time('12:00:00-01:00')))", "(xs:time(12:00:00-01:00))"),
    ]);
}

#[test]
fn a_collation_is_only_checked_for_strings() {
    assert_results(&[
        ("max(('a', 'b'), 'http://www.w3.org/2005/xpath-functions/collation/codepoint')", "(\"b\")"),
        ("max(('a', 'b'), 'http://example.org/')", "FOCH0002"),
        ("min(('a', 'b'), 'http://example.org/')", "FOCH0002"),
        ("max((1, 2), 'http://example.org/')", "(2)"),
        ("min((), 'http://example.org/')", "()"),
    ]);
}

#[test]
fn an_aggregate_over_a_long_range_uses_up_its_budget() {
    assert_results(&[
        ("sum(1 to 1000)", "(500500)"),
        ("avg(1 to 1000)", "(xs:decimal(500.5))"),
        ("sum(1 to 100000000)", "AssertionBudget"),
        ("max(1 to 100000000)", "AssertionBudget"),
    ]);
}
