//! The functions that read the context (XQuery 1.0 and XPath 2.0 Functions and Operators section 16).

use crate::{
    Context,
    definition::Limits,
    temporal::TimezoneOffset,
    xpath::{
        clock::Clock,
        sequence::Sequence,
        tests::{assert_results, result, result_in},
    },
};
#[cfg(feature = "std")]
use std::format;
use std::{string::String, thread, time::Duration};

/// Evaluates an expression in this context and shows the result.
fn result_at(expression: &str, context: &Context<'_>) -> String {
    result_in(expression, Sequence::EMPTY, &Limits::new(), context)
}

#[test]
fn xp_42_the_three_functions_return_the_time_of_the_context() {
    let context = Context::new().current_date_time("2004-05-12T18:17:15.125+01:00".parse().unwrap());
    for (expression, expected) in [
        ("current-dateTime()", "(xs:dateTime(2004-05-12T18:17:15.125+01:00))"),
        ("current-date()", "(xs:date(2004-05-12+01:00))"),
        ("current-time()", "(xs:time(18:17:15.125+01:00))"),
        ("current-dateTime() instance of xs:dateTimeStamp", "(false)"),
        ("implicit-timezone()", "(xs:dayTimeDuration(PT0S))"),
    ] {
        assert_eq!(result_at(expression, &context), expected, "{expression}");
    }
    let context = context.implicit_timezone(TimezoneOffset::from_minutes(-300).unwrap());
    assert_eq!(result_at("implicit-timezone()", &context), "(xs:dayTimeDuration(-PT5H))");
    // A time that the caller sets keeps its own offset.
    assert_eq!(result_at("current-time()", &context), "(xs:time(18:17:15.125+01:00))");
}

#[test]
fn xp_42_the_time_does_not_change_during_an_assessment() {
    let clock = Clock::new(&Context::new());
    let first = clock.now();
    thread::sleep(Duration::from_millis(2));
    assert_eq!(clock.now(), first);
    assert_eq!(first.is_some(), cfg!(feature = "std"));
    if cfg!(feature = "std") {
        assert_ne!(Clock::new(&Context::new()).now(), first);
    }
}

#[test]
fn the_system_clock_shows_the_implicit_time_zone() {
    let india = Context::partial().implicit_timezone(TimezoneOffset::from_minutes(330).unwrap());
    let known = if cfg!(feature = "std") { "(true)" } else { "NoCurrentTime" };
    for expression in [
        "timezone-from-dateTime(current-dateTime()) eq implicit-timezone()",
        "timezone-from-date(current-date()) eq implicit-timezone()",
        "current-dateTime() gt xs:dateTime('2026-01-01T00:00:00Z')",
        "current-dateTime() eq current-dateTime()",
        // Without a time the answer is unknown, so `castable as` must not return false.
        "current-date() castable as xs:gYear",
    ] {
        assert_eq!(result_at(expression, &india), known, "{expression}");
    }
}

#[test]
#[cfg(feature = "std")]
fn xp_42_the_system_clock_shows_the_same_instant_in_every_time_zone() {
    let in_utc = result_at("string(current-dateTime())", &Context::new());
    let in_utc = in_utc.trim_matches(['(', ')', '"']);
    for minutes in [-840, 0, 330, 840] {
        let context = Context::new().implicit_timezone(TimezoneOffset::from_minutes(minutes).unwrap());
        // The clock is read a second time a little later.
        let passed =
            format!("for $d in current-dateTime() - xs:dateTime('{in_utc}') return ($d ge xs:dayTimeDuration('PT0S'), $d lt xs:dayTimeDuration('PT10M'))");
        assert_eq!(result_at(&passed, &context), "(true, true)", "{minutes}");
    }
}

#[test]
fn xp_42_the_default_collation_is_that_of_code_points() {
    assert_results(&[
        ("default-collation()", "(\"http://www.w3.org/2005/xpath-functions/collation/codepoint\")"),
        ("compare('a', 'b', default-collation())", "(-1)"),
    ]);
    assert_eq!(result("implicit-timezone(1)"), "XPST0017 at 0");
}
