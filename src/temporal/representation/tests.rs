use crate::{
    error::Limit,
    scan::fault::{Expected, Fault, Field},
    temporal::{
        TimezoneOffset,
        model::{Properties, TimeOfDay},
        representation::{self, Written},
    },
};

/// What a literal writes, with its offset.
type Read = Result<(Written, Option<TimezoneOffset>), Fault>;

/// Writes a function that gives what a literal writes, for the scanner of each datatype with an optional offset.
macro_rules! scanners {
    ($($name:ident)*) => {
        $(
            /// What a literal of the datatype writes.
            fn $name(literal: &str) -> Read {
                representation::$name(literal, |written, offset| (written, offset))
            }
        )*
    };
}

scanners!(date_time time date g_year_month g_year g_month_day g_day g_month);

/// What a literal of `xs:dateTimeStamp` writes.
fn date_time_stamp(literal: &str) -> Read {
    representation::date_time_stamp(literal, |written, offset| (written, Some(offset)))
}

/// The scanner of a datatype.
type Scan = fn(&str) -> Read;

/// The scanners of the nine datatypes.
const SCANNERS: [Scan; 9] = [date_time, date_time_stamp, time, date, g_year_month, g_year, g_month_day, g_day, g_month];

#[test]
fn a_literal_gives_the_properties_of_its_datatype() {
    let (year, noon) = (Some(2002), Some(TimeOfDay::whole_second(12, 0, 0)));
    let read = |year, month, day, time| Ok((Ok(Properties { year, month, day, time }), Some(TimezoneOffset::UTC)));
    assert_eq!(date_time("2002-10-11T12:00:00Z"), read(year, Some(10), Some(11), noon));
    assert_eq!(date_time_stamp("2002-10-11T12:00:00Z"), read(year, Some(10), Some(11), noon));
    assert_eq!(time("12:00:00Z"), read(None, None, None, noon));
    assert_eq!(date("2002-10-11Z"), read(year, Some(10), Some(11), None));
    assert_eq!(g_year_month("2002-10Z"), read(year, Some(10), None, None));
    assert_eq!(g_year("2002Z"), read(year, None, None, None));
    assert_eq!(g_month_day("--10-11Z"), read(None, Some(10), Some(11), None));
    assert_eq!(g_day("---11Z"), read(None, None, Some(11), None));
    assert_eq!(g_month("--10Z"), read(None, Some(10), None, None));
}

#[test]
fn a_literal_beyond_a_limit_gives_the_first_one() {
    for (read, limit) in [
        (date_time("2147483648-10-11T12:00:00.0000000001Z"), Limit::Year),
        (date_time_stamp("2002-10-11T12:00:00.0000000001Z"), Limit::SecondFraction),
        (time("12:00:00.0000000001Z"), Limit::SecondFraction),
        (date("-2147483649-10-11Z"), Limit::Year),
        (g_year_month("2147483648-10Z"), Limit::Year),
        (g_year("2147483648Z"), Limit::Year),
    ] {
        assert_eq!(read, Ok((Err(limit), Some(TimezoneOffset::UTC))));
    }
    // The grammar comes before the limits.
    let missing = Fault {
        position: 25,
        reason: Expected::MissingOffset,
    };
    assert_eq!(date_time_stamp("2147483648-10-11T12:00:00"), Err(missing));
}

#[test]
fn each_literal_belongs_to_the_datatypes_of_its_form_alone() {
    let cases = [
        ("2002-10-10T12:00:00", "100000000"),
        ("2002-10-10T12:00:00+13:00", "110000000"),
        ("12:00:00", "001000000"),
        ("2002-10-10", "000100000"),
        ("2002-10", "000010000"),
        ("2002", "000001000"),
        ("--10-10", "000000100"),
        ("---10", "000000010"),
        ("--10", "000000001"),
        ("--10--", "000000000"),
        ("", "000000000"),
    ];
    for (literal, datatypes) in cases {
        let found = SCANNERS.map(|scan| if scan(literal).is_ok() { '1' } else { '0' });
        assert!(datatypes.chars().eq(found), "{literal:?} gave {found:?}");
    }
}

#[test]
fn a_literal_is_refused_where_it_leaves_the_form() {
    let february = Expected::DayOfMonth {
        year: 2002,
        month: 2,
        days: 28,
    };
    let cases = [
        (date("2002-02-30"), 8, february),
        (date("2002-10-10T00:00:00"), 10, Expected::OffsetAfter(Field::Day)),
        (date("2002-10-10Z "), 11, Expected::WhiteSpace),
        (g_year("2002x"), 4, Expected::OffsetAfter(Field::Year)),
        (g_year_month("2002-10 "), 7, Expected::WhiteSpace),
        (date("2002-10-10+14:30"), 14, Expected::Offset),
        (date("2002-13-10"), 6, Expected::Month),
        (date("2002-10"), 7, Expected::Character(b'-')),
        (date_time("2002-10-10 12:00:00"), 10, Expected::Character(b'T')),
        (date_time("2002-10-10T12:00:00 Z"), 19, Expected::OffsetAfter(Field::Second)),
        (date_time("2002-10-10T12:00:00.5-01:00x"), 27, Expected::End),
        (date_time_stamp("2002-10-10T12:00:00"), 19, Expected::MissingOffset),
        (date_time_stamp("2002-10-10T12:00:00z"), 19, Expected::OffsetAfter(Field::Second)),
        (g_year("2002-10-10"), 7, Expected::OffsetColon),
        (g_year_month("2002-10-10"), 10, Expected::OffsetColon),
        (g_month("--10-10"), 7, Expected::OffsetColon),
        (g_day("---01-01"), 8, Expected::OffsetColon),
        (g_month("--13"), 3, Expected::Month),
        (g_month("---1"), 2, Expected::Digit),
        (g_day("--01"), 2, Expected::Character(b'-')),
        (g_day("---32"), 4, Expected::Day),
    ];
    for (result, position, reason) in cases {
        assert_eq!(result, Err(Fault { position, reason }));
    }
}
