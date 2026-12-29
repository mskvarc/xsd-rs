//! What a scanner reports for a literal that is not in the lexical space.

use crate::scan::Scanner;
use core::fmt;

/// The place where a literal stops being the start of a valid one, and what the grammar has there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fault {
    /// The byte offset at which no continuation can make the literal valid. It is the length of the literal when the
    /// literal ends too early.
    pub(crate) position: usize,
    /// What the grammar has at that place.
    pub(crate) reason: Expected,
}

impl Fault {
    /// The same fault of `literal`, whose reason is the whitespace around the literal where that is at the place.
    #[cold]
    pub(crate) fn within(self, literal: &str) -> Fault {
        Scanner::at(literal, self.position).fault(self.reason)
    }
}

/// What the grammar has at the place of a [`Fault`].
///
/// `Display` writes a clause that follows "because". It never speaks of the place, because the reason of an error is also
/// shown without one. The type has eight bytes, so that a [`Fault`] fits two registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Expected {
    /// No whitespace, which stands before or behind everything else in the literal.
    WhiteSpace,
    /// This ASCII character.
    Character(u8),
    /// A digit.
    Digit,
    /// The end of the literal, which has everything that it can have.
    End,
    /// The rest of an integer.
    Integer,
    /// The rest of a decimal number.
    Decimal,
    /// The start or the rest of a floating-point number, or one of the special values.
    Float,
    /// Another digit of a year, which has four or more.
    YearLength,
    /// The end of a year that starts with a zero.
    YearZero,
    /// A month from 01 to 12.
    Month,
    /// A day from 01 to 31.
    Day,
    /// A day that this month of this year has.
    DayOfMonth {
        /// The year.
        year: i32,
        /// The month, from 1 to 12.
        month: u8,
        /// The number of days of the month.
        days: u8,
    },
    /// A day that this month has, for a datatype without a year and for a year that does not fit an `i32`.
    DayOfMonthAlone {
        /// The month, from 1 to 12.
        month: u8,
        /// The largest number of days of the month.
        days: u8,
    },
    /// An hour from 00 to 24.
    Hour,
    /// A minute from 00 to 59.
    Minute,
    /// A second from 00 to 59.
    Second,
    /// A zero, because the hour is 24.
    EndOfDay,
    /// The hours or the minutes of a time zone offset of at most 14 hours.
    Offset,
    /// The colon between the hours and the minutes of a time zone offset.
    OffsetColon,
    /// A time zone offset.
    MissingOffset,
    /// A time zone offset or the end, behind this last field of a date or a time.
    OffsetAfter(Field),
    /// The next part of a duration.
    Duration,
    /// The next part of a duration of years and months.
    YearMonthDuration,
    /// The next part of a duration of days, hours, minutes and seconds.
    DayTimeDuration,
    /// `true`, `false`, `1` or `0`.
    Boolean,
    /// A character that XML 1.0 allows.
    XmlCharacter,
    /// Any character but a tab, a line feed and a carriage return.
    LineBreak,
    /// The start of a word, because a space stands alone and between two words.
    Word,
    /// An item of a list, because a single space stands between two items.
    Item,
    /// The rest of an item or a single space behind it, and no other whitespace.
    Separator,
    /// A character that a name can start with.
    NameStart,
    /// A character that a name can hold.
    NameCharacter,
    /// Any character of a name but a colon.
    Colon,
    /// The rest of a language tag.
    Language,
    /// A letter from A to Z of either case.
    Letter,
    /// A letter or a digit of ASCII.
    LetterOrDigit,
    /// A hyphen or the end, because a part of a language tag has eight characters at most.
    SubtagLength,
    /// A hexadecimal digit.
    HexDigit,
    /// A character of the Base64 alphabet.
    Base64Character,
    /// A character that completes a group of four in Base64.
    Base64Group,
    /// Another character before the padding, because the last one has bits that belong to no octet.
    Base64Padding,
}

/// A field with which the literal of a date or a time can end, apart from the offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Field {
    /// The year.
    Year,
    /// The month.
    Month,
    /// The day.
    Day,
    /// The seconds with their fraction.
    Second,
}

impl Field {
    /// The field as a message names it. The examples tell a reader that a fraction follows a point.
    fn name(self) -> &'static str {
        match self {
            Field::Year => "the year",
            Field::Month => "the month",
            Field::Day => "the day",
            Field::Second => "seconds such as `05` or `05.25`",
        }
    }
}

impl Expected {
    /// The whitespace around a literal, or this reason where something else is at fault.
    ///
    /// The place is at `position`, with `rest` from there to the end. Nobody sees a space at the end of a text, so an answer
    /// that names only what the grammar expects there would seem to be wrong. Whitespace inside a literal is left to the
    /// grammar, because no normalization takes it away.
    pub(super) fn or_white_space(self, position: usize, rest: &[u8]) -> Expected {
        let is_white_space = |byte: &u8| matches!(byte, b' ' | b'\t' | b'\n' | b'\r');
        let is_around = rest.first().is_some_and(is_white_space) && (position == 0 || rest.iter().all(is_white_space));
        if is_around { Expected::WhiteSpace } else { self }
    }
}

impl fmt::Display for Expected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Expected::Character(byte) => return write!(f, "`{}` is expected", char::from(byte)),
            Expected::DayOfMonth { year, month, days } => {
                let of_the_year = if year < 1000 { " of the year" } else { "" };
                return write!(f, "{}{of_the_year} {year} has {days} days", name_of(month));
            }
            Expected::DayOfMonthAlone { month: 2, days: 28 } => "February has 28 days in that year",
            Expected::DayOfMonthAlone { month: 2, days } => return write!(f, "February has at most {days} days"),
            Expected::DayOfMonthAlone { month, days } => return write!(f, "{} has {days} days", name_of(month)),
            Expected::OffsetAfter(field) => return write!(f, "only a time zone offset, as in `Z` or `+01:00`, can follow {}", field.name()),
            Expected::WhiteSpace => "the literal has whitespace around it, and none is allowed there",
            Expected::Digit => "a digit is expected",
            Expected::End => "nothing can follow a complete literal",
            Expected::Integer => "an integer is written with digits alone, after an optional sign",
            Expected::Decimal => "a decimal number is written with digits and at most one point, after an optional sign",
            Expected::Float => "a floating-point number is written as in `-1.5E3`, `INF`, `-INF` or `NaN`",
            Expected::YearLength => "a year has at least four digits, and `-` is its only sign",
            Expected::YearZero => "a year of more than four digits does not start with a zero",
            Expected::Month => "a month is a number from 01 to 12",
            Expected::Day => "a day is a number from 01 to 31",
            Expected::Hour => "an hour is a number from 00 to 24",
            Expected::Minute => "a minute is a number from 00 to 59",
            Expected::Second => "a second is a number from 00 to 59",
            Expected::EndOfDay => "the hour 24 has no minutes and no seconds",
            Expected::Offset => "a time zone offset is at most 14:00 in either direction",
            Expected::OffsetColon => "a time zone offset is written as in `Z` or `+01:00`",
            Expected::MissingOffset => "a time zone offset, as in `Z` or `+01:00`, is expected",
            Expected::Duration => "a duration is written as in `P1Y2M3DT4H5M6.7S`",
            Expected::YearMonthDuration => "a duration of years and months is written as in `P1Y2M`",
            Expected::DayTimeDuration => "a duration of days and times is written as in `P3DT4H5M6.7S`",
            Expected::Boolean => "`true`, `false`, `1` and `0` are the only literals",
            Expected::XmlCharacter => "XML 1.0 does not allow the character",
            Expected::LineBreak => "a tab, a line feed or a carriage return is not allowed",
            Expected::Word => "a space is allowed only between two words, and only one",
            Expected::Item => "an item of the list is expected",
            Expected::Separator => "a single space separates two items of a list, and no other whitespace does",
            Expected::NameStart => "a character that a name can start with is expected",
            Expected::NameCharacter => "a character that a name can hold is expected",
            Expected::Colon => "a colon is not allowed",
            Expected::Language => "a language tag is written as in `en`, `en-US` or `zh-Hant-TW`",
            Expected::Letter => "a letter from A to Z is expected",
            Expected::LetterOrDigit => "a letter from A to Z or a digit is expected",
            Expected::SubtagLength => "a part of a language tag has at most eight characters",
            Expected::HexDigit => "a hexadecimal digit is expected",
            Expected::Base64Character => "a character of the Base64 alphabet is expected",
            Expected::Base64Group => "the characters of Base64 come in groups of four",
            Expected::Base64Padding => "the character before the padding has bits that belong to no octet",
        })
    }
}

/// The name of a month with fewer than 31 days.
fn name_of(month: u8) -> &'static str {
    match month {
        2 => "February",
        4 => "April",
        6 => "June",
        9 => "September",
        11 => "November",
        _ => "the month",
    }
}
