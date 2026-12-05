//! Lexical space of the `xsd:time` datatype.

use crate::{TimeValueError, utils::byte_index_of};

use super::{
    LexicalFormOf,
    date_time::parse_time,
    grammar::{all, opt, time, timezone},
    parse_timezone,
};
use crate::macros::str_newtype;

str_newtype! {
    /// Time.
    ///
    /// ```abnf
    /// xsd-time = time [timezone]
    ///
    /// time = hour ":" minute ":" second ["." fraction]
    ///      / "24:00:00" ["." 1*"0"]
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
    /// ```
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Time(str);

    /// Owned Time.
    pub struct TimeBuf(String);

    pub struct InvalidTime;

    datatype: "time",
    as_ref: as_time,
    validate: validate,
}

fn validate(s: &str) -> bool {
    all(s, |s| Some(opt(time(s)?, timezone)))
}

impl Time {
    fn parts(&self) -> Parts<'_> {
        let seconds_end = byte_index_of(self.0.as_bytes(), 8, *b"+-Z").unwrap_or(self.0.len());
        Parts {
            hours: &self.0[..2],
            minutes: &self.0[3..5],
            seconds: &self.0[6..seconds_end],
            timezone: if seconds_end == self.0.len() { None } else { Some(&self.0[seconds_end..]) },
        }
    }
}

impl LexicalFormOf<crate::Time> for Time {
    type ValueError = TimeValueError;

    fn try_as_value(&self) -> Result<crate::Time, TimeValueError> {
        self.parts().to_time()
    }
}

#[derive(Debug, PartialEq, Eq)]
/// Parts of an `xsd:time` lexical representation.
pub struct Parts<'a> {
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
    /// Assembles the parts of an `xsd:time` lexical representation.
    pub fn new(hours: &'a str, minutes: &'a str, seconds: &'a str, timezone: Option<&'a str>) -> Self {
        Self {
            hours,
            minutes,
            seconds,
            timezone,
        }
    }

    fn to_time(&self) -> Result<crate::Time, TimeValueError> {
        // XSD 1.1 maps `24:00:00` to `00:00:00`: a time has no day to roll
        // over.
        let (time, _) = parse_time(self.hours, self.minutes, self.seconds)?;

        Ok(crate::Time::new(time, self.timezone.map(parse_timezone)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let vectors = [
            ("13:07:12+01:00", Parts::new("13", "07", "12", Some("+01:00"))),
            ("12:00:00-05:00", Parts::new("12", "00", "00", Some("-05:00"))),
            ("12:00:00.00001-05:00", Parts::new("12", "00", "00.00001", Some("-05:00"))),
        ];

        for (input, parts) in vectors {
            let lexical_repr = Time::new(input).unwrap();
            assert_eq!(lexical_repr.parts(), parts);

            let value = lexical_repr.try_as_value().unwrap();
            assert_eq!(value.to_string().as_str(), input)
        }
    }

    #[test]
    fn end_of_day() {
        let vectors = [("24:00:00", "00:00:00"), ("24:00:00.000+05:00", "00:00:00+05:00")];

        for (input, expected) in vectors {
            let value = Time::new(input).unwrap().try_as_value().unwrap();
            assert_eq!(value.to_string(), expected, "{input}");
        }
    }

    #[test]
    fn precision() {
        let value = Time::new("00:00:00.1234567890").unwrap().try_as_value().unwrap();
        assert_eq!(value.to_string(), "00:00:00.123456789");

        let lexical_repr = Time::new("00:00:00.0000000001Z").unwrap();
        assert!(matches!(lexical_repr.try_as_value(), Err(crate::TimeValueError::UnsupportedPrecision(_))));
    }
}
