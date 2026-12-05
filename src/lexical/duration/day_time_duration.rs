use super::{LexicalFormOf, seconds};
use crate::{
    DurationValueError,
    lexical::grammar::{all, duration},
    macros::str_newtype,
};

str_newtype! {
    /// Day Time Duration.
    ///
    /// ```abnf
    /// duration = [ "-" ] %s"P" day-time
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
    pub struct DayTimeDuration(str);

    /// Owned DayTimeDuration.
    pub struct DayTimeDurationBuf(String);

    pub struct InvalidDayTimeDuration;

    datatype: "dayTimeDuration",
    as_ref: as_day_time_duration,
    validate: validate,
}

fn validate(s: &str) -> bool {
    all(s, |s| duration(s, b"D", true))
}

impl DayTimeDuration {
    /// Splits this lexical form into its day and time components.
    pub fn parts(&self) -> Parts<'_> {
        enum State {
            Sign,
            DateNumber,
            TimeNumber,
        }

        let mut state = State::Sign;
        let mut result = Parts {
            is_negative: false,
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

impl LexicalFormOf<crate::DayTimeDuration> for DayTimeDuration {
    type ValueError = DurationValueError;

    fn try_as_value(&self) -> Result<crate::DayTimeDuration, DurationValueError> {
        self.parts().to_duration()
    }
}

#[derive(Debug, PartialEq, Eq)]
/// Parts of an `xsd:dayTimeDuration` lexical representation.
pub struct Parts<'a> {
    /// Whether the duration is negative.
    pub is_negative: bool,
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
    /// Assembles the parts of an `xsd:dayTimeDuration` lexical representation.
    pub fn new(is_negative: bool, day: Option<&'a str>, hour: Option<&'a str>, minute: Option<&'a str>, second: Option<&'a str>) -> Self {
        Self {
            is_negative,
            day,
            hour,
            minute,
            second,
        }
    }

    fn to_duration(&self) -> Result<crate::DayTimeDuration, DurationValueError> {
        let seconds = seconds(self.day, self.hour, self.minute, self.second)?;
        Ok(crate::DayTimeDuration::new(if self.is_negative { -seconds } else { seconds }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let vectors = [(
            "-P1DT24H01M1.0001S",
            Parts::new(true, Some("1"), Some("24"), Some("01"), Some("1.0001")),
            "-P2DT1M1.0001S",
        )];

        for (input, parts, normalized) in vectors {
            let lexical_repr = DayTimeDuration::new(input).unwrap();
            assert_eq!(lexical_repr.parts(), parts);

            let value = lexical_repr.try_as_value().unwrap();
            assert_eq!(value.to_string().as_str(), normalized)
        }
    }

    #[test]
    fn values() {
        let vectors = [
            ("PT0S", "PT0S"),
            ("-PT0S", "PT0S"),
            ("PT.5S", "PT0.5S"),
            ("P7304485D", "P7304485D"),
            ("PT9223372036854775807S", "P106751991167300DT15H30M7S"),
            ("-PT9223372036854775807.999999999S", "-P106751991167300DT15H30M7.999999999S"),
        ];

        for (input, canonical) in vectors {
            let value = DayTimeDuration::new(input).unwrap().try_as_value().unwrap();
            assert_eq!(value.to_string(), canonical, "{input}");
        }
    }

    #[test]
    fn unsupported_values() {
        for input in ["PT9223372036854775808S", "P106751991167301D", "PT99999999999999999999H"] {
            let lexical_repr = DayTimeDuration::new(input).unwrap();
            assert!(
                matches!(lexical_repr.try_as_value(), Err(DurationValueError::UnsupportedDuration(_))),
                "{input}"
            );
        }

        let lexical_repr = DayTimeDuration::new("-PT1.1234567891S").unwrap();
        assert!(matches!(lexical_repr.try_as_value(), Err(DurationValueError::UnsupportedPrecision(_))));
    }
}
