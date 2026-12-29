//! The literals of the three datatypes.

use crate::expectations::{assert_literals, assert_refused};
use xsd_rs::temporal::{DayTimeDuration, Duration, YearMonthDuration};

#[test]
fn dur_2_a_literal_has_fields_behind_a_p() {
    assert_literals::<Duration>(&[
        "P1Y",
        "P1M",
        "P1D",
        "PT1H",
        "PT1M",
        "PT1S",
        "PT1.5S",
        "P1Y2M3DT4H5M6.7S",
        "-P1D",
        "P0Y",
        "PT0S",
        "-PT0S",
        "P1YT1S",
        "P1MT1M",
        "P1Y3DT5M",
        "P001Y",
        "PT36H",
        "P13M",
    ]);
}

#[test]
fn dur_4_the_fields_have_one_order_and_one_sign() {
    assert_refused::<Duration>(&[
        ("", 0),
        ("P", 1),
        ("-", 1),
        ("-P", 2),
        ("PT", 2),
        ("P1YT", 4),
        ("P0", 2),
        // A designator on the wrong side of the `T`.
        ("P1S", 2),
        ("P1H", 2),
        ("PT1Y", 3),
        ("PT1D", 3),
        // A field that repeats, or that stands before an earlier one.
        ("P1M1Y", 4),
        ("P1Y1Y", 4),
        ("P1D1M", 3),
        ("PT1H1H", 5),
        ("PT1S1M", 4),
        ("PT1HT1M", 4),
        // Another sign, another case and other characters.
        ("+P1D", 0),
        ("P-1D", 1),
        ("--P1D", 1),
        ("p1d", 0),
        ("P1y", 2),
        ("Pt1H", 1),
        ("P1Y 2M", 3),
        (" P1D", 0),
        ("P1D ", 3),
        ("1Y", 0),
        ("P1W", 2),
        ("\u{2212}P1D", 0),
        ("P\u{FF11}D", 1),
    ]);
}

#[test]
fn dur_5_a_fraction_belongs_to_the_seconds_and_has_digits_on_both_sides() {
    assert_literals::<Duration>(&["PT0.5S", "PT1.50S", "PT12H30M12.0S"]);
    assert_refused::<Duration>(&[
        ("PT12H30M12.S", 11),
        ("PT12H30M.5S", 8),
        ("PT.S", 2),
        ("PT1.S", 4),
        ("PT.5S", 2),
        ("PT1,5S", 3),
        ("PT1.5.5S", 5),
        ("P1.5Y", 2),
        ("P1.5M", 2),
        ("P1.5D", 2),
        ("PT1.5H", 5),
        ("PT1.5M", 5),
    ]);
    assert_refused::<DayTimeDuration>(&[("PT1.S", 4), ("PT.5S", 2), ("P1.5D", 2)]);
    assert_refused::<YearMonthDuration>(&[("P1.5Y", 2)]);
}

#[test]
fn ymd_2_a_literal_has_years_and_months_alone() {
    assert_literals::<YearMonthDuration>(&["P1Y", "P1Y2M", "P14M", "-P1M", "P0Y", "-P0M", "P0001Y12M"]);
    assert_refused::<YearMonthDuration>(&[("P1D", 2), ("PT1S", 1), ("P1Y1D", 4), ("P1M1Y", 3), ("P1MT", 3), ("P", 1), ("", 0)]);
}

#[test]
fn dtd_2_a_literal_has_no_years_and_no_months() {
    assert_literals::<DayTimeDuration>(&["P1D", "PT1H", "PT1M", "P1DT1H1M1.5S", "-PT1S", "P0D"]);
    assert_refused::<DayTimeDuration>(&[("P1Y", 2), ("P1M", 2), ("P1Y1D", 2), ("P1DT", 4), ("P", 1), ("PT", 2), ("", 0)]);
}
