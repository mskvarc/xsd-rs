//! Literals of the datatypes for dates and times.

use crate::{
    draw::Draw,
    literals::{Spelling, number::fraction},
};

/// An offset from UTC that is not zero.
fn offset(draw: &mut Draw) -> String {
    let (sign, hour) = (draw.pick(&["+", "-"]), draw.number(1, 13));
    format!("{sign}{hour:02}:{}", draw.pick(&["00", "00", "00", "30", "45"]))
}

/// UTC in one of its two spellings, or another offset.
fn required_offset(draw: &mut Draw, spelling: Spelling) -> String {
    if draw.chance(45) {
        offset(draw)
    } else if spelling.differs(draw, 15) {
        String::from("+00:00")
    } else {
        String::from("Z")
    }
}

/// No offset in three of ten cases.
fn optional_offset(draw: &mut Draw, spelling: Spelling) -> String {
    if draw.chance(30) { String::new() } else { required_offset(draw, spelling) }
}

/// A day of the years 1970 to 2050.
fn day(draw: &mut Draw) -> String {
    let (year, month) = (draw.number(1970, 2050), draw.number(1, 12));
    let last = match month {
        // The years that a multiple of 100 makes an exception are 2000, which is a leap year, and none else here.
        2 if year % 4 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    format!("{year}-{month:02}-{:02}", draw.number(1, last))
}

/// A time of day. Three of five have a fraction, and one in ten of the fractions that are sent ends in a zero.
fn time_of_day(draw: &mut Draw, spelling: Spelling) -> String {
    let time = format!("{:02}:{:02}:{:02}", draw.number(0, 23), draw.number(0, 59), draw.number(0, 59));
    if draw.chance(40) {
        return time;
    }
    let places = if draw.chance(60) { 3 } else { draw.number(1, 6) };
    let zero = if spelling.differs(draw, 10) { "0" } else { "" };
    format!("{time}.{}{zero}", fraction(draw, places))
}

/// A `dateTime`.
pub(crate) fn date_time(draw: &mut Draw, spelling: Spelling) -> String {
    format!("{}T{}{}", day(draw), time_of_day(draw, spelling), optional_offset(draw, spelling))
}

/// A `dateTimeStamp`, which always has an offset.
pub(crate) fn stamp(draw: &mut Draw, spelling: Spelling) -> String {
    format!("{}T{}{}", day(draw), time_of_day(draw, spelling), required_offset(draw, spelling))
}

/// A `date`.
pub(crate) fn date(draw: &mut Draw, spelling: Spelling) -> String {
    day(draw) + &optional_offset(draw, spelling)
}

/// A `time`.
pub(crate) fn time(draw: &mut Draw, spelling: Spelling) -> String {
    time_of_day(draw, spelling) + &optional_offset(draw, spelling)
}

/// A `gYearMonth`.
pub(crate) fn year_month(draw: &mut Draw, spelling: Spelling) -> String {
    format!("{}-{:02}{}", draw.number(1970, 2050), draw.number(1, 12), optional_offset(draw, spelling))
}

/// A `gYear`.
pub(crate) fn year(draw: &mut Draw, spelling: Spelling) -> String {
    format!("{}{}", draw.number(1970, 2050), optional_offset(draw, spelling))
}

/// A `gMonthDay`.
pub(crate) fn month_day(draw: &mut Draw, spelling: Spelling) -> String {
    format!("--{:02}-{:02}{}", draw.number(1, 12), draw.number(1, 29), optional_offset(draw, spelling))
}

/// A `gDay`.
pub(crate) fn day_of_month(draw: &mut Draw, spelling: Spelling) -> String {
    format!("---{:02}{}", draw.number(1, 31), optional_offset(draw, spelling))
}

/// A `gMonth`.
pub(crate) fn month(draw: &mut Draw, spelling: Spelling) -> String {
    format!("--{:02}{}", draw.number(1, 12), optional_offset(draw, spelling))
}
