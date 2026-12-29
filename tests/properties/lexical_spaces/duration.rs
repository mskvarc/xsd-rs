//! The three durations (XSD 1.1 Part 2 sections 3.3.6, 3.4.26 and 3.4.27).

use crate::{
    automaton::Automaton,
    generator::literals,
    lexical_spaces::{assert_on_slots, is_literal},
};
use xsd_rs::temporal::{DayTimeDuration, Duration, YearMonthDuration};

const YEAR_MONTH: &str = "([0-9]+Y([0-9]+M)?|[0-9]+M)";
const TIME: &str = r"T([0-9]+H([0-9]+M)?([0-9]+(\.[0-9]+)?S)?|[0-9]+M([0-9]+(\.[0-9]+)?S)?|[0-9]+(\.[0-9]+)?S)";

const SIGNS: &[&str] = &["", "-", "+"];
const DESIGNATORS: &[&str] = &["P", "p", ""];
const YEARS: &[&str] = &["", "1Y", "12Y", "Y", "0Y"];
const MONTHS: &[&str] = &["", "2M", "M"];
const DAYS: &[&str] = &["", "3D", "D", "3.5D"];
const TIMES: &[&str] = &[
    "", "T", "T1H", "T1H2M", "T1H2M3S", "T2M", "T3S", "T3.S", "T.5S", "T.S", "T3.25S", "TH", "T1H3S", "T1M1H", "T1.5H", "T2M.5S", "t1H",
];
const ALPHABET: &str = "0123456789-+.PYMDTHS ";

/// The expression of the days and the time.
fn day_time() -> String {
    format!("([0-9]+D({TIME})?|{TIME})")
}

#[test]
fn duration() {
    let slots = &[SIGNS, DESIGNATORS, YEARS, MONTHS, DAYS, TIMES];
    assert_on_slots::<Duration>(&format!("-?P({YEAR_MONTH}({day_time})?|{day_time})", day_time = day_time()), slots, ALPHABET);
}

#[test]
fn dur_3_a_literal_matches_all_three_expressions() {
    // The first one is printed with `[0-9]+Y?`, but the expression that the section derives from the three has the years as a
    // whole optional.
    let expressions = [
        r"-?P([0-9]+Y)?([0-9]+M)?([0-9]+D)?(T([0-9]+H)?([0-9]+M)?([0-9]+(\.[0-9]+)?S)?)?",
        ".*[YMDHS].*",
        ".*[^T]",
    ];
    let automata = expressions.map(Automaton::new);
    let slots = &[SIGNS, DESIGNATORS, YEARS, MONTHS, DAYS, TIMES];
    for text in literals(slots, ALPHABET, is_literal::<Duration>) {
        let matches = automata.iter().all(|automaton| automaton.fault(&text).is_none());
        assert_eq!(is_literal::<Duration>(&text), matches, "{text:?}");
    }
}

#[test]
fn year_month_duration() {
    let slots = &[SIGNS, DESIGNATORS, YEARS, MONTHS, &["", "3D"], &["", "T1H", "T"]];
    assert_on_slots::<YearMonthDuration>(&format!("-?P{YEAR_MONTH}"), slots, ALPHABET);
}

#[test]
fn day_time_duration() {
    let slots = &[SIGNS, DESIGNATORS, &["", "1Y"], &["", "2M"], DAYS, TIMES];
    assert_on_slots::<DayTimeDuration>(&format!("-?P{}", day_time()), slots, ALPHABET);
}
