//! The canonical fragments.

use crate::expectations::{assert_canonical, read};
use xsd_rs::temporal::{Date, DateTime, DateTimeStamp, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, TimezoneOffset};

#[test]
fn tm_31_a_year_is_written_with_four_digits_at_least() {
    for (year, text) in [
        (0, "0000"),
        (7, "0007"),
        (-44, "-0044"),
        (9999, "9999"),
        (-9999, "-9999"),
        (10_000, "10000"),
        (12_345, "12345"),
        (-10_000, "-10000"),
        (2_147_483_647, "2147483647"),
        (-2_147_483_648, "-2147483648"),
    ] {
        assert_eq!(GYear::new(year).unwrap().to_string(), text);
    }
    assert_canonical::<GYear>(&[("-0000", "0000")]);
}

#[test]
fn tm_32_a_month_a_day_an_hour_and_a_minute_are_written_with_two_digits() {
    assert_eq!(DateTime::new(2002, 1, 2, 3, 4, 5).unwrap().to_string(), "2002-01-02T03:04:05");
    assert_eq!(DateTime::new(2002, 10, 20, 13, 40, 50).unwrap().to_string(), "2002-10-20T13:40:50");
}

#[test]
fn tm_33_the_fraction_of_a_second_ends_in_no_zero() {
    let fractions = [
        (0, "12:00:00"),
        (1, "12:00:00.000000001"),
        (10, "12:00:00.00000001"),
        (500_000_000, "12:00:00.5"),
        (120_000_000, "12:00:00.12"),
        (100_000_001, "12:00:00.100000001"),
        (999_999_999, "12:00:00.999999999"),
    ];
    for (nanosecond, text) in fractions {
        let time = Time::new(12, 0, 0).and_then(|time| time.with_nanosecond(nanosecond)).unwrap();
        assert_eq!(time.to_string(), text);
    }
    assert_canonical::<Time>(&[("12:00:00.500", "12:00:00.5"), ("12:00:05.000", "12:00:05")]);
}

#[test]
fn tm_34_an_offset_is_z_or_a_sign_with_hours_and_minutes() {
    let offsets = [
        (0, "Z"),
        (1, "+00:01"),
        (-1, "-00:01"),
        (330, "+05:30"),
        (-330, "-05:30"),
        (840, "+14:00"),
        (-840, "-14:00"),
    ];
    for (minutes, text) in offsets {
        let offset = TimezoneOffset::from_minutes(minutes).unwrap();
        assert_eq!(offset.to_string(), text);
        assert_eq!(GYear::new(2002).unwrap().replace_timezone_offset(offset).to_string(), format!("2002{text}"));
    }
}

#[test]
fn tm_35_a_value_is_written_with_its_own_offset_and_never_with_the_hour_24() {
    assert_canonical::<DateTime>(&[
        ("2002-10-10T12:00:00-05:00", "2002-10-10T12:00:00-05:00"),
        ("1999-12-31T24:00:00-05:00", "2000-01-01T00:00:00-05:00"),
    ]);
    assert_canonical::<DateTimeStamp>(&[("2002-10-10T12:00:00+00:00", "2002-10-10T12:00:00Z")]);
    assert_canonical::<Date>(&[("2002-10-10-00:00", "2002-10-10Z")]);
    assert_canonical::<Time>(&[("24:00:00.0+01:00", "00:00:00+01:00")]);
    assert_canonical::<GYearMonth>(&[("2002-10+00:00", "2002-10Z")]);
    assert_canonical::<GMonthDay>(&[("--10-11+14:00", "--10-11+14:00")]);
    assert_canonical::<GDay>(&[("---05-00:00", "---05Z")]);
    assert_canonical::<GMonth>(&[("--05-00:00", "--05Z")]);
}

#[test]
fn a_width_and_a_fill_apply_to_the_whole_text() {
    assert_eq!(format!("[{:>12}]", read::<Date>("2002-10-10")), "[  2002-10-10]");
    assert_eq!(format!("[{:*<9}]", read::<GDay>("---05Z")), "[---05Z***]");
    assert_eq!(format!("[{:^3}]", TimezoneOffset::UTC), "[ Z ]");
    assert_eq!(
        format!(
            "[{:.<4}{:.^4}{:.>4}{:3}]",
            TimezoneOffset::UTC,
            TimezoneOffset::UTC,
            TimezoneOffset::UTC,
            TimezoneOffset::UTC
        ),
        "[Z....Z.....ZZ  ]"
    );
    assert_eq!(format!("{:2}", read::<GMonth>("--02")), "--02");
}

#[test]
fn a_precision_does_not_cut_a_date_a_time_or_an_offset() {
    assert_eq!(format!("{:.4}", read::<DateTime>("2002-10-10T12:00:00")), "2002-10-10T12:00:00");
    assert_eq!(format!("[{:*>12.0}]", read::<Date>("2002-10-10")), "[**2002-10-10]");
    assert_eq!(format!("{:.4}", TimezoneOffset::from_minutes(330).unwrap()), "+05:30");
}

#[test]
fn a_date_or_a_time_is_shown_as_its_text() {
    assert_eq!(
        format!("{:?}", read::<DateTime>("2002-10-10T12:00:00.50-05:00")),
        "DateTime(2002-10-10T12:00:00.5-05:00)"
    );
    assert_eq!(
        format!("{:?}", read::<DateTimeStamp>("2002-10-10T12:00:00Z")),
        "DateTimeStamp(2002-10-10T12:00:00Z)"
    );
    assert_eq!(format!("{:?}", read::<Date>("2002-10-10")), "Date(2002-10-10)");
    assert_eq!(format!("{:?}", read::<Time>("24:00:00")), "Time(00:00:00)");
    assert_eq!(format!("{:?}", read::<GYearMonth>("2002-10")), "GYearMonth(2002-10)");
    assert_eq!(format!("{:?}", read::<GYear>("-0044")), "GYear(-0044)");
    assert_eq!(format!("{:?}", read::<GMonthDay>("--02-29")), "GMonthDay(--02-29)");
    assert_eq!(format!("{:?}", read::<GDay>("---31")), "GDay(---31)");
    assert_eq!(format!("{:?}", read::<GMonth>("--12Z")), "GMonth(--12Z)");
    assert_eq!(format!("{:?}", TimezoneOffset::from_minutes(330)), "Some(TimezoneOffset(+05:30))");
}
