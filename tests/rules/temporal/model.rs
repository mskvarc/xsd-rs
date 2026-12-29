//! The seven properties, and how a value is made of them.

use crate::expectations::{EQUAL, LESS, assert_beyond, assert_literals_beyond, assert_no_value, assert_order, read};
use xsd_rs::{
    Datatype,
    XsdType,
    error::{ErrorKind, Limit},
    facet::{Cardinality, Ordered},
    literal::Lexical,
    temporal::{Date, DateTime, DateTimeStamp, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, TimezoneOffset},
};

/// The nine datatypes of the model.
const DATATYPES: [Datatype; 9] = [
    Datatype::DateTime,
    Datatype::DateTimeStamp,
    Datatype::Date,
    Datatype::Time,
    Datatype::GYearMonth,
    Datatype::GYear,
    Datatype::GMonthDay,
    Datatype::GDay,
    Datatype::GMonth,
];

#[test]
fn tm_1_a_value_has_seven_properties_with_their_bounds() {
    let value: DateTime = read("-0044-03-15T07:08:09.25-05:30");
    assert_eq!((value.year(), value.month(), value.day()), (-44, 3, 15));
    assert_eq!((value.hour(), value.minute(), value.second(), value.nanosecond()), (7, 8, 9, 250_000_000));
    assert_eq!(value.timezone_offset().map(TimezoneOffset::minutes), Some(-330));

    let least = DateTime::new(2000, 1, 1, 0, 0, 0).unwrap();
    assert!(least.identical(&read("2000-01-01T00:00:00")));
    let most = DateTime::new(2000, 12, 31, 23, 59, 59)
        .and_then(|value| value.with_nanosecond(999_999_999))
        .unwrap();
    assert!(most.identical(&read("2000-12-31T23:59:59.999999999")));
    for [month, day, hour, minute, second] in [
        [0, 1, 0, 0, 0],
        [13, 1, 0, 0, 0],
        [1, 0, 0, 0, 0],
        [1, 32, 0, 0, 0],
        [1, 1, 24, 0, 0],
        [1, 1, 0, 60, 0],
        [1, 1, 0, 0, 60],
        [u8::MAX; 5],
    ] {
        assert_no_value(DateTime::new(2000, month, day, hour, minute, second));
        assert_no_value(DateTimeStamp::new(2000, month, day, hour, minute, second, TimezoneOffset::UTC));
    }
    assert_no_value(least.with_nanosecond(1_000_000_000));
}

#[test]
fn tm_2_a_datatype_has_some_of_the_properties_and_an_optional_offset() {
    /// Whether `T` has the literal, and whether it has it with an offset too.
    fn has<T: XsdType>(literal: &str) -> (bool, bool) {
        (Lexical::<T>::new(literal).is_ok(), Lexical::<T>::new(&format!("{literal}+01:00")).is_ok())
    }
    let literals = ["2002-10-11T12:13:14", "2002-10-11", "12:13:14", "2002-10", "2002", "--10-11", "---11", "--10"];
    for (index, literal) in literals.into_iter().enumerate() {
        let answers = [
            has::<DateTime>(literal),
            has::<Date>(literal),
            has::<Time>(literal),
            has::<GYearMonth>(literal),
            has::<GYear>(literal),
            has::<GMonthDay>(literal),
            has::<GDay>(literal),
            has::<GMonth>(literal),
        ];
        for (other, answer) in answers.into_iter().enumerate() {
            assert_eq!(answer, (index == other, index == other), "{literal:?}");
        }
    }
}

#[test]
fn tm_3_the_properties_are_the_local_ones() {
    let value: DateTime = read("2002-01-01T00:30:00+14:00");
    // In UTC it is still 31 December 2001.
    assert_eq!((value.year(), value.month(), value.day(), value.hour()), (2002, 1, 1, 0));
    assert_eq!(value.timezone_offset(), TimezoneOffset::from_minutes(840));
    assert_eq!(value.to_string(), "2002-01-01T00:30:00+14:00");
    let moved = value.replace_timezone_offset(TimezoneOffset::UTC);
    assert_eq!(moved.to_string(), "2002-01-01T00:30:00Z");
    assert_eq!(moved.without_timezone_offset().to_string(), "2002-01-01T00:30:00");
}

#[test]
fn tm_4_the_calendar_has_a_year_0() {
    // The day after the last one of 2 BCE is the first one of 1 BCE, and the year after that is 1 CE.
    assert!(read::<DateTime>("-0001-12-31T24:00:00").identical(&read("0000-01-01T00:00:00")));
    assert!(read::<DateTime>("0000-12-31T24:00:00").identical(&read("0001-01-01T00:00:00")));
    assert_eq!(read::<GYear>("0000").year(), 0);
    // The days that the change of the calendar left out in 1582 are days here.
    assert!(read::<DateTime>("1582-10-04T24:00:00").identical(&read("1582-10-05T00:00:00")));
}

#[test]
fn tm_5_a_month_has_the_days_of_its_year() {
    let last_day = |year, month| (1..=32).take_while(|day| Date::new(year, month, *day).is_ok()).count();
    for (year, february) in [
        (2000, 29),
        (2004, 29),
        (0, 29),
        (-4, 29),
        (-400, 29),
        (2_147_483_644, 29),
        (1900, 28),
        (2001, 28),
        (-1, 28),
        (-100, 28),
        (2_147_483_647, 28),
    ] {
        let days = (1..=12).map(|month| last_day(year, month)).collect::<Vec<_>>();
        assert_eq!(days, [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31], "{year}");
    }
}

#[test]
fn tm_6_no_value_has_a_day_that_its_month_does_not_have() {
    for (year, month, day) in [(2001, 2, 29), (1900, 2, 29), (2000, 2, 30), (2002, 4, 31), (2002, 11, 31)] {
        assert_no_value(Date::new(year, month, day));
        assert_no_value(DateTime::new(year, month, day, 0, 0, 0));
        assert_no_value(DateTimeStamp::new(year, month, day, 0, 0, 0, TimezoneOffset::UTC));
    }
    let error = Date::new(2001, 2, 29).unwrap_err();
    assert_eq!(error.to_string(), "not an xs:date, because February 2001 has 28 days");
}

#[test]
fn tm_7_there_is_no_leap_second() {
    // The last minute of 2016 had 61 seconds.
    let error = xsd_rs::parse::<DateTime>("2016-12-31T23:59:60Z").unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(17)));
    assert_no_value(Time::new(23, 59, 60));
    assert!(read::<DateTime>("2016-12-31T23:59:59.999999999Z") < read("2017-01-01T00:00:00Z"));
}

#[test]
fn tm_8_an_offset_has_at_most_14_hours() {
    for minutes in -841..=841 {
        let offset = TimezoneOffset::from_minutes(minutes);
        assert_eq!(offset.map(TimezoneOffset::minutes), (-840..=840).contains(&minutes).then_some(minutes));
    }
}

#[test]
fn tm_19_the_month_after_december_belongs_to_the_next_year() {
    for (last, first) in [
        ("2001-01-31", "2001-02-01"),
        ("2001-02-28", "2001-03-01"),
        ("2001-03-31", "2001-04-01"),
        ("2001-04-30", "2001-05-01"),
        ("2001-05-31", "2001-06-01"),
        ("2001-06-30", "2001-07-01"),
        ("2001-07-31", "2001-08-01"),
        ("2001-08-31", "2001-09-01"),
        ("2001-09-30", "2001-10-01"),
        ("2001-10-31", "2001-11-01"),
        ("2001-11-30", "2001-12-01"),
        ("2001-12-31", "2002-01-01"),
        ("9999-12-31", "10000-01-01"),
        ("-0001-12-31", "0000-01-01"),
    ] {
        assert!(read::<DateTime>(&format!("{last}T24:00:00")).identical(&read(&format!("{first}T00:00:00"))));
        // An offset leads back over the same end of a month.
        assert_order::<Date>(&[(&format!("{first}+14:00"), EQUAL, &format!("{last}-10:00"))]);
    }
}

#[test]
fn tm_20_a_day_beyond_the_month_goes_on_in_the_next_one() {
    for (before, after) in [
        ("2000-02-28", "2000-02-29"),
        ("2000-02-29", "2000-03-01"),
        ("1999-02-28", "1999-03-01"),
        ("1900-02-28", "1900-03-01"),
        ("-0004-02-28", "-0004-02-29"),
    ] {
        assert!(read::<DateTime>(&format!("{before}T24:00:00")).identical(&read(&format!("{after}T00:00:00"))));
        assert_order::<Date>(&[(&format!("{after}+14:00"), EQUAL, &format!("{before}-10:00"))]);
    }
}

#[test]
fn tm_21_seconds_minutes_and_hours_are_carried() {
    assert_order::<DateTime>(&[
        ("2000-01-01T00:00:00+00:01", EQUAL, "1999-12-31T23:59:00Z"),
        ("1999-12-31T23:59:00-00:01", EQUAL, "2000-01-01T00:00:00Z"),
        ("2000-02-28T22:30:59.5-13:31", EQUAL, "2000-02-29T12:01:59.5Z"),
        ("2000-03-01T10:15:00+13:45", EQUAL, "2000-02-29T20:30:00Z"),
        ("1999-12-31T23:59:59.999999999Z", LESS, "2000-01-01T00:00:00Z"),
    ]);
}

#[test]
fn tm_22_absent_properties_stay_absent() {
    let leap_day: GMonthDay = read("--02-29");
    assert_eq!((leap_day.month(), leap_day.day(), leap_day.to_string()), (2, 29, "--02-29".to_owned()));
    let last: GDay = read("---31");
    assert_eq!((last.day(), last.to_string()), (31, "---31".to_owned()));
    // The hour 24 leads into a day that a time does not have.
    let midnight: Time = read("24:00:00");
    assert_eq!((midnight.hour(), midnight.to_string()), (0, "00:00:00".to_owned()));
    for month in 1..=12 {
        assert_eq!(GMonth::new(month).unwrap().month(), month);
    }
    for (value, year, month) in [("2001-02", 2001, 2), ("2000-02", 2000, 2), ("-0001-12", -1, 12)] {
        let value: GYearMonth = read(value);
        assert_eq!((value.year(), value.month()), (year, month));
    }
}

#[test]
fn tm_38_the_nine_datatypes_are_partially_ordered_and_countless() {
    for datatype in DATATYPES {
        assert_eq!(datatype.ordered(), Some(Ordered::Partial), "{datatype}");
        assert_eq!((datatype.bounded(), datatype.numeric()), (Some(false), Some(false)), "{datatype}");
        assert_eq!(datatype.cardinality(), Some(Cardinality::CountablyInfinite), "{datatype}");
    }
}

#[test]
fn tm_39_a_value_beyond_a_limit_is_unsupported_and_its_literal_is_valid() {
    let years = ["2147483648", "-2147483649", "18446744073709553618", "99999999999999999999999"];
    assert_literals_beyond::<GYear>(Limit::Year, &years);
    for year in years {
        assert_literals_beyond::<GYearMonth>(Limit::Year, &[&format!("{year}-12")]);
        assert_literals_beyond::<Date>(Limit::Year, &[&format!("{year}-12-31")]);
        assert_literals_beyond::<DateTime>(Limit::Year, &[&format!("{year}-12-31T00:00:00")]);
        assert_literals_beyond::<DateTimeStamp>(Limit::Year, &[&format!("{year}-12-31T00:00:00Z")]);
    }
    // The value lies in the first year, and the literal is written in the one before it.
    assert_literals_beyond::<DateTime>(Limit::Year, &["-2147483649-12-31T24:00:00"]);
    // The end of the last year lies in the next one. An offset does not move the local year.
    assert_literals_beyond::<DateTime>(Limit::Year, &["2147483647-12-31T24:00:00", "2147483647-12-31T24:00:00+14:00"]);
    for literal in [
        "2147483647-12-31T23:59:59.999999999-14:00",
        "-2147483648-01-01T00:00:00+14:00",
        "-2147483648-12-31T23:59:59.999999999-14:00",
    ] {
        assert_eq!(read::<DateTime>(literal).to_string(), literal);
    }

    let fraction = Limit::SecondFraction;
    assert_literals_beyond::<Time>(fraction, &["00:00:00.0000000001", "00:00:00.12345678900000001Z"]);
    assert_literals_beyond::<DateTime>(fraction, &["2000-01-01T00:00:00.0000000001"]);
    assert_literals_beyond::<DateTimeStamp>(fraction, &["2000-01-01T00:00:00.0000000001Z"]);
    let nine: DateTime = read("2000-01-01T00:00:00.12345678900000000000");
    assert_eq!(nine.nanosecond(), 123_456_789);

    // The last digits of a year say whether it is a leap year, so a day that no month has is told first.
    assert_literals_beyond::<Date>(Limit::Year, &["4294967296-02-29", "-99999999999999999999999600-02-29"]);
    for (literal, position) in [
        ("4294967297-02-29", 15),
        ("99999999999-02-30", 15),
        ("99999999999-02-30T00:00:00.00000000001", 15),
    ] {
        let error = xsd_rs::parse::<DateTime>(literal).unwrap_err();
        assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(position)), "{literal:?}");
    }
}

#[test]
fn tm_39_a_constructor_refuses_a_day_that_no_year_has_before_the_year() {
    for year in [i64::MIN, -2_147_483_649, 2_147_483_648, 4_294_967_296, i64::MAX] {
        assert_beyond(Limit::Year, GYear::new(year));
        assert_beyond(Limit::Year, GYearMonth::new(year, 1));
        assert_beyond(Limit::Year, Date::new(year, 1, 31));
        assert_beyond(Limit::Year, DateTime::new(year, 1, 31, 23, 59, 59));
        assert_beyond(Limit::Year, DateTimeStamp::new(year, 1, 31, 23, 59, 59, TimezoneOffset::UTC));
        assert_no_value(GYearMonth::new(year, 13));
        assert_no_value(Date::new(year, 2, 30));
        assert_no_value(DateTime::new(year, 1, 1, 24, 0, 0));
    }
    // The last four digits of a year decide, however many it has. 60,000 is a leap year, and 60,100 is none.
    assert_eq!(Date::new(60_000, 2, 29).unwrap().to_string(), "60000-02-29");
    assert_no_value(Date::new(60_100, 2, 29));
    // 4,294,967,296 is a leap year.
    assert_beyond(Limit::Year, Date::new(4_294_967_296, 2, 29));
    assert_no_value(Date::new(4_294_967_297, 2, 29));
    assert_eq!(Date::new(i32::MAX.into(), 12, 31).unwrap().year(), 2_147_483_647);
    assert_eq!(Date::new(i32::MIN.into(), 1, 1).unwrap().year(), -2_147_483_648);
}
