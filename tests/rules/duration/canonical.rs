//! The canonical representations.

use crate::expectations::{assert_canonical, read};
use xsd_rs::temporal::{DayTimeDuration, Duration, YearMonthDuration};

#[test]
fn dur_8_the_months_and_the_seconds_are_written_where_they_are_not_zero() {
    assert_canonical::<Duration>(&[
        ("P1YT0S", "P1Y"),
        ("P0Y1D", "P1D"),
        ("P1M30D", "P1M30D"),
        ("-P1Y2M3DT4H5M6.7S", "-P1Y2M3DT4H5M6.7S"),
        ("P0M", "PT0S"),
        ("P0Y", "PT0S"),
        ("-PT0S", "PT0S"),
        ("P0Y0M0DT0H0M0S", "PT0S"),
    ]);
}

#[test]
fn dur_9_months_are_written_as_years_and_months() {
    assert_canonical::<Duration>(&[
        ("P14M", "P1Y2M"),
        ("P11M", "P11M"),
        ("P12M", "P1Y"),
        ("-P24M", "-P2Y"),
        ("P1Y12M", "P2Y"),
        ("P18446744073709551615M", "P1537228672809129301Y3M"),
    ]);
}

#[test]
fn dur_10_seconds_are_written_as_days_hours_minutes_and_seconds() {
    assert_canonical::<Duration>(&[
        ("PT36H", "P1DT12H"),
        ("PT90M", "PT1H30M"),
        ("PT3600S", "PT1H"),
        ("PT86400S", "P1D"),
        ("PT86399S", "PT23H59M59S"),
        ("PT86401S", "P1DT1S"),
        ("PT86460S", "P1DT1M"),
        ("PT59M60S", "PT1H"),
        ("PT9223372036854775807S", "P106751991167300DT15H30M7S"),
        ("PT340282366920938463463374607431768211455S", "P3938453320844195178974243141571391DT8H4M15S"),
    ]);
}

#[test]
fn dur_11_a_fraction_ends_in_no_zero() {
    assert_canonical::<Duration>(&[
        ("PT0.50S", "PT0.5S"),
        ("PT1.000S", "PT1S"),
        ("PT60.10S", "PT1M0.1S"),
        ("PT3599.999999999999S", "PT59M59.999999999999S"),
        ("P1DT0.0S", "P1D"),
    ]);
}

#[test]
fn dur_12_numbers_have_no_zeros_in_front() {
    assert_canonical::<Duration>(&[
        ("P001Y002M003DT004H005M006.7S", "P1Y2M3DT4H5M6.7S"),
        ("PT00.5S", "PT0.5S"),
        ("-PT0.00000000000000000000000000000000000001S", "-PT0.00000000000000000000000000000000000001S"),
        ("P0000D", "PT0S"),
    ]);
}

#[test]
fn ymd_4_the_months_are_written_as_years_and_months() {
    assert_canonical::<YearMonthDuration>(&[("P14M", "P1Y2M"), ("P12M", "P1Y"), ("-P11M", "-P11M"), ("-P1Y012M", "-P2Y")]);
}

#[test]
fn ymd_5_zero_is_written_in_months() {
    assert_canonical::<YearMonthDuration>(&[("P0M", "P0M"), ("P0Y", "P0M"), ("-P0M", "P0M"), ("-P0Y0M", "P0M")]);
    assert_eq!(Duration::from(read::<YearMonthDuration>("P0M")).to_string(), "PT0S");
}

#[test]
fn dtd_4_the_seconds_are_written_as_for_every_duration() {
    assert_canonical::<DayTimeDuration>(&[("PT36H", "P1DT12H"), ("-PT90061.50S", "-P1DT1H1M1.5S"), ("P0D", "PT0S"), ("-PT0.0S", "PT0S")]);
}

#[test]
fn a_width_and_a_fill_apply_to_the_whole_text_of_a_duration() {
    assert_eq!(format!("[{:>8}]", read::<Duration>("P14M")), "[   P1Y2M]");
    assert_eq!(format!("[{:*<6}]", read::<YearMonthDuration>("-P1M")), "[-P1M**]");
    assert_eq!(format!("[{:^7}]", read::<DayTimeDuration>("PT1S")), "[ PT1S  ]");
}

#[test]
fn a_precision_does_not_cut_a_duration() {
    assert_eq!(format!("{:.3}", read::<Duration>("P1Y2M")), "P1Y2M");
    assert_eq!(format!("[{:*>8.2}]", read::<YearMonthDuration>("-P14M")), "[**-P1Y2M]");
    assert_eq!(format!("[{:^7.1}]", read::<DayTimeDuration>("PT1S")), "[ PT1S  ]");
}

#[test]
fn a_duration_is_shown_as_its_text() {
    assert_eq!(format!("{:?}", read::<Duration>("-P14M")), "Duration(-P1Y2M)");
    assert_eq!(format!("{:?}", read::<YearMonthDuration>("P0Y")), "YearMonthDuration(P0M)");
    assert_eq!(format!("{:?}", Some(read::<DayTimeDuration>("PT90S"))), "Some(DayTimeDuration(PT1M30S))");
}
