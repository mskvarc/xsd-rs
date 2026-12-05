use super::{LexicalFormOf, months};
use crate::{
    UnsupportedDuration,
    lexical::grammar::{all, duration},
    macros::str_newtype,
};

str_newtype! {
    /// Year Month Duration.
    ///
    /// ```abnf
    /// duration = [ "-" ] %s"P" year-month
    ///
    /// year-month = (year [ month ]) / month
    ///
    /// year = 1*DIGIT %s"Y"
    ///
    /// month = 1*DIGIT %s"M"
    /// ```
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct YearMonthDuration(str);

    /// Owned YearMonthDuration.
    pub struct YearMonthDurationBuf(String);

    pub struct InvalidYearMonthDuration;

    datatype: "yearMonthDuration",
    as_ref: as_year_month_duration,
    validate: validate,
}

fn validate(s: &str) -> bool {
    all(s, |s| duration(s, b"YM", false))
}

impl YearMonthDuration {
    /// Splits this lexical form into its year and month components.
    pub fn parts(&self) -> Parts<'_> {
        enum State {
            Sign,
            DateNumber,
        }

        let mut state = State::Sign;
        let mut result = Parts {
            is_negative: false,
            year: None,
            month: None,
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
                    _ => State::DateNumber,
                },
            }
        }

        result
    }
}

impl LexicalFormOf<crate::YearMonthDuration> for YearMonthDuration {
    type ValueError = UnsupportedDuration;

    fn try_as_value(&self) -> Result<crate::YearMonthDuration, UnsupportedDuration> {
        self.parts().to_duration()
    }
}

#[derive(Debug, PartialEq, Eq)]
/// Parts of an `xsd:yearMonthDuration` lexical representation.
pub struct Parts<'a> {
    /// Whether the duration is negative.
    pub is_negative: bool,
    /// Number of years, if present.
    pub year: Option<&'a str>,
    /// Number of months, if present.
    pub month: Option<&'a str>,
}

impl<'a> Parts<'a> {
    /// Assembles the parts of an `xsd:yearMonthDuration` lexical
    /// representation.
    pub fn new(is_negative: bool, year: Option<&'a str>, month: Option<&'a str>) -> Self {
        Self { is_negative, year, month }
    }

    fn to_duration(&self) -> Result<crate::YearMonthDuration, UnsupportedDuration> {
        let months = months(self.year, self.month)?;
        crate::YearMonthDuration::new(if self.is_negative { -months } else { months }).ok_or(UnsupportedDuration)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let vectors = [
            ("P9Y11M", Parts::new(false, Some("9"), Some("11")), "P9Y11M"),
            ("P9Y12M", Parts::new(false, Some("9"), Some("12")), "P10Y"),
            ("-P9Y12M", Parts::new(true, Some("9"), Some("12")), "-P10Y"),
        ];

        for (input, parts, normalized) in vectors {
            let lexical_repr = YearMonthDuration::new(input).unwrap();
            assert_eq!(lexical_repr.parts(), parts);

            let value = lexical_repr.try_as_value().unwrap();
            assert_eq!(value.to_string().as_str(), normalized)
        }
    }

    #[test]
    fn values() {
        let vectors = [("P0M", "P0M"), ("-P0Y", "P0M"), ("P19998Y", "P19998Y"), ("-P1Y12M", "-P2Y")];

        for (input, canonical) in vectors {
            let value = YearMonthDuration::new(input).unwrap().try_as_value().unwrap();
            assert_eq!(value.to_string(), canonical, "{input}");
        }
    }

    #[test]
    fn unsupported_values() {
        for input in ["P19998Y1M", "P99999999999Y", "-P99999999999999999999M"] {
            let lexical_repr = YearMonthDuration::new(input).unwrap();
            assert!(matches!(lexical_repr.try_as_value(), Err(UnsupportedDuration)), "{input}");
        }
    }
}
