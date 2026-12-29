//! `xs:gYearMonth`, `xs:gYear`, `xs:gMonthDay`, `xs:gDay` and `xs:gMonth`.

use crate::expectations::{EQUAL, GREATER, INCOMPARABLE, LESS, assert_canonical, assert_literals, assert_no_value, assert_order, assert_refused, read};
use xsd_rs::{
    XsdType,
    literal::Lexical,
    temporal::{GDay, GMonth, GMonthDay, GYear, GYearMonth, TimezoneOffset},
};

#[test]
fn gym_1_a_g_year_month_has_a_year_and_a_month() {
    let value: GYearMonth = read("-0001-12+05:30");
    assert_eq!((value.year(), value.month()), (-1, 12));
    assert_eq!(value.timezone_offset(), TimezoneOffset::from_minutes(330));
}

#[test]
fn gym_2_a_literal_is_a_year_and_a_month_with_perhaps_an_offset() {
    assert_literals::<GYearMonth>(&["2002-10", "2002-10Z", "-0001-01", "12345-12-14:00"]);
    assert_refused::<GYearMonth>(&[
        ("2002-13", 6),
        ("2002-00", 6),
        ("02-10", 2),
        ("2002-1", 6),
        ("2002", 4),
        ("2002-10-10", 10),
        ("2002-10 ", 7),
    ]);
}

#[test]
fn gym_3_the_canonical_representation_is_the_year_and_the_month_with_the_offset() {
    assert_canonical::<GYearMonth>(&[("2002-10+00:00", "2002-10Z"), ("-0000-01", "0000-01"), ("12345-12-05:30", "12345-12-05:30")]);
}

#[test]
fn gy_1_a_g_year_has_a_year() {
    let value: GYear = read("-0044+02:00");
    assert_eq!((value.year(), value.timezone_offset()), (-44, TimezoneOffset::from_minutes(120)));
}

#[test]
fn gy_2_a_literal_is_a_year_with_perhaps_an_offset() {
    assert_literals::<GYear>(&["2002", "0000", "-0044+02:00", "12345", "2002Z"]);
    assert_refused::<GYear>(&[("200", 3), ("+2002", 0), ("02002", 4), ("2002-10", 7), ("2002-10-10", 7), ("01", 2)]);
}

#[test]
fn gy_3_the_canonical_representation_is_the_year_with_the_offset() {
    assert_canonical::<GYear>(&[("2002-00:00", "2002Z"), ("-0000", "0000"), ("12345+14:00", "12345+14:00")]);
}

#[test]
fn gmd_1_a_g_month_day_has_a_month_and_a_day() {
    let value: GMonthDay = read("--12-25Z");
    assert_eq!((value.month(), value.day()), (12, 25));
    assert_eq!(value.timezone_offset(), Some(TimezoneOffset::UTC));
}

#[test]
fn gmd_2_a_month_has_its_largest_number_of_days() {
    let last_days = (1..=12).map(|month| (1..=32).take_while(|day| GMonthDay::new(month, *day).is_ok()).count());
    assert!(last_days.eq([31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]));
    for (month, day) in [(2, 30), (4, 31), (0, 1), (13, 1), (1, 0), (1, 32)] {
        assert_no_value(GMonthDay::new(month, day));
    }
    let error = GMonthDay::new(2, 30).unwrap_err();
    assert_eq!(error.to_string(), "not an xs:gMonthDay, because February has at most 29 days");
}

#[test]
fn gmd_3_a_literal_is_two_hyphens_a_month_and_a_day_with_perhaps_an_offset() {
    assert_literals::<GMonthDay>(&["--02-29", "--12-25Z", "--01-31+14:00", "--04-30"]);
    assert_refused::<GMonthDay>(&[
        ("--02-30", 5),
        ("--04-31", 6),
        ("--13-01", 3),
        ("-02-29", 1),
        ("--02", 4),
        ("--0229", 4),
        ("---02-29", 2),
        ("2000-02-29", 0),
    ]);
}

#[test]
fn gmd_4_the_canonical_representation_is_the_month_and_the_day_with_the_offset() {
    assert_canonical::<GMonthDay>(&[("--02-29", "--02-29"), ("--12-25+00:00", "--12-25Z"), ("--01-01-05:00", "--01-01-05:00")]);
}

#[test]
fn gmd_5_a_day_is_one_of_the_calendar_in_its_own_offset() {
    assert_order::<GMonthDay>(&[
        ("--12-12+13:00", LESS, "--12-12+11:00"),
        ("--12-25-14:00", EQUAL, "--12-26+10:00"),
        ("--01-31-11:00", EQUAL, "--02-01+13:00"),
        ("--02-28", LESS, "--02-29"),
        ("--02-29", LESS, "--03-01"),
        ("--02-29-14:00", GREATER, "--03-01+14:00"),
        ("--12-25", LESS, "--12-26Z"),
        ("--02-29", INCOMPARABLE, "--03-01+14:00"),
        ("--02-29", INCOMPARABLE, "--02-29Z"),
    ]);
}

#[test]
fn gd_1_a_g_day_has_a_day_from_1_to_31() {
    assert_eq!(read::<GDay>("---31-05:00").day(), 31);
    assert_eq!(read::<GDay>("---31-05:00").timezone_offset(), TimezoneOffset::from_minutes(-300));
    for day in 0..=u8::MAX {
        assert_eq!(GDay::new(day).is_ok(), (1..=31).contains(&day), "{day}");
    }
    assert_no_value(GDay::new(32));
}

#[test]
fn gd_2_a_literal_is_three_hyphens_and_a_day_with_perhaps_an_offset() {
    assert_literals::<GDay>(&["---01", "---31-05:00", "---15Z"]);
    assert_refused::<GDay>(&[("---00", 4), ("---32", 4), ("---1", 4), ("--01", 2), ("----1", 3), ("---01-01", 8), ("01", 0)]);
}

#[test]
fn gd_3_the_canonical_representation_is_the_day_with_the_offset() {
    assert_canonical::<GDay>(&[("---05-00:00", "---05Z"), ("---31", "---31"), ("---01+01:00", "---01+01:00")]);
}

#[test]
fn gd_4_days_are_ordered_by_their_first_moments() {
    // The examples of section 3.3.13.1.
    assert_order::<GDay>(&[
        ("---15", LESS, "---16"),
        ("---15-13:00", GREATER, "---16+13:00"),
        ("---15-11:00", EQUAL, "---16+13:00"),
        ("---15-13:00", INCOMPARABLE, "---16"),
        ("---15-13:00", GREATER, "---16+14:00"),
        ("---15-13:00", LESS, "---16-14:00"),
        ("---01+13:00", LESS, "---31-13:00"),
        ("---15", LESS, "---16Z"),
    ]);
}

#[test]
fn gm_1_a_g_month_has_a_month() {
    let value: GMonth = read("--12+14:00");
    assert_eq!((value.month(), value.timezone_offset()), (12, TimezoneOffset::from_minutes(840)));
    assert_no_value(GMonth::new(0));
    assert_no_value(GMonth::new(13));
}

#[test]
fn gm_2_a_literal_is_two_hyphens_and_a_month_with_perhaps_an_offset() {
    assert_literals::<GMonth>(&["--01", "--12+14:00", "--05Z"]);
    assert_refused::<GMonth>(&[("--00", 3), ("--13", 3), ("--01--", 5), ("--1", 3), ("---01", 2), ("01", 0)]);
}

#[test]
fn gm_3_the_canonical_representation_is_the_month_with_the_offset() {
    assert_canonical::<GMonth>(&[("--05+00:00", "--05Z"), ("--12", "--12"), ("--02-14:00", "--02-14:00")]);
}

#[test]
fn g_1_each_constructor_has_the_values_of_the_literals() {
    assert!(GYearMonth::new(2002, 10).unwrap().identical(&read("2002-10")));
    assert!(GYear::new(-44).unwrap().identical(&read("-0044")));
    assert!(GMonthDay::new(2, 29).unwrap().identical(&read("--02-29")));
    assert!(GDay::new(31).unwrap().identical(&read("---31")));
    assert!(GMonth::new(2).unwrap().identical(&read("--02")));
}

#[test]
fn g_2_the_relations_are_those_of_the_model() {
    assert_order::<GYearMonth>(&[
        ("1976-02", LESS, "1976-03Z"),
        ("1976-03", INCOMPARABLE, "1976-03Z"),
        ("2000-02Z", GREATER, "2000-02+00:01"),
    ]);
    assert_order::<GYear>(&[
        ("1976-05:00", INCOMPARABLE, "1976"),
        ("1999Z", LESS, "2000Z"),
        ("2000", LESS, "2001Z"),
        ("2000Z", EQUAL, "2000+00:00"),
    ]);
    assert_order::<GMonth>(&[
        ("--12", INCOMPARABLE, "--12Z"),
        ("--02", LESS, "--03+14:00"),
        ("--02-14:00", LESS, "--03+14:00"),
        ("--02Z", EQUAL, "--02-00:00"),
    ]);
    assert!(!read::<GMonth>("--02Z").identical(&read("--02+01:00")));
}

#[test]
fn a_literal_of_one_of_the_five_datatypes_is_none_of_the_others() {
    let texts = [
        "2002-10",
        "-0001-01Z",
        "2002",
        "-0044+02:00",
        "--02-29",
        "--12-25Z",
        "---01",
        "---31-05:00",
        "--01",
        "--12+14:00",
        "01",
        "--01--",
    ];
    let found = texts.map(|text| {
        [
            Lexical::<GYearMonth>::new(text).is_ok(),
            Lexical::<GYear>::new(text).is_ok(),
            Lexical::<GMonthDay>::new(text).is_ok(),
            Lexical::<GDay>::new(text).is_ok(),
            Lexical::<GMonth>::new(text).is_ok(),
        ]
        .iter()
        .filter(|is_literal| **is_literal)
        .count()
    });
    assert_eq!(found, [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0]);
}
