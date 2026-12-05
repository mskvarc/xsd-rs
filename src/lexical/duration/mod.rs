//! Lexical space of the `xsd:duration` datatype and its restrictions.

use super::{
    LexicalFormOf,
    date_time::parse_seconds_decimal,
    grammar::{all, duration},
};
use crate::macros::str_newtype;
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
    type ValueError = std::convert::Infallible;

    fn try_as_value(&self) -> Result<crate::Duration, Self::ValueError> {
        Ok(self.parts().to_duration())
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
    fn to_duration(&self) -> crate::Duration {
        let mut months = 0u32;

        if let Some(y) = self.year {
            let y: u32 = y.parse().unwrap();
            months += y * 12;
        }

        if let Some(m) = self.month {
            let m: u32 = m.parse().unwrap();
            months += m;
        }

        let mut seconds = 0u32;

        if let Some(d) = self.day {
            let d: u32 = d.parse().unwrap();
            seconds += d * 24 * 60 * 60;
        }

        if let Some(h) = self.hour {
            let h: u32 = h.parse().unwrap();
            seconds += h * 60 * 60;
        }

        if let Some(m) = self.minute {
            let m: u32 = m.parse().unwrap();
            seconds += m * 60;
        }

        let mut nano_seconds = 0u32;

        if let Some(s) = self.second {
            let (s, ns) = parse_seconds_decimal(s);
            seconds += s;
            nano_seconds = ns;
        }

        crate::Duration::new(self.is_negative, months, seconds, nano_seconds)
    }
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
}
