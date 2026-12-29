use crate::{
    error::Limit,
    scan::{
        Scanner,
        fault::{Expected, Fault},
    },
    temporal::{
        TimezoneOffset,
        fragment::{Year, last_day},
        model::TimeOfDay,
    },
};
use alloc::format;

/// Reads a fragment from the start of `text`, with the place where the scanner stands behind it.
fn read<'a, T>(text: &'a str, fragment: impl Fn(&mut Scanner<'a>) -> Result<T, Fault>) -> Result<(T, usize), (usize, Expected)> {
    let mut scanner = Scanner::new(text);
    match fragment(&mut scanner) {
        Ok(value) => Ok((value, scanner.position())),
        Err(fault) => Err((fault.position, fault.reason)),
    }
}

#[test]
fn a_year_has_four_digits_or_more() {
    let year = |text| read(text, Scanner::year).map(|(year, end)| (year.number, end));
    assert_eq!(year("2002-"), Ok((Some(2002), 4)));
    assert_eq!(year("-0044"), Ok((Some(-44), 5)));
    assert_eq!(year("-0000"), Ok((Some(0), 5)));
    assert_eq!(year("12345"), Ok((Some(12_345), 5)));
    assert_eq!(year("200-"), Err((3, Expected::YearLength)));
    assert_eq!(year(""), Err((0, Expected::YearLength)));
    assert_eq!(year("+2002"), Err((0, Expected::YearLength)));
    assert_eq!(year("--2002"), Err((1, Expected::YearLength)));
    assert_eq!(year("02002"), Err((4, Expected::YearZero)));
    assert_eq!(year("-00000"), Err((5, Expected::YearZero)));
}

#[test]
fn a_year_beyond_32_bits_is_read_without_its_number() {
    let year = |text| read(text, Scanner::year).map(|(year, _)| year.number);
    assert_eq!(year("2147483647"), Ok(Some(i32::MAX)));
    assert_eq!(year("-2147483648"), Ok(Some(i32::MIN)));
    assert_eq!(year("2147483648"), Ok(None));
    assert_eq!(year("-2147483649"), Ok(None));
    // 2^64 + 2002, whose remainder modulo 2^64 is a year of its own.
    assert_eq!(year("18446744073709553618"), Ok(None));
}

#[test]
fn leap_years_are_known_for_a_year_of_any_size() {
    let days_of_february = |text| read(text, Scanner::year).map(|(year, _)| last_day(Some(year), 2).0);
    for year in ["0000", "2000", "2004", "-0004", "-0400", "1972", "4294967296", "100000000000000000000400"] {
        assert_eq!(days_of_february(year), Ok(29), "{year}");
    }
    for year in ["0001", "1900", "2002", "-0001", "-0100", "2147483647", "100000000000000000000100"] {
        assert_eq!(days_of_february(year), Ok(28), "{year}");
    }
}

/// Reads a month and a day from a text of these alone.
fn read_month_and_day(text: &str, year: Option<Year>) -> Result<(u8, u8), (usize, Expected)> {
    read(text, |scanner| scanner.month_and_day(year)).map(|(fragments, _)| fragments)
}

#[test]
fn the_length_of_a_month_decides_on_its_last_days() {
    let year = |number, last_four| {
        Some(Year {
            number: Some(number),
            last_four,
        })
    };
    let february = |year| Expected::DayOfMonth { year, month: 2, days: 28 };
    assert_eq!(read_month_and_day("-02-29", None), Ok((2, 29)));
    assert_eq!(read_month_and_day("-02-30", None), Err((4, Expected::DayOfMonthAlone { month: 2, days: 29 })));
    assert_eq!(read_month_and_day("-02-29", year(2000, 2000)), Ok((2, 29)));
    assert_eq!(read_month_and_day("-02-28", year(2002, 2002)), Ok((2, 28)));
    assert_eq!(read_month_and_day("-02-29", year(2002, 2002)), Err((5, february(2002))));
    assert_eq!(read_month_and_day("-02-30", year(2002, 2002)), Err((4, february(2002))));
    assert_eq!(read_month_and_day("-02-3x", year(2002, 2002)), Err((4, february(2002))));
    assert_eq!(read_month_and_day("-02-00", year(2002, 2002)), Err((5, Expected::Day)));
    assert_eq!(read_month_and_day("-02-2x", year(2002, 2002)), Err((5, Expected::Digit)));
    for month in ["01", "03", "05", "07", "08", "10", "12"] {
        let number = month.parse::<u8>().unwrap();
        assert_eq!(read_month_and_day(&format!("-{month}-31"), None), Ok((number, 31)));
        assert_eq!(read_month_and_day(&format!("-{month}-32"), None), Err((5, Expected::Day)));
    }
    for month in ["04", "06", "09", "11"] {
        let number = month.parse::<u8>().unwrap();
        assert_eq!(read_month_and_day(&format!("-{month}-30"), None), Ok((number, 30)));
        let reason = Expected::DayOfMonthAlone { month: number, days: 30 };
        assert_eq!(read_month_and_day(&format!("-{month}-31"), None), Err((5, reason)));
    }
}

#[test]
fn a_month_and_a_day_are_refused_where_the_form_ends() {
    let cases = [
        ("", 0, Expected::Character(b'-')),
        ("10-10", 0, Expected::Character(b'-')),
        ("-1", 2, Expected::Digit),
        ("-00-10", 2, Expected::Month),
        ("-13-10", 2, Expected::Month),
        ("-10", 3, Expected::Character(b'-')),
        ("-10:10", 3, Expected::Character(b'-')),
        ("-10-1", 5, Expected::Digit),
        ("-10-00", 5, Expected::Day),
    ];
    for (text, position, reason) in cases {
        assert_eq!(read_month_and_day(text, None), Err((position, reason)), "{text:?}");
    }
}

#[test]
fn a_time_of_day_gives_its_numbers() {
    let numbers = |time: TimeOfDay| (time.hour, time.minute, time.second, time.nanosecond);
    let time = |text| read(text, Scanner::time_of_day).map(|(time, end)| (time.map(numbers), end));
    assert_eq!(time("13:07:12"), Ok((Ok((13, 7, 12, 0)), 8)));
    assert_eq!(time("23:59:59.5Z"), Ok((Ok((23, 59, 59, 500_000_000)), 10)));
    assert_eq!(time("00:00:00.000000001"), Ok((Ok((0, 0, 0, 1)), 18)));
    assert_eq!(time("00:00:00.12345678900000000000000"), Ok((Ok((0, 0, 0, 123_456_789)), 32)));
    assert_eq!(time("00:00:00.0000000001"), Ok((Err(Limit::SecondFraction), 19)));
    assert_eq!(time("24:00:00"), Ok((Ok((24, 0, 0, 0)), 8)));
    assert_eq!(time("24:00:00.00"), Ok((Ok((24, 0, 0, 0)), 11)));
}

#[test]
fn a_time_of_day_is_refused_where_no_time_goes_on() {
    let cases = [
        ("", 0, Expected::Digit),
        ("1:00:00", 1, Expected::Digit),
        ("25:00:00", 1, Expected::Hour),
        ("30:00:00", 0, Expected::Hour),
        ("12", 2, Expected::Character(b':')),
        ("12:60:00", 3, Expected::Minute),
        ("12:00:60", 6, Expected::Second),
        ("12:00", 5, Expected::Character(b':')),
        ("12:00:00.", 9, Expected::Digit),
        ("24:01:00", 4, Expected::EndOfDay),
        ("24:10:00", 3, Expected::EndOfDay),
        ("24:00:01", 7, Expected::EndOfDay),
        ("24:00:00.", 9, Expected::Digit),
        ("24:00:00.0010", 11, Expected::EndOfDay),
    ];
    for (text, position, reason) in cases {
        assert_eq!(read(text, Scanner::time_of_day), Err((position, reason)), "{text:?}");
    }
}

#[test]
fn an_offset_is_at_most_14_hours() {
    let offset = |text| read(text, Scanner::offset).map(|(offset, end)| (offset.map(TimezoneOffset::minutes), end));
    assert_eq!(offset(""), Ok((None, 0)));
    assert_eq!(offset("z"), Ok((None, 0)));
    assert_eq!(offset("Z"), Ok((Some(0), 1)));
    assert_eq!(offset("-00:00"), Ok((Some(0), 6)));
    assert_eq!(offset("+05:30"), Ok((Some(330), 6)));
    assert_eq!(offset("-14:00"), Ok((Some(-840), 6)));
    assert_eq!(offset("+13:59"), Ok((Some(839), 6)));
    assert_eq!(offset("+14:01"), Err((5, Expected::Offset)));
    assert_eq!(offset("+14:30"), Err((4, Expected::Offset)));
    assert_eq!(offset("+15:00"), Err((2, Expected::Offset)));
    assert_eq!(offset("+01:60"), Err((4, Expected::Minute)));
    assert_eq!(offset("+0100"), Err((3, Expected::OffsetColon)));
    assert_eq!(offset("+01"), Err((3, Expected::OffsetColon)));
    assert_eq!(offset("+1:00"), Err((2, Expected::Digit)));
}
