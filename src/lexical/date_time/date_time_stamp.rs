use crate::{DateTimeStampValueError, InvalidDateTimeStampValue, utils::byte_index_of};

use super::{LexicalFormOf, date_time, join_date_time, parse_date, parse_time, parse_timezone};
use crate::{
    lexical::grammar::{all, timezone},
    macros::str_newtype,
};

str_newtype! {
    /// Date and time with required timezone offset.
    ///
    /// ```abnf
    /// date-time = year "-" month "-" day %s"T" time timezone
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
    pub struct DateTimeStamp(str);

    /// Owned DateTimeStamp.
    pub struct DateTimeStampBuf(String);

    pub struct InvalidDateTimeStamp;

    datatype: "dateTimeStamp",
    as_ref: as_date_time_stamp,
    validate: validate,
}

fn validate(s: &str) -> bool {
    all(s, |s| timezone(date_time(s)?))
}

impl DateTimeStamp {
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
            timezone: &self.0[second_end..],
        }
    }
}

impl LexicalFormOf<crate::DateTimeStamp> for DateTimeStamp {
    type ValueError = DateTimeStampValueError;

    fn try_as_value(&self) -> Result<crate::DateTimeStamp, Self::ValueError> {
        self.parts().to_datetime()
    }
}

#[derive(Debug, PartialEq, Eq)]
/// Parts of an `xsd:dateTimeStamp` lexical representation.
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
    /// Timezone offset, always present.
    pub timezone: &'a str,
}

impl<'a> Parts<'a> {
    /// Assembles the parts of an `xsd:dateTimeStamp` lexical representation.
    pub fn new(year: &'a str, month: &'a str, day: &'a str, hours: &'a str, minutes: &'a str, seconds: &'a str, timezone: &'a str) -> Self {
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

    fn to_datetime(&self) -> Result<crate::DateTimeStamp, DateTimeStampValueError> {
        let date = parse_date(self.year, self.month, self.day)?.ok_or(InvalidDateTimeStampValue)?;
        let time = parse_time(self.hours, self.minutes, self.seconds)?;

        Ok(crate::DateTimeStamp::new(join_date_time(date, time)?, parse_timezone(self.timezone)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let vectors = [
            ("2002-05-31T13:07:12+01:00", Parts::new("2002", "05", "31", "13", "07", "12", "+01:00")),
            ("-2002-05-31T13:07:12+01:00", Parts::new("-2002", "05", "31", "13", "07", "12", "+01:00")),
            ("2002-10-10T12:00:00-05:00", Parts::new("2002", "10", "10", "12", "00", "00", "-05:00")),
            ("2002-10-10T12:00:00-05:30", Parts::new("2002", "10", "10", "12", "00", "00", "-05:30")),
        ];

        for (input, parts) in vectors {
            let lexical_repr = DateTimeStamp::new(input).unwrap();
            assert_eq!(lexical_repr.parts(), parts);

            let value = lexical_repr.try_as_value().unwrap();
            assert_eq!(value.to_string().as_str(), input)
        }
    }
    #[test]
    fn unsupported_year() {
        for input in ["202002-10-10T12:00:00.00001-05:00", "-202002-10-10T12:00:00.00001-05:00"] {
            let lexical_repr = DateTimeStamp::new(input).unwrap();
            assert!(matches!(lexical_repr.try_as_value(), Err(crate::DateTimeStampValueError::UnsupportedYear(_))));
        }
    }

    #[test]
    fn end_of_day() {
        let vectors = [
            ("2000-12-31T24:00:00-05:00", "2001-01-01T00:00:00-05:00"),
            ("2000-02-28T24:00:00+14:00", "2000-02-29T00:00:00+14:00"),
            ("2000-01-01T24:00:00.000Z", "2000-01-02T00:00:00Z"),
        ];

        for (input, expected) in vectors {
            let value = DateTimeStamp::new(input).unwrap().try_as_value().unwrap();
            assert_eq!(value.to_string(), expected, "{input}");
        }

        let end_of_day = DateTimeStamp::new("2000-01-01T24:00:00Z").unwrap().try_as_value().unwrap();
        let next_day = DateTimeStamp::new("2000-01-02T00:00:00Z").unwrap().try_as_value().unwrap();
        assert_eq!(end_of_day, next_day);

        let lexical_repr = DateTimeStamp::new("9999-12-31T24:00:00Z").unwrap();
        assert!(matches!(lexical_repr.try_as_value(), Err(crate::DateTimeStampValueError::UnsupportedYear(_))));
    }

    #[test]
    fn precision() {
        let value = DateTimeStamp::new("2000-01-01T00:00:00.1234567890Z").unwrap().try_as_value().unwrap();
        assert_eq!(value.to_string(), "2000-01-01T00:00:00.123456789Z");

        let lexical_repr = DateTimeStamp::new("2000-01-01T00:00:00.0000000001Z").unwrap();
        assert!(matches!(
            lexical_repr.try_as_value(),
            Err(crate::DateTimeStampValueError::UnsupportedPrecision(_))
        ));
    }
}
