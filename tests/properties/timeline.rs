//! The order of dates and times on their timeline (XSD 1.1 Part 2 section D.2.1).

use crate::{
    date_time_type::DateTimeType,
    seven_properties::{SECOND, SevenProperties, days_in_month},
};
use std::{
    cmp::Ordering,
    hash::{BuildHasher, BuildHasherDefault, DefaultHasher},
};
use xsd_rs::temporal::{Date, DateTime, DateTimeStamp, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, TimezoneOffset};

/// A date and a time without an offset for the model, whose numbers can be out of range.
fn numbers([year, month, day, hour, minute, second]: [i128; 6]) -> SevenProperties {
    SevenProperties {
        year: Some(year),
        month: Some(month),
        day: Some(day),
        hour: Some(hour),
        minute: Some(minute),
        second: Some(second * SECOND),
        timezone_offset: None,
    }
}

#[test]
fn the_model_carries_numbers_that_are_out_of_range() {
    let cases = [
        // A month below 1 and above 12.
        ([2000, 0, 1, 0, 0, 0], [1999, 12, 1, 0, 0, 0]),
        ([2000, -11, 1, 0, 0, 0], [1999, 1, 1, 0, 0, 0]),
        ([2000, -12, 1, 0, 0, 0], [1998, 12, 1, 0, 0, 0]),
        ([0, 25, 1, 0, 0, 0], [2, 1, 1, 0, 0, 0]),
        // A day below 1 and above the last one. 2000 has 366 days, and 1999 has 365.
        ([2000, 3, 0, 0, 0, 0], [2000, 2, 29, 0, 0, 0]),
        ([1999, 3, 0, 0, 0, 0], [1999, 2, 28, 0, 0, 0]),
        ([2001, 1, -365, 0, 0, 0], [2000, 1, 1, 0, 0, 0]),
        ([2000, 1, -364, 0, 0, 0], [1999, 1, 1, 0, 0, 0]),
        ([2000, 1, 367, 0, 0, 0], [2001, 1, 1, 0, 0, 0]),
        // The time of day goes through every larger number.
        ([2000, 1, 1, 24, 0, 0], [2000, 1, 2, 0, 0, 0]),
        ([2000, 1, 1, 0, -1, 0], [1999, 12, 31, 23, 59, 0]),
        ([2000, 1, 1, 0, 0, -1], [1999, 12, 31, 23, 59, 59]),
        ([1999, 12, 31, 23, 59, 60], [2000, 1, 1, 0, 0, 0]),
        ([2000, 1, 1, 0, -1441, 0], [1999, 12, 30, 23, 59, 0]),
    ];
    for (arguments, expected) in cases {
        assert_eq!(numbers(arguments).new_date_time(), numbers(expected), "{arguments:?}");
    }
}

#[test]
fn the_model_has_the_order_that_the_recommendation_shows() {
    let at_noon = |offset| SevenProperties {
        timezone_offset: offset,
        ..numbers([2002, 10, 10, 12, 0, 0])
    };
    // Section 3.3.7.2 has 12:00:00-05:00 as the instant 17:00:00Z, five hours after 12:00:00Z.
    let hours = |later: SevenProperties, earlier: SevenProperties| (later.time_on_timeline() - earlier.time_on_timeline()) / (3600 * SECOND);
    assert_eq!(hours(at_noon(Some(-300)), at_noon(Some(0))), 5);
    assert_eq!(at_noon(Some(-300)).order(at_noon(Some(0))), Some(Ordering::Greater));
    // Without an offset, noon lies between noon at +14:00 and noon at -14:00, the ends included.
    for offset in [-840, -839, 0, 839, 840] {
        assert_eq!(at_noon(None).order(at_noon(Some(offset))), None, "{offset}");
        assert_eq!(at_noon(Some(offset)).order(at_noon(None)), None, "{offset}");
    }
    let nanosecond_after = SevenProperties {
        second: Some(1),
        ..at_noon(Some(-840))
    };
    assert_eq!(at_noon(None).order(nanosecond_after), Some(Ordering::Less));
    assert_eq!(nanosecond_after.order(at_noon(None)), Some(Ordering::Greater));
    // The first second of the timeline is the first one of the year 1.
    assert_eq!(numbers([1, 1, 1, 0, 0, 0]).time_on_timeline(), 0);
}

/// The date and time that has the place of a value on the timeline. It has the properties of the value, and in place of the
/// absent ones those of 1972-12-31T00:00:00, or the last day of the month where the month is there.
fn on_timeline<T: DateTimeType>(value: T) -> DateTime {
    let properties = value.properties();
    let year = properties.year.unwrap_or(1972);
    let month = properties.month.unwrap_or(12);
    let day = properties.day.unwrap_or_else(|| days_in_month(Some(year), month));
    let [month, day, hour, minute] = [month, day, properties.hour.unwrap_or(0), properties.minute.unwrap_or(0)].map(|number| u8::try_from(number).unwrap());
    let offset = properties
        .timezone_offset
        .and_then(|minutes| TimezoneOffset::from_minutes(minutes.try_into().unwrap()));
    let local = DateTime::new(year.try_into().unwrap(), month, day, hour, minute, 0).unwrap();
    offset.map_or(local, |offset| local.replace_timezone_offset(offset))
}

/// Asserts for every two of the literals, which have no seconds, that the values of `T` have the order of the dates and times
/// on their places, and the one of the model. `==` holds where the order says so, the order turns round with its operands,
/// and equal values have one hash.
fn assert_order<T: DateTimeType>(literals: &[&str]) {
    let hash = |value: T| BuildHasherDefault::<DefaultHasher>::default().hash_one(value);
    let offsets = ["", "Z", "+14:00", "-14:00", "+13:59", "-13:59", "+00:01", "-10:00", "+10:00"];
    let literals = literals.iter().flat_map(|literal| offsets.map(|offset| format!("{literal}{offset}")));
    let values = literals.filter_map(|literal| xsd_rs::parse::<T>(&literal).ok()).collect::<Vec<_>>();
    assert!(values.len() > 20, "{} has only {} values", T::DATATYPE, values.len());
    for a in &values {
        assert_eq!(a.to_string(), a.properties().canonical());
        for b in &values {
            let order = a.partial_cmp(b);
            assert_eq!(order, on_timeline(*a).partial_cmp(&on_timeline(*b)), "{a} and {b}");
            assert_eq!(order, a.properties().order(b.properties()), "{a} and {b}");
            assert_eq!(a == b, order == Some(Ordering::Equal), "{a} and {b}");
            assert_eq!(b.partial_cmp(a), order.map(Ordering::reverse), "{a} and {b}");
            assert!(a != b || hash(*a) == hash(*b), "{a} and {b}");
        }
    }
}

#[test]
fn a_value_has_the_order_of_the_date_time_at_its_place() {
    let dates = [
        "-2147483648-01-01",
        "0000-02-29",
        "1999-12-31",
        "2000-01-01",
        "2000-02-29",
        "2000-03-01",
        "2147483647-12-31",
    ];
    let times = ["00:00:00", "09:59:00", "10:00:00", "12:00:00", "14:00:00", "14:01:00", "23:59:00"];
    let date_times = dates
        .map(|date| [&*format!("{date}T00:00:00"), &*format!("{date}T23:59:00")].map(str::to_owned))
        .concat();
    let date_times = date_times.iter().map(String::as_str).collect::<Vec<_>>();
    assert_order::<DateTime>(&date_times);
    assert_order::<DateTimeStamp>(&date_times);
    assert_order::<Date>(&dates);
    assert_order::<Time>(&times);
    assert_order::<GYearMonth>(&["-2147483648-01", "1999-12", "2000-01", "2000-02", "2001-02", "2147483647-12"]);
    assert_order::<GYear>(&["-2147483648", "-0001", "0000", "1972", "1999", "2000", "2147483647"]);
    assert_order::<GMonthDay>(&["--01-01", "--02-28", "--02-29", "--03-01", "--12-15", "--12-16", "--12-31"]);
    assert_order::<GDay>(&["---01", "---02", "---15", "---16", "---30", "---31"]);
    assert_order::<GMonth>(&["--01", "--02", "--03", "--11", "--12"]);
}
