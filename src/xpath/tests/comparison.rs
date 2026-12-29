//! The comparisons (XPath 2.0 section 3.5 and appendix B).

use crate::xpath::tests::assert_results;
use std::format;

#[test]
fn xp_18_a_value_comparison_has_at_most_one_item_on_each_side() {
    assert_results(&[
        ("1 eq 1", "(true)"),
        ("1 ne 1", "(false)"),
        ("1 lt 2", "(true)"),
        ("2 le 2", "(true)"),
        ("1 gt 2", "(false)"),
        ("2 ge 3", "(false)"),
        ("() eq 1", "()"),
        ("1 eq ()", "()"),
        ("(1, 2) eq 1", "XPTY0004"),
        ("1 eq (1, 2)", "XPTY0004"),
        ("true() gt false()", "(true)"),
        ("'a' lt 'b'", "(true)"),
        ("'Z' lt 'a'", "(true)"),
        // Strings are ordered by code points, and not by the code units of UTF-16.
        ("'\u{ffee}' lt '\u{10000}'", "(true)"),
        // An untyped value is compared as a string.
        ("xs:untypedAtomic('1') eq '1'", "(true)"),
        ("xs:untypedAtomic('1') eq 1", "XPTY0004"),
        ("xs:untypedAtomic('10') lt xs:untypedAtomic('9')", "(true)"),
        ("xs:anyURI('a') eq 'a'", "(true)"),
        ("xs:token('a') eq xs:string('a')", "(true)"),
        ("xs:hexBinary('0a') eq xs:hexBinary('0A')", "(true)"),
        ("xs:hexBinary('0a') lt xs:hexBinary('0B')", "XPTY0004"),
        ("xs:base64Binary('AQ==') eq xs:base64Binary('A Q==')", "(true)"),
        ("xs:base64Binary('AQ==') eq xs:base64Binary('Ag==')", "(false)"),
        ("xs:hexBinary('00') eq xs:base64Binary('AA==')", "XPTY0004"),
        ("1 eq '1'", "XPTY0004"),
        ("1 eq true()", "XPTY0004"),
    ]);
}

#[test]
fn xp_19_a_general_comparison_is_true_when_any_pair_is_related() {
    assert_results(&[
        // The examples of section 3.5.2.
        ("(1, 2) = (2, 3)", "(true)"),
        ("(2, 3) = (3, 4)", "(true)"),
        ("(1, 2) = (3, 4)", "(false)"),
        ("(1, 2) != (2, 3)", "(true)"),
        ("(xs:untypedAtomic('1'), xs:untypedAtomic('2')) = (xs:untypedAtomic('2.0'), 3.0)", "(false)"),
        ("(xs:untypedAtomic('1'), xs:untypedAtomic('2')) = (xs:untypedAtomic('2.0'), 2.0)", "(true)"),
        ("() = ()", "(false)"),
        ("() != 1", "(false)"),
        ("1 = ()", "(false)"),
        ("(1, 5) < (3, 0)", "(true)"),
        ("(4, 5) <= (3, 4)", "(true)"),
        ("(1, 2) > 2", "(false)"),
        ("(1, 2) >= 2", "(true)"),
        // An untyped value is cast to the type of the other value.
        ("xs:untypedAtomic('1.0') = 1", "(true)"),
        // Next to a number of any type it becomes an `xs:double`.
        ("xs:untypedAtomic('1e0') = 1", "(true)"),
        ("1 = xs:untypedAtomic('1.0')", "(true)"),
        ("xs:untypedAtomic('a') = 1", "FORG0001"),
        ("xs:untypedAtomic(' true ') = true()", "(true)"),
        ("xs:untypedAtomic('1') = '1.0'", "(false)"),
        ("xs:untypedAtomic(' 0a ') = xs:hexBinary('0A')", "(true)"),
        ("xs:untypedAtomic('b') > xs:anyURI('a')", "(true)"),
        ("xs:untypedAtomic('a b') = xs:NCName('a')", "(false)"),
        ("xs:untypedAtomic('ex:a') = xs:QName('ex:a')", "XPTY0004"),
        ("1 = '1'", "XPTY0004"),
        ("(1, 'a') = 1", "(true)"),
    ]);
}

#[test]
fn a_range_is_compared_without_reading_it() {
    assert_results(&[
        ("5 = 1 to 1000000000000", "(true)"),
        ("0 = 1 to 1000000000000", "(false)"),
        ("5.5 = 1 to 1000000000000", "(false)"),
        ("5e0 = 1 to 1000000000000", "(true)"),
        ("5.5e0 = 1 to 1000000000000", "(false)"),
        ("xs:float('5') = 1 to 1000000000000", "(true)"),
        ("xs:untypedAtomic('5') = 1 to 1000000000000", "(true)"),
        ("xs:untypedAtomic('a') = 1 to 1000000000000", "FORG0001"),
        ("xs:untypedAtomic('a') = 2 to 1", "(false)"),
        ("1000000000000 < 1 to 1000000000000", "(false)"),
        ("999999999999 < 1 to 1000000000000", "(true)"),
        ("1 to 1000000000000 < 1", "(false)"),
        ("1 to 1000000000000 <= 1", "(true)"),
        ("1 to 1000000000000 > 999999999999", "(true)"),
        ("1 != 1 to 1000000000000", "(true)"),
        ("1 != 1 to 1", "(false)"),
        ("(0, 9) = 1 to 9", "(true)"),
        ("5 to 9 = 9 to 1000000000000", "(true)"),
        ("9 to 1000000000000 = 5 to 8", "(false)"),
        ("9 to 1000000000000 > 5 to 8", "(true)"),
        ("9 to 1000000000000 < 5 to 9", "(false)"),
        ("'a' = 1 to 2", "XPTY0004"),
        ("'a' = 2 to 1", "(false)"),
        ("xs:double('NaN') != 1 to 2", "(true)"),
        ("xs:double('INF') > 1 to 2", "(true)"),
        ("xs:double('-INF') = 1 to 2", "(false)"),
        ("xs:double('NaN') = 1 to 3", "(false)"),
        ("-0e0 = -1 to 1", "(true)"),
        ("2.5e0 = 1 to 4", "(false)"),
        ("2.5e0 != 2 to 3", "(true)"),
        // 2^54 + 1 is not a double and is promoted to 2^54. That number is one end of the first range and inside the second
        // one.
        ("18014398509481984e0 = 18014398509481985 to 18014398509481991", "(true)"),
        ("18014398509481984e0 = 18014398509481982 to 18014398509481991", "(true)"),
        ("18014398509481984e0 != 18014398509481984 to 18014398509481985", "(false)"),
    ]);
}

#[test]
fn xp_20_a_comparison_of_nodes_needs_an_empty_operand() {
    for operator in ["is", "<<", ">>"] {
        for (operands, expected) in [
            (["()", "()"], "()"),
            (["()", "1"], "()"),
            (["1", "()"], "()"),
            (["1", "1"], "XPTY0004"),
            (["(1, 2)", "()"], "XPTY0004"),
            (["a", "()"], "XPDY0002"),
        ] {
            let expression = operands.join(&format!(" {operator} "));
            assert_results(&[(expression.as_str(), expected)]);
        }
    }
}

#[test]
fn xp_23_numbers_of_two_types_are_promoted() {
    assert_results(&[
        // In XSD values of two primitive datatypes are never equal. In XPath they can be.
        ("1 eq 1.0", "(true)"),
        ("1 eq 1e0", "(true)"),
        ("0.1 eq 0.1e0", "(true)"),
        ("xs:float('0.5') eq 0.5", "(true)"),
        // The float nearest to 0.1 and the double nearest to it are different numbers.
        ("xs:float('0.1') eq 0.1", "(true)"),
        ("xs:float('0.1') eq 0.1e0", "(false)"),
        ("xs:byte('1') lt xs:unsignedLong('2')", "(true)"),
        // 2^54 + 1 is an integer that no double has.
        ("18014398509481985 eq 18014398509481984", "(false)"),
        ("18014398509481985 eq 18014398509481984e0", "(true)"),
        ("xs:double('NaN') eq xs:double('NaN')", "(false)"),
        ("xs:double('NaN') ne 1", "(true)"),
        ("xs:double('NaN') lt 1", "(false)"),
        ("xs:double('NaN') ge 1", "(false)"),
        ("0e0 eq -0e0", "(true)"),
        ("xs:double('INF') gt 99999999999999999999999999999999999999999999999999", "(true)"),
        // The result has the later one of the two types, in the order decimal, float, double.
        ("(1 + 1) instance of xs:integer", "(true)"),
        ("(xs:byte('1') + xs:byte('1')) instance of xs:byte", "(false)"),
        ("(1 + 1.0) instance of xs:integer", "(false)"),
        ("(1 + 1.0) instance of xs:decimal", "(true)"),
        ("(1.0 + xs:float('1')) instance of xs:float", "(true)"),
        ("(xs:float('1') + 1e0) instance of xs:double", "(true)"),
        ("(1 + 1e0) instance of xs:double", "(true)"),
        ("(1 div 1) instance of xs:integer", "(false)"),
        ("(1 div 1) instance of xs:decimal", "(true)"),
        ("(1e0 idiv 1) instance of xs:integer", "(true)"),
        ("(4.5 mod 1) instance of xs:decimal", "(true)"),
        ("(- xs:byte('1')) instance of xs:byte", "(false)"),
        ("(+ xs:byte('1')) instance of xs:integer", "(true)"),
        // An `anyURI` is promoted to a string where a string is required.
        ("xs:anyURI('b') gt 'a'", "(true)"),
        ("xs:anyURI('a') instance of xs:string", "(false)"),
    ]);
}
