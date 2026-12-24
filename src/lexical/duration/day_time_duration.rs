use super::{LexicalFormOf, check_precision, component, signed_seconds};
use crate::{DurationValueError, UnsupportedDuration, macros::str_newtype};
use tempora::{Sign, Unit, lexical::Lexical, xsd};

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
    xsd::DayTimeDuration::parse_lexical(s).is_ok()
}

impl DayTimeDuration {
    /// Splits this lexical form into its day and time components.
    pub fn parts(&self) -> Parts<'_> {
        let lexical = self.read();
        Parts {
            is_negative: lexical.sign() == Sign::Negative,
            day: component(&lexical, Unit::Days),
            hour: component(&lexical, Unit::Hours),
            minute: component(&lexical, Unit::Minutes),
            second: component(&lexical, Unit::Seconds),
        }
    }

    fn read(&self) -> Lexical<'_, xsd::DayTimeDuration> {
        xsd::DayTimeDuration::parse_lexical(&self.0).expect("a `DayTimeDuration` holds an `xsd:dayTimeDuration` lexical form")
    }
}

impl LexicalFormOf<crate::DayTimeDuration> for DayTimeDuration {
    type ValueError = DurationValueError;

    fn try_as_value(&self) -> Result<crate::DayTimeDuration, DurationValueError> {
        let lexical = self.read();
        check_precision(&lexical)?;
        let value = xsd::DayTimeDuration::try_from(lexical).map_err(|_| UnsupportedDuration)?;

        Ok(crate::DayTimeDuration::new(signed_seconds(value.sign(), value.seconds())?))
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
