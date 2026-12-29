//! The operators and the functions on durations (XQuery 1.0 and XPath 2.0 Functions and Operators sections 10.4 to 10.6).

use crate::xpath::tests::{assert_results, result};
use std::format;

#[test]
fn xp_37_durations_are_equal_by_months_and_seconds() {
    assert_results(&[
        // The examples of section 10.4.5.1.
        ("xs:duration('P1Y') eq xs:duration('P12M')", "(true)"),
        ("xs:duration('PT24H') eq xs:duration('P1D')", "(true)"),
        ("xs:duration('P1Y') eq xs:duration('P365D')", "(false)"),
        ("xs:yearMonthDuration('P0Y') eq xs:dayTimeDuration('P0D')", "(true)"),
        ("xs:yearMonthDuration('P1Y') eq xs:dayTimeDuration('P365D')", "(false)"),
        ("xs:yearMonthDuration('P2Y') eq xs:yearMonthDuration('P24M')", "(true)"),
        ("xs:dayTimeDuration('P10D') eq xs:dayTimeDuration('PT240H')", "(true)"),
        ("xs:duration('P2Y0M0DT0H0M0S') eq xs:yearMonthDuration('P24M')", "(true)"),
        ("xs:duration('P0Y0M10D') eq xs:dayTimeDuration('PT240H')", "(true)"),
        ("xs:duration('P1M') ne xs:duration('P30D')", "(true)"),
        ("xs:untypedAtomic('P1D') = xs:dayTimeDuration('PT24H')", "(true)"),
    ]);
}

#[test]
fn xp_37_only_the_two_derived_types_have_an_order() {
    assert_results(&[
        ("xs:yearMonthDuration('P1Y') lt xs:yearMonthDuration('P13M')", "(true)"),
        ("xs:yearMonthDuration('P1Y') ge xs:yearMonthDuration('P12M')", "(true)"),
        ("xs:dayTimeDuration('-PT1S') gt xs:dayTimeDuration('-PT1.5S')", "(true)"),
        ("xs:dayTimeDuration('P1D') le xs:dayTimeDuration('PT24H')", "(true)"),
    ]);
    for operator in ["lt", "le", "gt", "ge"] {
        for (left, right) in [
            // XSD gives these two pairs an order.
            ("xs:duration('P1Y')", "xs:duration('P2Y')"),
            ("xs:yearMonthDuration('P1M')", "xs:dayTimeDuration('P32D')"),
            ("xs:duration('P1Y')", "xs:yearMonthDuration('P2Y')"),
            ("xs:dayTimeDuration('P1D')", "1"),
        ] {
            assert_eq!(result(&format!("{left} {operator} {right}")), "XPTY0004", "{left} {operator} {right}");
        }
    }
}

#[test]
fn xp_38_a_component_of_a_duration_has_its_sign() {
    assert_results(&[
        ("years-from-duration(xs:yearMonthDuration('P20Y15M'))", "(21)"),
        ("years-from-duration(xs:yearMonthDuration('-P15M'))", "(-1)"),
        ("years-from-duration(xs:dayTimeDuration('-P2DT15H'))", "(0)"),
        ("months-from-duration(xs:yearMonthDuration('P20Y15M'))", "(3)"),
        ("months-from-duration(xs:yearMonthDuration('-P20Y18M'))", "(-6)"),
        ("months-from-duration(xs:dayTimeDuration('-P2DT15H0M0S'))", "(0)"),
        ("days-from-duration(xs:dayTimeDuration('P3DT10H'))", "(3)"),
        ("days-from-duration(xs:dayTimeDuration('P3DT55H'))", "(5)"),
        ("days-from-duration(xs:yearMonthDuration('P3Y5M'))", "(0)"),
        ("hours-from-duration(xs:dayTimeDuration('P3DT10H'))", "(10)"),
        ("hours-from-duration(xs:dayTimeDuration('P3DT12H32M12S'))", "(12)"),
        ("hours-from-duration(xs:dayTimeDuration('PT123H'))", "(3)"),
        ("hours-from-duration(xs:dayTimeDuration('-P3DT10H'))", "(-10)"),
        ("minutes-from-duration(xs:dayTimeDuration('P3DT10H'))", "(0)"),
        ("minutes-from-duration(xs:dayTimeDuration('-P5DT12H30M'))", "(-30)"),
        ("seconds-from-duration(xs:dayTimeDuration('P3DT10H12.5S'))", "(xs:decimal(12.5))"),
        ("seconds-from-duration(xs:dayTimeDuration('-PT256S'))", "(xs:decimal(-16))"),
        // A single duration can have both months and seconds.
        (
            "for $d in xs:duration('P1Y2M3DT4H5M6.7S') return (years-from-duration($d), days-from-duration($d))",
            "(1, 3)",
        ),
        ("years-from-duration(())", "()"),
        ("seconds-from-duration(())", "()"),
        ("days-from-duration('P1D')", "XPTY0004"),
        ("days-from-duration(xs:untypedAtomic('P1D'))", "(1)"),
    ]);
}

#[test]
fn xp_38_durations_of_one_type_are_added_and_divided() {
    assert_results(&[
        (
            "xs:yearMonthDuration('P2Y11M') + xs:yearMonthDuration('P3Y3M')",
            "(xs:yearMonthDuration(P6Y2M))",
        ),
        ("xs:yearMonthDuration('P2Y11M') - xs:yearMonthDuration('P3Y3M')", "(xs:yearMonthDuration(-P4M))"),
        ("xs:yearMonthDuration('P3Y4M') div xs:yearMonthDuration('-P1Y4M')", "(xs:decimal(-2.5))"),
        (
            "xs:dayTimeDuration('P2DT12H5M') + xs:dayTimeDuration('P5DT12H')",
            "(xs:dayTimeDuration(P8DT5M))",
        ),
        (
            "xs:dayTimeDuration('P2DT12H') - xs:dayTimeDuration('P1DT10H30M')",
            "(xs:dayTimeDuration(P1DT1H30M))",
        ),
        // The standard prints 1.4378349... for this one.
        (
            "round-half-to-even(xs:dayTimeDuration('P2DT53M11S') div xs:dayTimeDuration('P1DT10H'), 7)",
            "(xs:decimal(1.437835))",
        ),
        ("xs:yearMonthDuration('P1Y') div xs:yearMonthDuration('P0M')", "FOAR0001"),
        ("xs:dayTimeDuration('P1D') div xs:dayTimeDuration('PT0S')", "FOAR0001"),
        ("xs:yearMonthDuration('P1Y') + xs:dayTimeDuration('P1D')", "XPTY0004"),
        ("xs:duration('P1Y') + xs:duration('P1Y')", "XPTY0004"),
        ("xs:dayTimeDuration('P1D') * xs:dayTimeDuration('P1D')", "XPTY0004"),
        ("xs:dayTimeDuration('P1D') mod xs:dayTimeDuration('PT1H')", "XPTY0004"),
        ("xs:dayTimeDuration('P1D') idiv xs:dayTimeDuration('PT1H')", "XPTY0004"),
        ("xs:dayTimeDuration('P1D') + 1", "XPTY0004"),
        ("- xs:dayTimeDuration('P1D')", "XPTY0004"),
    ]);
}

#[test]
fn xp_38_a_duration_is_multiplied_and_divided_by_a_number() {
    assert_results(&[
        ("xs:yearMonthDuration('P2Y11M') * 2.3", "(xs:yearMonthDuration(P6Y9M))"),
        ("xs:yearMonthDuration('P2Y11M') div 1.5", "(xs:yearMonthDuration(P1Y11M))"),
        ("xs:dayTimeDuration('PT2H10M') * 2.1", "(xs:dayTimeDuration(PT4H33M))"),
        ("xs:dayTimeDuration('P1DT2H30M10.5S') div 1.5", "(xs:dayTimeDuration(PT17H40M7S))"),
        ("2 * xs:dayTimeDuration('PT1H')", "(xs:dayTimeDuration(PT2H))"),
        ("2 * xs:yearMonthDuration('P1M')", "(xs:yearMonthDuration(P2M))"),
        ("2 div xs:dayTimeDuration('PT1H')", "XPTY0004"),
        ("xs:duration('P1M') * 2", "XPTY0004"),
        // The result is rounded to a whole month like `fn:round`.
        ("xs:yearMonthDuration('P5M') div 2", "(xs:yearMonthDuration(P3M))"),
        ("xs:yearMonthDuration('-P5M') div 2", "(xs:yearMonthDuration(-P2M))"),
        ("xs:dayTimeDuration('PT0.1S') * 3e0", "(xs:dayTimeDuration(PT0.3S))"),
        ("xs:untypedAtomic('3') * xs:dayTimeDuration('PT1S')", "(xs:dayTimeDuration(PT3S))"),
        // Zero, the infinities and NaN, sections 10.6.3, 10.6.4, 10.6.8 and 10.6.9.
        ("xs:yearMonthDuration('P1Y') * -0e0", "(xs:yearMonthDuration(P0M))"),
        ("xs:dayTimeDuration('P1D') * 0", "(xs:dayTimeDuration(PT0S))"),
        ("xs:yearMonthDuration('P1Y') * xs:double('INF')", "FODT0002"),
        ("xs:dayTimeDuration('PT0S') * xs:double('-INF')", "FODT0002"),
        ("xs:yearMonthDuration('P1Y') div xs:double('-INF')", "(xs:yearMonthDuration(P0M))"),
        ("xs:dayTimeDuration('P1D') div xs:double('INF')", "(xs:dayTimeDuration(PT0S))"),
        ("xs:yearMonthDuration('P1Y') div 0", "FODT0002"),
        ("xs:dayTimeDuration('P1D') div 0e0", "FODT0002"),
        ("xs:yearMonthDuration('P1Y') * xs:double('NaN')", "FOCA0005"),
        ("xs:dayTimeDuration('P1D') div xs:float('NaN')", "FOCA0005"),
    ]);
}

#[test]
fn xp_38_a_factor_is_the_shortest_decimal_number_for_months_and_for_seconds() {
    assert_results(&[
        // The `xs:double` nearest to 0.285 is a little less, but the result is still 28.5 months, which rounds to 29.
        ("xs:yearMonthDuration('P100M') * 0.285", "(xs:yearMonthDuration(P2Y5M))"),
        ("xs:dayTimeDuration('PT100S') * 0.285", "(xs:dayTimeDuration(PT28.5S))"),
        ("xs:yearMonthDuration('-P100M') * 0.285", "(xs:yearMonthDuration(-P2Y4M))"),
        // 3 / 0.3 is 10, and 5 / 0.2 is 25.
        ("xs:yearMonthDuration('P3M') div 0.3e0", "(xs:yearMonthDuration(P10M))"),
        ("xs:dayTimeDuration('PT5S') div 0.2e0", "(xs:dayTimeDuration(PT25S))"),
        // An `xs:float` is converted to an `xs:double` first, which is a little more than 0.1 here.
        ("xs:dayTimeDuration('PT1S') * xs:float('0.1')", "(xs:dayTimeDuration(PT0.10000000149011612S))"),
    ]);
}

#[test]
fn xp_38_no_month_is_lost_in_a_product_or_a_quotient() {
    assert_results(&[
        // The numbers are 2^53 + 1 and 2^64 - 1. Neither of them is an `xs:double`.
        ("xs:yearMonthDuration('P9007199254740993M') * 1", "(xs:yearMonthDuration(P750599937895082Y9M))"),
        (
            "avg(xs:yearMonthDuration('P9007199254740993M')) eq xs:yearMonthDuration('P9007199254740993M')",
            "(true)",
        ),
        (
            "xs:yearMonthDuration('P18446744073709551615M') * 1",
            "(xs:yearMonthDuration(P1537228672809129301Y3M))",
        ),
        (
            "xs:yearMonthDuration('P18446744073709551615M') * -1e0",
            "(xs:yearMonthDuration(-P1537228672809129301Y3M))",
        ),
        ("xs:yearMonthDuration('P18446744073709551615M') * 1.01", "DurationMonths"),
        (
            "avg((xs:yearMonthDuration('P768614336404564650Y'), xs:yearMonthDuration('P1Y')))",
            "(xs:yearMonthDuration(P384307168202282325Y6M))",
        ),
        // A third of 2^53 + 1 months ends in .0, two thirds of a month are more than a half, and one third is less.
        (
            "xs:yearMonthDuration('P9007199254740993M') div 3",
            "(xs:yearMonthDuration(P250199979298360Y11M))",
        ),
        (
            "xs:yearMonthDuration('P2M') div 3, xs:yearMonthDuration('P1M') div 3",
            "(xs:yearMonthDuration(P1M), xs:yearMonthDuration(P0M))",
        ),
        (
            "xs:yearMonthDuration('P1M') * 1e-300, xs:yearMonthDuration('P1M') div 1e300",
            "(xs:yearMonthDuration(P0M), xs:yearMonthDuration(P0M))",
        ),
    ]);
}

#[test]
fn xp_38_a_sum_of_durations_is_exact_or_a_limit() {
    let large = "xs:dayTimeDuration('PT1000000000S')";
    let digits = |count: usize| format!("{large} + xs:dayTimeDuration('PT0.{}1S')", "0".repeat(count));
    // This sum has 39 digits and is less than 2^128, and the next one has 40 digits.
    assert_eq!(result(&digits(28)), format!("(xs:dayTimeDuration(P11574DT1H46M40.{}1S))", "0".repeat(28)));
    assert_eq!(result(&digits(29)), "DurationSeconds");
    // A product is rounded to 38 digits. The exact product has another digit at 10^-36.
    assert_eq!(
        result(&format!("{large} * 1.000000000000001 * 1.000000000000001 * 1.000000000000001")),
        "(xs:dayTimeDuration(P11574DT1H46M40.000003000000000000003S))"
    );
}

#[test]
fn xp_38_a_duration_that_is_too_long_exceeds_a_limit_and_a_tiny_one_becomes_zero() {
    assert_results(&[
        ("xs:yearMonthDuration('P18446744073709551615M') + xs:yearMonthDuration('P1M')", "DurationMonths"),
        ("xs:yearMonthDuration('P1M') * 1e30", "DurationMonths"),
        ("xs:yearMonthDuration('P1Y') * 1e308", "DurationMonths"),
        (
            "xs:dayTimeDuration('PT340282366920938463463374607431768211455S') + xs:dayTimeDuration('PT1S')",
            "DurationSeconds",
        ),
        ("xs:dayTimeDuration('PT1S') * 1e300", "DurationSeconds"),
        // Section 10.1.1 requires zero when the result is too small.
        ("xs:dayTimeDuration('PT1S') * 1e-300", "(xs:dayTimeDuration(PT0S))"),
        ("xs:dayTimeDuration('PT1S') div 1e300", "(xs:dayTimeDuration(PT0S))"),
    ]);
    // A quotient without a finite expansion has 38 digits, and one with a longer finite expansion is rounded.
    assert_eq!(
        result("xs:dayTimeDuration('PT1S') div 3"),
        format!("(xs:dayTimeDuration(PT0.{}S))", "3".repeat(38))
    );
    assert_eq!(
        result("xs:dayTimeDuration('PT1S') div 30"),
        format!("(xs:dayTimeDuration(PT0.0{}S))", "3".repeat(37))
    );
    assert_eq!(
        result("xs:dayTimeDuration('PT20S') div 3"),
        format!("(xs:dayTimeDuration(PT6.{}7S))", "6".repeat(36))
    );
    // 2^-40 has 40 digits after the point.
    assert_eq!(
        result("xs:dayTimeDuration('PT1S') div 1099511627776"),
        "(xs:dayTimeDuration(PT0.00000000000090949470177292823791503906S))"
    );
}
