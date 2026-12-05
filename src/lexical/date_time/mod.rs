//! Lexical space of the `xsd:dateTime` and `xsd:dateTimeStamp` datatypes.

use jiff::{civil, tz::Offset};

use crate::{DateTimeValueError, InvalidDateTimeValue, UnsupportedPrecision, UnsupportedYear, is_supported_year, utils::byte_index_of};

use super::LexicalFormOf;
use crate::{
    lexical::grammar::{all, byte, day, month, opt, time, timezone, year},
    macros::str_newtype,
};

/// Lexical space of the `xsd:dateTimeStamp` datatype.
pub mod date_time_stamp;
pub use date_time_stamp::{DateTimeStamp, DateTimeStampBuf, InvalidDateTimeStamp};

str_newtype! {
    /// Date and time.
    ///
    /// ```abnf
    /// date-time = year "-" month "-" day %s"T" time [timezone]
    ///
    /// time = hour ":" minute ":" second ["." fraction]
    ///      / "24:00:00" ["." 1*"0"]
    ///
    /// year = [ "-" ] year-number
    ///
    /// year-number = NZDIGIT 3*DIGIT
    ///             / "0" 3DIGIT
    ///
    /// month = "0" NZDIGIT
    ///       / "1" ( "0" / "1" / "2" )
    ///
    /// day = "0" NZDIGIT
    ///     / ("1" / "2") DIGIT
    ///     / "3" ("0" / "1")
    ///
    /// hour = ("0" / "1") DIGIT
    ///      / "2" ("0" / "1" / "2" / "3")
    ///
    /// minute = ("0" / "1" / "2" / "3" / "4" / "5") DIGIT
    ///
    /// second = ("0" / "1" / "2" / "3" / "4" / "5") DIGIT
    ///
    /// fraction = 1*DIGIT
    ///
    /// timezone = ("+" / "-") ((("0" DIGIT / "1" ("0" / "1" / "2" / "3")) ":" minute) / "14:00")
    ///          / %s"Z"
    ///
    /// NZDIGIT = "1" / "2" / "3" / "4" / "5" / "6" / "7" / "8" / "9"
    /// ```
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct DateTime(str);

    /// Owned DateTime.
    pub struct DateTimeBuf(String);

    pub struct InvalidDateTime;

    datatype: "dateTime",
    as_ref: as_date_time,
    validate: validate,
}

fn validate(s: &str) -> bool {
    all(s, |s| Some(opt(date_time(s)?, timezone)))
}

/// ```abnf
/// date-time = year "-" month "-" day %s"T" time
/// ```
pub(crate) fn date_time(s: &[u8]) -> Option<&[u8]> {
    let s = year(s)?;
    let s = byte(s, b'-')?;
    let s = month(s)?;
    let s = byte(s, b'-')?;
    let s = day(s)?;
    time(byte(s, b'T')?)
}

impl DateTime {
    /// Splits this lexical form into its date, time and timezone parts.
    pub fn parts(&self) -> Parts<'_> {
        let year_end = byte_index_of(self.0.as_bytes(), 4, b'-').unwrap();
        let month_end = year_end + 3;
        let day_end = month_end + 3;
        let hour_end = day_end + 3;
        let minute_end = hour_end + 3;
        let second_end = byte_index_of(self.0.as_bytes(), minute_end + 3, *b"+-Z").unwrap_or(self.0.len());

        Parts {
            year: &self.0[..year_end],
            month: &self.0[(year_end + 1)..month_end],
            day: &self.0[(month_end + 1)..day_end],
            hours: &self.0[(day_end + 1)..hour_end],
            minutes: &self.0[(hour_end + 1)..minute_end],
            seconds: &self.0[(minute_end + 1)..second_end],
            timezone: if second_end == self.0.len() { None } else { Some(&self.0[second_end..]) },
        }
    }
}

impl LexicalFormOf<crate::DateTime> for DateTime {
    type ValueError = DateTimeValueError;

    fn try_as_value(&self) -> Result<crate::DateTime, Self::ValueError> {
        self.parts().to_datetime()
    }
}

#[derive(Debug, PartialEq, Eq)]
/// Parts of an `xsd:dateTime` lexical representation.
pub struct Parts<'a> {
    /// Year, four digits or more.
    pub year: &'a str,
    /// Month, two digits.
    pub month: &'a str,
    /// Day of the month, two digits.
    pub day: &'a str,
    /// Hours, two digits.
    pub hours: &'a str,
    /// Minutes, two digits.
    pub minutes: &'a str,
    /// Seconds, with an optional fractional part.
    pub seconds: &'a str,
    /// Timezone offset, if present.
    pub timezone: Option<&'a str>,
}

impl<'a> Parts<'a> {
    /// Assembles the parts of an `xsd:dateTime` lexical representation.
    pub fn new(year: &'a str, month: &'a str, day: &'a str, hours: &'a str, minutes: &'a str, seconds: &'a str, timezone: Option<&'a str>) -> Self {
        Self {
            year,
            month,
            day,
            hours,
            minutes,
            seconds,
            timezone,
        }
    }

    fn to_datetime(&self) -> Result<crate::DateTime, DateTimeValueError> {
        let date = parse_date(self.year, self.month, self.day)?.ok_or(InvalidDateTimeValue)?;
        let time = parse_time(self.hours, self.minutes, self.seconds)?;

        Ok(crate::DateTime::new(join_date_time(date, time)?, self.timezone.map(parse_timezone)))
    }
}

/// Parses an unsigned decimal number of seconds, such as `1.5`, `1.` or
/// `.5`, into whole seconds and nanoseconds.
///
/// Returns [`UnsupportedPrecision`] if a digit past nanoseconds is not zero,
/// and `Ok(None)` if the whole seconds overflow an `i64`.
pub(crate) fn parse_seconds_decimal(decimal: &str) -> Result<Option<(i64, i32)>, UnsupportedPrecision> {
    let (integer, fraction) = decimal.split_once('.').unwrap_or((decimal, ""));
    let (fraction, finer) = fraction.split_at(fraction.len().min(9));
    if finer.bytes().any(|digit| digit != b'0') {
        return Err(UnsupportedPrecision);
    }

    let nanoseconds = fraction.bytes().fold(0, |n, digit| n * 10 + i32::from(digit - b'0')) * 10i32.pow(9 - fraction.len() as u32);
    let seconds = if integer.is_empty() { Some(0) } else { integer.parse().ok() };

    Ok(seconds.map(|seconds| (seconds, nanoseconds)))
}

/// Parses the year of a lexical form.
///
/// Returns [`UnsupportedYear`] if it is outside -9999..=9999.
pub(crate) fn parse_year(year: &str) -> Result<i16, UnsupportedYear> {
    year.parse().ok().filter(|&year| is_supported_year(year)).ok_or(UnsupportedYear)
}

/// Parses the year, month and day of a lexical form into a date.
///
/// Returns `Ok(None)` if they denote no calendar date, such as February 30.
pub(crate) fn parse_date(year: &str, month: &str, day: &str) -> Result<Option<civil::Date>, UnsupportedYear> {
    Ok(civil::Date::new(parse_year(year)?, month.parse().unwrap(), day.parse().unwrap()).ok())
}

/// Parses the hours, minutes and seconds of a lexical form into a time of
/// day, and whether the day rolls over.
///
/// XSD 1.1 maps `24:00:00` to midnight: for `xsd:time` it is `00:00:00`, and
/// for `xsd:dateTime` and `xsd:dateTimeStamp` it is the first instant of the
/// next day. For `24:00:00` this returns `00:00:00` and `true`, and for every
/// other time `false`.
///
/// Returns [`UnsupportedPrecision`] if the seconds are finer than
/// nanoseconds.
pub(crate) fn parse_time(hours: &str, minutes: &str, seconds: &str) -> Result<(civil::Time, bool), UnsupportedPrecision> {
    // The grammar admits two-digit seconds, which cannot overflow.
    let (seconds, nanoseconds) = parse_seconds_decimal(seconds)?.unwrap();
    let hours: i8 = hours.parse().unwrap();
    let rolls_over = hours == 24;

    // The grammar admits hours up to 23, apart from `24:00:00`, and minutes
    // and seconds up to 59. The nanoseconds are below one second.
    let time = civil::Time::new(if rolls_over { 0 } else { hours }, minutes.parse().unwrap(), seconds as i8, nanoseconds).unwrap();

    Ok((time, rolls_over))
}

/// Joins a date and a time of day parsed by [`parse_time`] into a date-time.
///
/// If the day rolls over, the date-time is the first instant of the day
/// after `date`, still in local time: the offset applies after.
///
/// Returns [`UnsupportedYear`] if the day after `date` is past `9999-12-31`.
pub(crate) fn join_date_time(date: civil::Date, (time, rolls_over): (civil::Time, bool)) -> Result<civil::DateTime, UnsupportedYear> {
    let date = if rolls_over { date.tomorrow().map_err(|_| UnsupportedYear)? } else { date };
    Ok(civil::DateTime::from_parts(date, time))
}

/// Parses a timezone, `Z` or `(+|-)hh:mm`, into an offset.
pub(crate) fn parse_timezone(tz: &str) -> Offset {
    if tz == "Z" {
        return Offset::UTC;
    }

    let (sign, hh_mm) = tz.split_at(1);
    let (h, m) = hh_mm.split_once(':').unwrap();
    let seconds = h.parse::<i32>().unwrap() * 3600 + m.parse::<i32>().unwrap() * 60;
    Offset::from_seconds(if sign == "-" { -seconds } else { seconds }).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let vectors = [
            ("2002-05-31T13:07:12+01:00", Parts::new("2002", "05", "31", "13", "07", "12", Some("+01:00"))),
            ("2002-05-31T13:07:12", Parts::new("2002", "05", "31", "13", "07", "12", None)),
            ("-2002-05-31T13:07:12+01:00", Parts::new("-2002", "05", "31", "13", "07", "12", Some("+01:00"))),
            ("2002-10-10T12:00:00-05:00", Parts::new("2002", "10", "10", "12", "00", "00", Some("-05:00"))),
            ("2002-10-10T12:00:00-05:30", Parts::new("2002", "10", "10", "12", "00", "00", Some("-05:30"))),
        ];

        for (input, parts) in vectors {
            let lexical_repr = DateTime::new(input).unwrap();
            assert_eq!(lexical_repr.parts(), parts);

            let value = lexical_repr.try_as_value().unwrap();
            assert_eq!(value.to_string().as_str(), input)
        }
    }
    #[test]
    fn date_range() {
        assert!(matches!(parse_date("9999", "12", "31"), Ok(Some(_))));
        assert!(matches!(parse_date("-9999", "01", "01"), Ok(Some(_))));
        assert!(matches!(parse_date("2002", "02", "30"), Ok(None)));
        assert!(parse_date("10000", "01", "01").is_err());
        assert!(parse_date("-10000", "01", "01").is_err());
        assert!(parse_date("40000", "01", "01").is_err());
    }

    #[test]
    fn unsupported_year() {
        for input in ["202002-10-10T12:00:00.00001-05:00", "-202002-10-10T12:00:00.00001-05:00"] {
            let lexical_repr = DateTime::new(input).unwrap();
            assert!(matches!(lexical_repr.try_as_value(), Err(crate::DateTimeValueError::UnsupportedYear(_))));
        }
    }

    #[test]
    fn invalid_value() {
        let lexical_repr = DateTime::new("2002-02-30T12:00:00").unwrap();
        assert!(matches!(lexical_repr.try_as_value(), Err(crate::DateTimeValueError::Invalid(_))));
    }

    #[test]
    fn end_of_day() {
        let vectors = [
            ("2000-12-31T24:00:00-05:00", "2001-01-01T00:00:00-05:00"),
            ("2000-02-28T24:00:00", "2000-02-29T00:00:00"),
            ("2000-01-01T24:00:00.000Z", "2000-01-02T00:00:00Z"),
        ];

        for (input, expected) in vectors {
            let value = DateTime::new(input).unwrap().try_as_value().unwrap();
            assert_eq!(value.to_string(), expected, "{input}");
        }

        let end_of_day = DateTime::new("2000-01-01T24:00:00Z").unwrap().try_as_value().unwrap();
        let next_day = DateTime::new("2000-01-02T00:00:00Z").unwrap().try_as_value().unwrap();
        assert_eq!(end_of_day, next_day);

        let lexical_repr = DateTime::new("9999-12-31T24:00:00Z").unwrap();
        assert!(matches!(lexical_repr.try_as_value(), Err(crate::DateTimeValueError::UnsupportedYear(_))));
    }

    #[test]
    fn precision() {
        let value = DateTime::new("2000-01-01T00:00:00.1234567890").unwrap().try_as_value().unwrap();
        assert_eq!(value.to_string(), "2000-01-01T00:00:00.123456789");

        let lexical_repr = DateTime::new("2000-01-01T00:00:00.0000000001Z").unwrap();
        assert!(matches!(lexical_repr.try_as_value(), Err(crate::DateTimeValueError::UnsupportedPrecision(_))));
    }
}
