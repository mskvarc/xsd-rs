use crate::{
    kernel::word_text::written,
    temporal::{
        TimezoneOffset,
        canonical::push,
        model::{Properties, TimeOfDay},
    },
};
use alloc::{format, string::String};

/// The canonical representation of a value.
fn text(value: Properties, timezone_offset: Option<TimezoneOffset>) -> String {
    String::from(written(|text| push(text, || (value, timezone_offset))).as_str())
}

#[test]
fn a_year_has_four_digits_or_more() {
    for year in [0, 1, 99, 100, 1999, 9999, 10_000, 12_345, 1_000_000, 99_999_999, 100_000_000, 2_147_483_647] {
        for (year, sign) in [(year, ""), (-year, if year == 0 { "" } else { "-" })] {
            let magnitude = i64::abs(year);
            let of_year = Properties {
                year: Some(year),
                ..Properties::default()
            };
            assert_eq!(text(of_year, None), format!("{sign}{magnitude:04}"));
            let of_month = Properties { month: Some(9), ..of_year };
            assert_eq!(text(of_month, Some(TimezoneOffset::UTC)), format!("{sign}{magnitude:04}-09Z"));
            let of_day = Properties { day: Some(30), ..of_month };
            assert_eq!(text(of_day, None), format!("{sign}{magnitude:04}-09-30"));
        }
    }
    let least = Properties {
        year: Some(-2_147_483_648),
        month: Some(12),
        day: Some(31),
        time: Some(TimeOfDay {
            hour: 23,
            minute: 59,
            second: 59,
            nanosecond: 999_999_999,
        }),
    };
    assert_eq!(text(least, TimezoneOffset::from_minutes(-840)), "-2147483648-12-31T23:59:59.999999999-14:00");
}

#[test]
fn a_datatype_without_a_year_writes_hyphens() {
    for month in 1..=12 {
        let of_month = Properties {
            month: Some(month),
            ..Properties::default()
        };
        assert_eq!(text(of_month, None), format!("--{month:02}"));
        for day in 1..=31 {
            assert_eq!(text(Properties { day: Some(day), ..of_month }, None), format!("--{month:02}-{day:02}"));
            let of_day = Properties {
                day: Some(day),
                ..Properties::default()
            };
            assert_eq!(text(of_day, None), format!("---{day:02}"));
        }
    }
}

#[test]
fn a_time_of_day_writes_what_the_clock_shows() {
    for second in 0..86_400_u32 {
        let [hour, minute, second] = [second / 3600, second / 60 % 60, second % 60].map(|number| u8::try_from(number).unwrap());
        let time = TimeOfDay::whole_second(hour, minute, second);
        let value = Properties {
            time: Some(time),
            ..Properties::default()
        };
        assert_eq!(text(value, None), format!("{hour:02}:{minute:02}:{second:02}"));
    }
}

#[test]
fn a_fraction_ends_before_its_last_zeros() {
    let units = (0..9).map(|places| 10_u64.pow(places));
    for nanosecond in units.flat_map(|unit| [1, 9, 10, 12, 90, 101, 999, 123_456_789].map(|digits| digits * unit % 1_000_000_000)) {
        let nanosecond = u32::try_from(nanosecond).unwrap();
        let value = Properties {
            time: Some(TimeOfDay {
                nanosecond,
                ..TimeOfDay::default()
            }),
            ..Properties::default()
        };
        let digits = format!("{nanosecond:09}");
        let fraction = format!(".{}", digits.trim_end_matches('0'));
        let fraction = if nanosecond == 0 { "" } else { &fraction };
        assert_eq!(text(value, None), format!("00:00:00{fraction}"));
        assert_eq!(text(value, Some(TimezoneOffset::UTC)), format!("00:00:00{fraction}Z"));
    }
}

#[test]
fn an_offset_writes_its_sign_hours_and_minutes() {
    for minutes in -840..=840_i16 {
        let offset = TimezoneOffset::from_minutes(minutes).unwrap();
        let (sign, magnitude) = (if minutes < 0 { '-' } else { '+' }, minutes.abs());
        let expected = if minutes == 0 {
            String::from("Z")
        } else {
            format!("{sign}{:02}:{:02}", magnitude / 60, magnitude % 60)
        };
        assert_eq!(format!("{offset}"), expected);
        assert_eq!(text(Properties::default(), Some(offset)), expected);
    }
}
