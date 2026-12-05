//! Lexical space of the `xsd:duration` datatype and its restrictions.

use super::{
    LexicalFormOf,
    date_time::parse_seconds_decimal,
    grammar::{all, duration},
};
use crate::{DurationValueError, UnsupportedDuration, macros::str_newtype};
use jiff::SignedDuration;
/// Lexical space of the `xsd:dayTimeDuration` datatype.
pub mod day_time_duration;
pub use day_time_duration::{DayTimeDuration, DayTimeDurationBuf, InvalidDayTimeDuration};

/// Lexical space of the `xsd:yearMonthDuration` datatype.
pub mod year_month_duration;
pub use year_month_duration::{InvalidYearMonthDuration, YearMonthDuration, YearMonthDurationBuf};

str_newtype! {
    /// Duration.
    ///
    /// ```abnf
    /// duration = [ "-" ] %s"P" ((year-month [ day-time ]) / day-time)
    ///
    /// year-month = (year [ month ]) / month
    ///
    /// year = 1*DIGIT %s"Y"
    ///
    /// month = 1*DIGIT %s"M"
    ///
    /// day-time = (day [ time ]) / time
    ///
    /// day = 1*DIGIT %s"D"
    ///
    /// time = %s"T" ((hour [ minute ] [ second ]) / (minute [ second ]) / second)
    ///
    /// hour = 1*DIGIT %s"H"
    ///
    /// minute = 1*DIGIT %s"M"
    ///
    /// second = ((1*DIGIT ["." *DIGIT] ) / "." 1*DIGIT) %s"S"
    /// ```
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Duration(str);

    /// Owned Duration.
    pub struct DurationBuf(String);

    pub struct InvalidDuration;

    datatype: "duration",
    as_ref: as_duration,
    validate: validate,
}

fn validate(s: &str) -> bool {
    all(s, |s| duration(s, b"YMD", true))
}

impl Duration {
    /// Splits this lexical form into its date and time components.
    pub fn parts(&self) -> Parts<'_> {
        enum State {
            Sign,
            DateNumber,
            TimeNumber,
        }

        let mut state = State::Sign;
        let mut result = Parts {
            is_negative: false,
            year: None,
            month: None,
            day: None,
            hour: None,
            minute: None,
            second: None,
        };

        let mut start = 0;

        for (i, c) in self.0.char_indices() {
            state = match state {
                State::Sign => match c {
                    '-' => {
                        result.is_negative = true;
                        State::Sign
                    }
                    'P' => {
                        start = i + 1;
                        State::DateNumber
                    }
                    _ => unreachable!(),
                },
                State::DateNumber => match c {
                    'Y' => {
                        result.year = Some(&self.0[start..i]);
                        start = i + 1;
                        State::DateNumber
                    }
                    'M' => {
                        result.month = Some(&self.0[start..i]);
                        start = i + 1;
                        State::DateNumber
                    }
                    'D' => {
                        result.day = Some(&self.0[start..i]);
                        start = i + 1;
                        State::DateNumber
                    }
                    'T' => {
                        start = i + 1;
                        State::TimeNumber
                    }
                    _ => State::DateNumber,
                },
                State::TimeNumber => match c {
                    'H' => {
                        result.hour = Some(&self.0[start..i]);
                        start = i + 1;
                        State::TimeNumber
                    }
                    'M' => {
                        result.minute = Some(&self.0[start..i]);
                        start = i + 1;
                        State::TimeNumber
                    }
                    'S' => {
                        result.second = Some(&self.0[start..i]);
                        start = i + 1;
                        State::TimeNumber
                    }
                    _ => State::TimeNumber,
                },
            }
        }

        result
    }
}

impl LexicalFormOf<crate::Duration> for Duration {
    type ValueError = DurationValueError;

    fn try_as_value(&self) -> Result<crate::Duration, DurationValueError> {
        self.parts().to_duration()
    }
}

#[derive(Debug, PartialEq, Eq)]
/// Parts of an `xsd:duration` lexical representation.
pub struct Parts<'a> {
    /// Whether the duration is negative.
    pub is_negative: bool,
    /// Number of years, if present.
    pub year: Option<&'a str>,
    /// Number of months, if present.
    pub month: Option<&'a str>,
    /// Number of days, if present.
    pub day: Option<&'a str>,
    /// Number of hours, if present.
    pub hour: Option<&'a str>,
    /// Number of minutes, if present.
    pub minute: Option<&'a str>,
    /// Number of seconds, with an optional fractional part, if present.
    pub second: Option<&'a str>,
}

impl<'a> Parts<'a> {
    /// Assembles the parts of an `xsd:duration` lexical representation.
    pub fn new(
        is_negative: bool,
        year: Option<&'a str>,
        month: Option<&'a str>,
        day: Option<&'a str>,
        hour: Option<&'a str>,
        minute: Option<&'a str>,
        second: Option<&'a str>,
    ) -> Self {
        Self {
            is_negative,
            year,
            month,
            day,
            hour,
            minute,
            second,
        }
    }

    fn to_duration(&self) -> Result<crate::Duration, DurationValueError> {
        let months = months(self.year, self.month)?;
        let seconds = seconds(self.day, self.hour, self.minute, self.second)?;
        let (months, seconds) = if self.is_negative { (-months, -seconds) } else { (months, seconds) };

        Ok(crate::Duration::new(months, seconds).ok_or(UnsupportedDuration)?)
    }
}

/// Returns the number of months in the year and month components of a
/// duration lexical form.
///
/// Returns [`UnsupportedDuration`] if it overflows an `i32`.
fn months(year: Option<&str>, month: Option<&str>) -> Result<i32, UnsupportedDuration> {
    let months = || number(year)?.checked_mul(12)?.checked_add(number(month)?)?.try_into().ok();
    months().ok_or(UnsupportedDuration)
}

/// Returns the exact duration of the day, hour, minute and second
/// components of a duration lexical form.
///
/// Returns [`UnsupportedDuration`] if it overflows a [`SignedDuration`], and
/// [`UnsupportedPrecision`](crate::UnsupportedPrecision) if the seconds are
/// finer than nanoseconds.
fn seconds(day: Option<&str>, hour: Option<&str>, minute: Option<&str>, second: Option<&str>) -> Result<SignedDuration, DurationValueError> {
    let (second, nanoseconds) = match second {
        Some(second) => parse_seconds_decimal(second)?.ok_or(UnsupportedDuration)?,
        None => (0, 0),
    };

    let seconds = || {
        number(day)?
            .checked_mul(86_400)?
            .checked_add(number(hour)?.checked_mul(3_600)?)?
            .checked_add(number(minute)?.checked_mul(60)?)?
            .checked_add(second)
    };

    Ok(SignedDuration::new(seconds().ok_or(UnsupportedDuration)?, nanoseconds))
}

/// Parses an optional component of digits, absent meaning zero.
fn number(digits: Option<&str>) -> Option<i64> {
    digits.map_or(Some(0), |digits| digits.parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let vectors = [
            ("P9Y11M", Parts::new(false, Some("9"), Some("11"), None, None, None, None), "P9Y11M"),
            ("P9Y12M", Parts::new(false, Some("9"), Some("12"), None, None, None, None), "P10Y"),
            (
                "-P9Y12M1DT24H01M1.0001S",
                Parts::new(true, Some("9"), Some("12"), Some("1"), Some("24"), Some("01"), Some("1.0001")),
                "-P10Y2DT1M1.0001S",
            ),
        ];

        for (input, parts, normalized) in vectors {
            let lexical_repr = Duration::new(input).unwrap();
            assert_eq!(lexical_repr.parts(), parts);

            let value = lexical_repr.try_as_value().unwrap();
            assert_eq!(value.to_string().as_str(), normalized)
        }
    }

    #[test]
    fn values() {
        let vectors = [
            ("PT.5S", "PT0.5S"),
            ("PT5.S", "PT5S"),
            ("P0D", "PT0S"),
            ("-P0Y", "PT0S"),
            ("P1MT0S", "P1M"),
            ("P0Y1M0DT24H", "P1M1D"),
            ("-PT0.000000001S", "-PT0.000000001S"),
            ("PT1.1234567890S", "PT1.123456789S"),
            ("PT1.0000000000000S", "PT1S"),
            ("P19998Y", "P19998Y"),
            ("P7304484D", "P7304484D"),
        ];

        for (input, canonical) in vectors {
            let value = Duration::new(input).unwrap().try_as_value().unwrap();
            assert_eq!(value.to_string(), canonical, "{input}");
        }
    }

    #[test]
    fn unsupported_values() {
        for input in [
            "P19998Y1M",
            "P7304485D",
            "PT631107417601S",
            "P99999999999999999999Y",
            "PT99999999999999999999H",
            "PT9223372036854775808S",
        ] {
            let lexical_repr = Duration::new(input).unwrap();
            assert!(
                matches!(lexical_repr.try_as_value(), Err(DurationValueError::UnsupportedDuration(_))),
                "{input}"
            );
        }

        for input in ["PT1.1234567891S", "PT.0000000000001S", "P1YT99999999999999999999.0000000001S"] {
            let lexical_repr = Duration::new(input).unwrap();
            assert!(
                matches!(lexical_repr.try_as_value(), Err(DurationValueError::UnsupportedPrecision(_))),
                "{input}"
            );
        }
    }
}
