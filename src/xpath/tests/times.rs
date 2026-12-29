//! The operators and the functions on dates and times (XQuery 1.0 and XPath 2.0 Functions and Operators sections 5.2, 10.4,
//! 10.5, 10.7 and 10.8).

use crate::{
    Context,
    definition::Limits,
    temporal::TimezoneOffset,
    xpath::{
        sequence::Sequence,
        tests::{assert_results, result, result_in},
    },
};
use std::{format, string::String};

/// Evaluates an expression with an implicit time zone this many hours ahead of UTC, and shows the result.
fn result_at(hours: i16, expression: &str) -> String {
    let context = Context::new().implicit_timezone(TimezoneOffset::from_minutes(60 * hours).unwrap());
    result_in(expression, Sequence::EMPTY, &Limits::new(), &context)
}

/// Asserts the result of each expression with the time zone of the examples, which is five hours behind UTC.
fn assert_examples(cases: &[(&str, &str)]) {
    for (expression, expected) in cases {
        assert_eq!(result_at(-5, expression), *expected, "{expression}");
    }
}

#[test]
fn xp_37_a_value_without_an_offset_is_treated_as_having_the_implicit_one() {
    assert_examples(&[
        // The examples of sections 10.4.6.1 to 10.4.19.1.
        ("xs:dateTime('2002-04-02T12:00:00-01:00') eq xs:dateTime('2002-04-02T17:00:00+04:00')", "(true)"),
        ("xs:dateTime('2002-04-02T12:00:00') eq xs:dateTime('2002-04-02T23:00:00+06:00')", "(true)"),
        ("xs:dateTime('2002-04-02T12:00:00') eq xs:dateTime('2002-04-02T17:00:00')", "(false)"),
        ("xs:dateTime('2002-04-02T12:00:00') eq xs:dateTime('2002-04-02T12:00:00')", "(true)"),
        ("xs:dateTime('2002-04-02T23:00:00-04:00') eq xs:dateTime('2002-04-03T02:00:00-01:00')", "(true)"),
        ("xs:dateTime('1999-12-31T24:00:00') eq xs:dateTime('2000-01-01T00:00:00')", "(true)"),
        ("xs:dateTime('2005-04-04T24:00:00') eq xs:dateTime('2005-04-04T00:00:00')", "(false)"),
        ("xs:date('2004-12-25Z') eq xs:date('2004-12-25+07:00')", "(false)"),
        ("xs:date('2004-12-25-12:00') eq xs:date('2004-12-26+12:00')", "(true)"),
        ("xs:date('2004-12-25Z') lt xs:date('2004-12-25-05:00')", "(true)"),
        ("xs:date('2004-12-25-12:00') lt xs:date('2004-12-26+12:00')", "(false)"),
        ("xs:date('2004-12-25Z') gt xs:date('2004-12-25+07:00')", "(true)"),
        ("xs:date('2004-12-25-12:00') gt xs:date('2004-12-26+12:00')", "(false)"),
        ("xs:time('08:00:00+09:00') eq xs:time('17:00:00-06:00')", "(false)"),
        ("xs:time('21:30:00+10:30') eq xs:time('06:00:00-05:00')", "(true)"),
        ("xs:time('24:00:00+01:00') eq xs:time('00:00:00+01:00')", "(true)"),
        ("xs:time('12:00:00') lt xs:time('23:00:00+06:00')", "(false)"),
        ("xs:time('11:00:00') lt xs:time('17:00:00Z')", "(true)"),
        ("xs:time('23:59:59') lt xs:time('24:00:00')", "(false)"),
        ("xs:time('08:00:00+09:00') gt xs:time('17:00:00-06:00')", "(false)"),
        ("xs:gYearMonth('1976-02') eq xs:gYearMonth('1976-03Z')", "(false)"),
        ("xs:gYearMonth('1976-03') eq xs:gYearMonth('1976-03Z')", "(false)"),
        ("xs:gYear('2005-12:00') eq xs:gYear('2005+12:00')", "(false)"),
        ("xs:gYear('1976-05:00') eq xs:gYear('1976')", "(true)"),
        ("xs:gMonthDay('--12-25-14:00') eq xs:gMonthDay('--12-26+10:00')", "(true)"),
        ("xs:gMonthDay('--12-25') eq xs:gMonthDay('--12-26Z')", "(false)"),
        ("xs:gMonth('--12-14:00') eq xs:gMonth('--12+10:00')", "(false)"),
        ("xs:gMonth('--12') eq xs:gMonth('--12Z')", "(false)"),
        ("xs:gDay('---25-14:00') eq xs:gDay('---25+10:00')", "(false)"),
        ("xs:gDay('---12') eq xs:gDay('---12Z')", "(false)"),
    ]);
    // In XSD these two have no order. In XPath one of the relations always holds.
    let (left, right) = ("xs:dateTime('2000-01-01T12:00:00')", "xs:dateTime('2000-01-01T12:00:00Z')");
    for (hours, relation) in [(-1, "gt"), (0, "eq"), (1, "lt")] {
        assert_eq!(result_at(hours, &format!("{left} {relation} {right}")), "(true)", "{hours}");
    }
}

#[test]
fn xp_37_a_date_without_its_year_or_its_day_has_no_order() {
    for (name, literal) in [
        ("xs:gYearMonth", "2000-01"),
        ("xs:gYear", "2000"),
        ("xs:gMonthDay", "--01-01"),
        ("xs:gMonth", "--01"),
        ("xs:gDay", "---01"),
    ] {
        let value = format!("{name}('{literal}')");
        assert_eq!(result(&format!("{value} eq {value}")), "(true)");
        assert_eq!(result(&format!("{value} ne {value}")), "(false)");
        for operator in ["lt", "le", "gt", "ge", "+", "-"] {
            assert_eq!(result(&format!("{value} {operator} {value}")), "XPTY0004", "{name} {operator}");
        }
    }
    assert_results(&[
        ("xs:date('2000-01-01') eq xs:dateTime('2000-01-01T00:00:00')", "XPTY0004"),
        ("xs:dateTimeStamp('2000-01-01T00:00:00Z') lt xs:dateTime('2000-01-01T00:00:01')", "(true)"),
        ("xs:date('2000-01-01') eq '2000-01-01'", "XPTY0004"),
        ("xs:date('2000-01-01') = xs:untypedAtomic('2000-01-01Z')", "(true)"),
    ]);
}

#[test]
fn xp_38_the_components_are_those_of_the_local_value() {
    assert_examples(&[
        ("year-from-dateTime(xs:dateTime('1999-05-31T21:30:00-05:00'))", "(1999)"),
        ("year-from-dateTime(xs:dateTime('1999-12-31T24:00:00'))", "(2000)"),
        ("year-from-dateTime(xs:dateTime('-0044-03-15T00:00:00'))", "(-44)"),
        ("month-from-dateTime(xs:dateTime('1999-12-31T19:20:00-05:00'))", "(12)"),
        (
            "month-from-dateTime(adjust-dateTime-to-timezone(xs:dateTime('1999-12-31T19:20:00-05:00'), xs:dayTimeDuration('PT0S')))",
            "(1)",
        ),
        ("day-from-dateTime(xs:dateTime('1999-12-31T20:00:00-05:00'))", "(31)"),
        ("hours-from-dateTime(xs:dateTime('1999-05-31T08:20:00-05:00'))", "(8)"),
        ("hours-from-dateTime(xs:dateTime('1999-12-31T24:00:00'))", "(0)"),
        ("minutes-from-dateTime(xs:dateTime('1999-05-31T13:30:00+05:30'))", "(30)"),
        ("seconds-from-dateTime(xs:dateTime('1999-05-31T13:20:00-05:00'))", "(xs:decimal(0))"),
        (
            "timezone-from-dateTime(xs:dateTime('1999-05-31T13:20:00-05:00'))",
            "(xs:dayTimeDuration(-PT5H))",
        ),
        ("timezone-from-dateTime(xs:dateTime('2000-06-12T13:20:00Z'))", "(xs:dayTimeDuration(PT0S))"),
        ("timezone-from-dateTime(xs:dateTime('2004-08-27T00:00:00'))", "()"),
        ("year-from-date(xs:date('2000-01-01+05:00'))", "(2000)"),
        ("month-from-date(xs:date('1999-05-31-05:00'))", "(5)"),
        ("day-from-date(xs:date('1999-05-31-05:00'))", "(31)"),
        ("timezone-from-date(xs:date('1999-05-31-05:00'))", "(xs:dayTimeDuration(-PT5H))"),
        ("timezone-from-date(xs:date('2000-06-12'))", "()"),
        ("hours-from-time(xs:time('01:23:00+05:00'))", "(1)"),
        (
            "hours-from-time(adjust-time-to-timezone(xs:time('01:23:00+05:00'), xs:dayTimeDuration('PT0S')))",
            "(20)",
        ),
        ("hours-from-time(xs:time('24:00:00'))", "(0)"),
        ("minutes-from-time(xs:time('13:00:00Z'))", "(0)"),
        ("seconds-from-time(xs:time('13:20:10.5'))", "(xs:decimal(10.5))"),
        ("timezone-from-time(xs:time('13:20:00-05:00'))", "(xs:dayTimeDuration(-PT5H))"),
        ("timezone-from-time(xs:time('13:20:00'))", "()"),
        ("year-from-date(())", "()"),
        ("timezone-from-time(())", "()"),
        ("year-from-date(xs:dateTime('2000-01-01T00:00:00'))", "XPTY0004"),
    ]);
}

#[test]
fn xp_38_adjusting_the_offset_keeps_the_instant() {
    assert_examples(&[
        // The examples of sections 10.7.1.1, 10.7.2.1 and 10.7.3.1.
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00'))",
            "(xs:dateTime(2002-03-07T10:00:00-05:00))",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00-07:00'))",
            "(xs:dateTime(2002-03-07T12:00:00-05:00))",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00'), xs:dayTimeDuration('-PT10H'))",
            "(xs:dateTime(2002-03-07T10:00:00-10:00))",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00-07:00'), xs:dayTimeDuration('-PT10H'))",
            "(xs:dateTime(2002-03-07T07:00:00-10:00))",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00-07:00'), xs:dayTimeDuration('PT10H'))",
            "(xs:dateTime(2002-03-08T03:00:00+10:00))",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T00:00:00+01:00'), xs:dayTimeDuration('-PT8H'))",
            "(xs:dateTime(2002-03-06T15:00:00-08:00))",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00'), ())",
            "(xs:dateTime(2002-03-07T10:00:00))",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00-07:00'), ())",
            "(xs:dateTime(2002-03-07T10:00:00))",
        ),
        ("adjust-date-to-timezone(xs:date('2002-03-07'))", "(xs:date(2002-03-07-05:00))"),
        ("adjust-date-to-timezone(xs:date('2002-03-07-07:00'))", "(xs:date(2002-03-07-05:00))"),
        (
            "adjust-date-to-timezone(xs:date('2002-03-07'), xs:dayTimeDuration('-PT10H'))",
            "(xs:date(2002-03-07-10:00))",
        ),
        (
            "adjust-date-to-timezone(xs:date('2002-03-07-07:00'), xs:dayTimeDuration('-PT10H'))",
            "(xs:date(2002-03-06-10:00))",
        ),
        ("adjust-date-to-timezone(xs:date('2002-03-07-07:00'), ())", "(xs:date(2002-03-07))"),
        ("adjust-time-to-timezone(xs:time('10:00:00'))", "(xs:time(10:00:00-05:00))"),
        ("adjust-time-to-timezone(xs:time('10:00:00-07:00'))", "(xs:time(12:00:00-05:00))"),
        (
            "adjust-time-to-timezone(xs:time('10:00:00'), xs:dayTimeDuration('-PT10H'))",
            "(xs:time(10:00:00-10:00))",
        ),
        (
            "adjust-time-to-timezone(xs:time('10:00:00-07:00'), xs:dayTimeDuration('-PT10H'))",
            "(xs:time(07:00:00-10:00))",
        ),
        ("adjust-time-to-timezone(xs:time('10:00:00-07:00'), ())", "(xs:time(10:00:00))"),
        (
            "adjust-time-to-timezone(xs:time('10:00:00-07:00'), xs:dayTimeDuration('PT10H'))",
            "(xs:time(03:00:00+10:00))",
        ),
        ("adjust-date-to-timezone((), xs:dayTimeDuration('PT10H'))", "()"),
        // An offset is a whole number of minutes and at most 14 hours.
        (
            "adjust-time-to-timezone(xs:time('10:00:00'), xs:dayTimeDuration('PT14H'))",
            "(xs:time(10:00:00+14:00))",
        ),
        ("adjust-time-to-timezone(xs:time('10:00:00'), xs:dayTimeDuration('PT14H1M'))", "FODT0003"),
        ("adjust-time-to-timezone(xs:time('10:00:00'), xs:dayTimeDuration('-PT14H1M'))", "FODT0003"),
        ("adjust-date-to-timezone(xs:date('2002-03-07'), xs:dayTimeDuration('PT1S'))", "FODT0003"),
        ("adjust-date-to-timezone(xs:date('2002-03-07'), xs:dayTimeDuration('PT60.5S'))", "FODT0003"),
        (
            "adjust-date-to-timezone(xs:date('2002-03-07'), xs:dayTimeDuration('P99999999999D'))",
            "FODT0003",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2147483647-12-31T23:00:00Z'), xs:dayTimeDuration('PT2H'))",
            "Year",
        ),
    ]);
}

#[test]
fn xp_38_the_difference_of_two_values_is_a_duration() {
    assert_examples(&[
        // The examples of sections 10.8.1.1 to 10.8.3.1.
        (
            "xs:dateTime('2000-10-30T06:12:00') - xs:dateTime('1999-11-28T09:00:00Z')",
            "(xs:dayTimeDuration(P337DT2H12M))",
        ),
        ("xs:date('2000-10-15-05:00') - xs:date('2000-10-10+02:00')", "(xs:dayTimeDuration(P5DT7H))"),
        ("xs:time('11:12:00Z') - xs:time('04:00:00')", "(xs:dayTimeDuration(PT2H12M))"),
        ("xs:time('11:00:00-05:00') - xs:time('21:30:00+05:30')", "(xs:dayTimeDuration(PT0S))"),
        ("xs:time('17:00:00-06:00') - xs:time('08:00:00+09:00')", "(xs:dayTimeDuration(P1D))"),
        ("xs:time('24:00:00') - xs:time('23:59:59')", "(xs:dayTimeDuration(-PT23H59M59S))"),
        (
            "xs:dateTime('2000-01-01T00:00:00') - xs:dateTime('2000-01-01T00:00:00.000000001')",
            "(xs:dayTimeDuration(-PT0.000000001S))",
        ),
        ("xs:date('2000-01-01') - xs:dateTime('2000-01-01T00:00:00')", "XPTY0004"),
        ("xs:date('2000-01-01') + xs:date('2000-01-01')", "XPTY0004"),
    ]);
    assert_eq!(result_at(0, "xs:date('2000-10-30') - xs:date('1999-11-28')"), "(xs:dayTimeDuration(P337D))");
    assert_eq!(
        result_at(5, "xs:date('2000-10-30') - xs:date('1999-11-28Z')"),
        "(xs:dayTimeDuration(P336DT19H))"
    );
}

#[test]
fn xp_38_a_duration_is_added_to_a_date_or_a_time() {
    assert_results(&[
        // The examples of sections 10.8.4.1 to 10.8.13.1.
        (
            "xs:dateTime('2000-10-30T11:12:00') + xs:yearMonthDuration('P1Y2M')",
            "(xs:dateTime(2001-12-30T11:12:00))",
        ),
        (
            "xs:dateTime('2000-10-30T11:12:00') + xs:dayTimeDuration('P3DT1H15M')",
            "(xs:dateTime(2000-11-02T12:27:00))",
        ),
        (
            "xs:dateTime('2000-10-30T11:12:00') - xs:yearMonthDuration('P1Y2M')",
            "(xs:dateTime(1999-08-30T11:12:00))",
        ),
        (
            "xs:dateTime('2000-10-30T11:12:00') - xs:dayTimeDuration('P3DT1H15M')",
            "(xs:dateTime(2000-10-27T09:57:00))",
        ),
        ("xs:date('2000-10-30') + xs:yearMonthDuration('P1Y2M')", "(xs:date(2001-12-30))"),
        ("xs:date('2004-10-30Z') + xs:dayTimeDuration('P2DT2H30M0S')", "(xs:date(2004-11-01Z))"),
        ("xs:date('2000-10-30') - xs:yearMonthDuration('P1Y2M')", "(xs:date(1999-08-30))"),
        ("xs:date('2000-02-29Z') - xs:yearMonthDuration('P1Y')", "(xs:date(1999-02-28Z))"),
        ("xs:date('2000-10-31-05:00') - xs:yearMonthDuration('P1Y1M')", "(xs:date(1999-09-30-05:00))"),
        ("xs:date('2000-10-30') - xs:dayTimeDuration('P3DT1H15M')", "(xs:date(2000-10-26))"),
        ("xs:time('11:12:00') + xs:dayTimeDuration('P3DT1H15M')", "(xs:time(12:27:00))"),
        ("xs:time('23:12:00+03:00') + xs:dayTimeDuration('P1DT3H15M')", "(xs:time(02:27:00+03:00))"),
        ("xs:time('11:12:00') - xs:dayTimeDuration('P3DT1H15M')", "(xs:time(09:57:00))"),
        ("xs:time('08:20:00-05:00') - xs:dayTimeDuration('P23DT10H10M')", "(xs:time(22:10:00-05:00))"),
        // Either operand of an addition can be the duration.
        ("xs:yearMonthDuration('P1M') + xs:date('2000-01-31')", "(xs:date(2000-02-29))"),
        ("xs:dayTimeDuration('PT1H') + xs:time('23:30:00')", "(xs:time(00:30:00))"),
        ("xs:dayTimeDuration('PT1H') - xs:time('23:30:00')", "XPTY0004"),
        ("xs:time('12:00:00') + xs:yearMonthDuration('P0M')", "XPTY0004"),
        ("xs:date('2000-01-01') + xs:duration('P1D')", "XPTY0004"),
        ("xs:date('2000-01-01') + 1", "XPTY0004"),
        ("xs:date('2000-01-01') * 2", "XPTY0004"),
        (
            "(xs:dateTimeStamp('2000-01-01T00:00:00Z') + xs:dayTimeDuration('PT1S')) instance of xs:dateTimeStamp",
            "(false)",
        ),
        ("xs:date('2147483647-12-31') + xs:dayTimeDuration('P1D')", "Year"),
    ]);
}

#[test]
fn xp_38_a_duration_is_truncated_to_nine_digits_of_a_second() {
    assert_results(&[
        // Section 10.1.1 requires 00:00:00 when a time underflows.
        ("xs:time('00:00:00') + xs:dayTimeDuration('PT0.0000000001S')", "(xs:time(00:00:00))"),
        ("xs:time('00:00:00') - xs:dayTimeDuration('PT0.0000000001S')", "(xs:time(00:00:00))"),
        ("xs:time('00:00:00') + xs:dayTimeDuration('PT0.0000000019S')", "(xs:time(00:00:00.000000001))"),
        ("xs:time('00:00:00') - xs:dayTimeDuration('PT0.0000000019S')", "(xs:time(23:59:59.999999999))"),
        (
            "xs:dateTime('2000-01-01T00:00:00') + xs:dayTimeDuration('-PT0.0000000019S')",
            "(xs:dateTime(1999-12-31T23:59:59.999999999))",
        ),
        // A seventh of a day is 12,342 and 6/7 seconds.
        (
            "xs:dateTime('2000-01-01T00:00:00Z') + xs:dayTimeDuration('P1D') div 7",
            "(xs:dateTime(2000-01-01T03:25:42.857142857Z))",
        ),
        (
            "xs:dateTime('2000-01-01T00:00:00Z') + xs:dayTimeDuration('P1D') div 7 lt xs:dateTime('2000-01-02T00:00:00Z')",
            "(true)",
        ),
        (
            "for $d in xs:dayTimeDuration('P1D') div 7, $t in xs:time('01:00:00') return ($t + $d - $d, $t - $d + $d)",
            "(xs:time(01:00:00), xs:time(01:00:00))",
        ),
        // Any time before midnight belongs to the day before, so nothing is truncated for a date.
        ("xs:date('2000-01-02') - xs:dayTimeDuration('PT0.0000000001S')", "(xs:date(2000-01-01))"),
        ("xs:date('2000-01-02') + xs:dayTimeDuration('PT0.0000000001S')", "(xs:date(2000-01-02))"),
        (
            "for $d in xs:dayTimeDuration('P1D') div 7 return xs:date('2000-01-01') + $d - $d",
            "(xs:date(1999-12-31))",
        ),
        // A year that exceeds the limit of the crate has nothing to do with digits.
        ("xs:dateTime('2147483647-12-31T23:59:59') + xs:dayTimeDuration('PT1.0000000001S')", "Year"),
    ]);
}

#[test]
fn xp_38_a_date_and_a_time_are_joined_with_the_offset_of_either() {
    assert_results(&[
        ("dateTime(xs:date('1999-12-31'), xs:time('12:00:00'))", "(xs:dateTime(1999-12-31T12:00:00))"),
        ("dateTime(xs:date('1999-12-31'), xs:time('24:00:00'))", "(xs:dateTime(1999-12-31T00:00:00))"),
        (
            "dateTime(xs:date('1999-12-31+01:00'), xs:time('12:00:00.25'))",
            "(xs:dateTime(1999-12-31T12:00:00.25+01:00))",
        ),
        ("dateTime(xs:date('1999-12-31'), xs:time('12:00:00Z'))", "(xs:dateTime(1999-12-31T12:00:00Z))"),
        (
            "dateTime(xs:date('1999-12-31Z'), xs:time('12:00:00+00:00'))",
            "(xs:dateTime(1999-12-31T12:00:00Z))",
        ),
        ("dateTime(xs:date('1999-12-31Z'), xs:time('12:00:00+01:00'))", "FORG0008"),
        ("dateTime((), xs:time('12:00:00'))", "()"),
        ("dateTime(xs:date('1999-12-31'), ())", "()"),
    ]);
}
