//! Dates, times and durations that are added and subtracted (XSD 1.1 Part 2 section E.3.3, and XQuery 1.0 and XPath 2.0
//! Functions and Operators sections 10.6 and 10.8).

use xsd_rs::{
    XsdType,
    error::{ErrorKind, Limit},
    numeric::Decimal,
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GYearMonth, Time, YearMonthDuration},
};

/// The value of a literal.
fn read<T: XsdType>(literal: &str) -> T {
    xsd_rs::parse(literal).unwrap()
}

#[test]
fn the_date_and_the_time_of_a_date_time_keep_its_offset() {
    for offset in ["", "Z", "-05:00", "+14:00"] {
        let value: DateTime = read(&format!("2002-10-10T22:30:00.5{offset}"));
        assert!(value.date().identical(&read(&format!("2002-10-10{offset}"))), "{value}");
        assert!(value.time().identical(&read(&format!("22:30:00.5{offset}"))), "{value}");
    }
    let stamp: DateTimeStamp = read("2002-10-10T22:30:00-05:00");
    assert_eq!(
        (stamp.date().to_string(), stamp.time().to_string()),
        ("2002-10-10-05:00".into(), "22:30:00-05:00".into())
    );
}

#[test]
fn a_date_at_a_time_has_the_one_offset_of_the_two() {
    for (date, time, joined) in [
        ("2002-10-10", "22:30:00.5", "2002-10-10T22:30:00.5"),
        ("2002-10-10-05:00", "22:30:00", "2002-10-10T22:30:00-05:00"),
        ("2002-10-10", "22:30:00-05:00", "2002-10-10T22:30:00-05:00"),
        ("2002-10-10Z", "22:30:00Z", "2002-10-10T22:30:00Z"),
    ] {
        let at = read::<Date>(date).at(read(time)).unwrap();
        assert!(at.identical(&read(joined)), "{at}");
    }
    let error = read::<Date>("2002-10-10Z").at(read("22:30:00+01:00")).unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::ValueSpace, None));
}

#[test]
fn a_duration_moves_a_value_by_its_months_and_then_by_its_seconds() {
    // The first three are the examples of the Recommendation.
    let duration: Duration = read("P1Y3M5DT7H10M3.3S");
    let moved = read::<DateTime>("2000-01-12T12:13:14Z").checked_add(duration);
    assert_eq!(moved.map(|value| value.to_string()).as_deref(), Ok("2001-04-17T19:23:17.3Z"));
    assert_eq!(read::<GYearMonth>("2000-01").checked_add(read::<Duration>("-P3M")), Ok(read("1999-10")));
    assert_eq!(read::<Date>("2000-01-12").checked_add(read::<Duration>("PT33H")), Ok(read("2000-01-13")));
    assert_eq!(
        read::<Date>("2001-01-30-05:00").checked_add(read::<Duration>("P1M1D")),
        Ok(read("2001-03-01-05:00"))
    );
    assert_eq!(read::<Time>("22:00:00").wrapping_add(read::<DayTimeDuration>("PT8H")), Ok(read("06:00:00")));
}

#[test]
fn the_way_back_is_the_duration_in_the_other_direction() {
    let duration: Duration = read("P1Y3M5DT7H10M3.3S");
    let start = read::<DateTime>("2001-04-17T19:23:17.3Z").checked_sub(duration);
    assert_eq!(start.map(|value| value.to_string()).as_deref(), Ok("2000-01-12T12:13:14Z"));
    // The months come first here too.
    let month: Duration = read("P1M");
    let earlier = read::<Date>("2000-03-31").checked_sub(month).unwrap();
    assert_eq!((earlier, earlier.checked_add(month)), (read("2000-02-29"), Ok(read("2000-03-29"))));
    assert_eq!(read::<Date>("2000-03-01").checked_sub(read::<Duration>("-P1M")), Ok(read("2000-04-01")));
    assert_eq!(read::<Time>("06:00:00").wrapping_sub(read::<DayTimeDuration>("PT8H")), Ok(read("22:00:00")));
}

#[test]
fn the_sum_of_two_durations_is_exact_or_an_error() {
    let duration = read::<Duration>;
    assert_eq!(duration("P1Y").checked_add(duration("P1MT0.1S")), Ok(duration("P13MT0.1S")));
    assert_eq!(duration("P1Y1D").checked_sub(duration("P1M")), Ok(duration("P11M1D")));
    let seconds = read::<DayTimeDuration>;
    assert_eq!(seconds("PT59.9S").checked_add(seconds("PT0.1S")), Ok(seconds("PT1M")));
    assert_eq!(seconds("PT0.1S").checked_sub(seconds("PT0.3S")), Ok(seconds("-PT0.2S")));
    let months = read::<YearMonthDuration>;
    assert_eq!(months("P2Y11M").checked_add(months("P3Y3M")), Ok(months("P6Y2M")));
    assert_eq!(months("P2Y11M").checked_sub(months("P3Y3M")), Ok(months("-P4M")));

    let mixed = duration("P1M").checked_sub(duration("P1D")).unwrap_err();
    assert_eq!((mixed.kind(), mixed.limit()), (ErrorKind::ValueSpace, None));
    let long = months("P18446744073709551615M").checked_add(months("P1M")).unwrap_err();
    assert_eq!((long.kind(), long.limit()), (ErrorKind::Unsupported, Some(Limit::DurationMonths)));
    // 2^128 - 1 seconds.
    let long = seconds("PT340282366920938463463374607431768211455S").checked_add(seconds("PT1S")).unwrap_err();
    assert_eq!((long.kind(), long.limit()), (ErrorKind::Unsupported, Some(Limit::DurationSeconds)));
}

#[test]
fn the_parts_of_a_duration_are_the_numbers_of_its_canonical_text() {
    for (sign, literal) in [(1, "P1Y2M3DT4H5M6.7S"), (-1, "-P14M3DT245M6.7S")] {
        let duration: Duration = read(literal);
        assert_eq!((duration.years(), duration.months(), duration.days()), (sign, sign * 2, sign * 3), "{literal}");
        assert_eq!((duration.hours(), duration.minutes()), (sign * 4, sign * 5), "{literal}");
        assert_eq!(duration.seconds(), Decimal::new(sign * 67, 1).unwrap(), "{literal}");
        assert_eq!(duration.total_months(), sign * 14, "{literal}");
        // 3 × 86,400 + 4 × 3,600 + 5 × 60 + 6.7 seconds.
        assert_eq!(duration.total_seconds(), Decimal::new(sign * 2_739_067, 1).unwrap(), "{literal}");
    }
    let months: YearMonthDuration = read("P14M");
    assert_eq!((months.years(), months.months(), months.total_months()), (1, 2, 14));
    let seconds: DayTimeDuration = read("PT25H61M61S");
    assert_eq!((seconds.days(), seconds.hours(), seconds.minutes()), (1, 2, 2));
    assert_eq!((seconds.seconds(), seconds.total_seconds()), (Decimal::from(1), Decimal::from(93_721)));
}

#[test]
fn the_time_between_two_values_is_exact_and_needs_two_offsets_or_none() {
    let start: DateTime = read("1999-11-28T09:00:00Z");
    let end: DateTime = read("2000-10-30T06:12:00-05:00");
    assert_eq!((end.since(start), start.since(end)), (Ok(read("P337DT2H12M")), Ok(read("-P337DT2H12M"))));
    let error = end.since(start.without_timezone_offset()).unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::NoCounterpart, None));
    let stamp = |literal| read::<DateTimeStamp>(literal);
    let between = stamp("2024-03-01T00:00:00.000000001Z").since(stamp("2024-02-28T23:59:59Z"));
    assert_eq!(between.to_string(), "P1DT1.000000001S");
    // A day starts in its own offset, and two times lie on one day.
    assert_eq!(read::<Date>("2000-10-15-05:00").since(read("2000-10-10+02:00")), Ok(read("P5DT7H")));
    assert_eq!(read::<Time>("06:00:00").since(read("22:00:00")), Ok(read("-PT16H")));
}
