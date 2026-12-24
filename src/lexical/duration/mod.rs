//! Lexical space of the `xsd:duration` datatype and its restrictions.

use super::LexicalFormOf;
use crate::{DurationValueError, UnsupportedDuration, UnsupportedPrecision, macros::str_newtype};
use core::time;
use jiff::SignedDuration;
use tempora::{Decimal, Sign, Unit, lexical::Lexical, xsd};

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
    xsd::Duration::parse_lexical(s).is_ok()
}

impl Duration {
    /// Splits this lexical form into its date and time components.
    pub fn parts(&self) -> Parts<'_> {
        let lexical = self.read();
        Parts {
            is_negative: lexical.sign() == Sign::Negative,
            year: component(&lexical, Unit::Years),
            month: component(&lexical, Unit::Months),
            day: component(&lexical, Unit::Days),
            hour: component(&lexical, Unit::Hours),
            minute: component(&lexical, Unit::Minutes),
            second: component(&lexical, Unit::Seconds),
        }
    }

    fn read(&self) -> Lexical<'_, xsd::Duration> {
        xsd::Duration::parse_lexical(&self.0).expect("a `Duration` holds an `xsd:duration` lexical form")
    }
}

impl LexicalFormOf<crate::Duration> for Duration {
    type ValueError = DurationValueError;

    fn try_as_value(&self) -> Result<crate::Duration, DurationValueError> {
        let lexical = self.read();
        check_precision(&lexical)?;
        let value = xsd::Duration::try_from(lexical).map_err(|_| UnsupportedDuration)?;
        let months = signed_months(value.sign(), value.months())?;
        let seconds = signed_seconds(value.sign(), value.seconds())?;

        Ok(crate::Duration::new(months, seconds).ok_or(UnsupportedDuration)?)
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
}

/// Returns the number written for `unit` in `lexical`, if any.
fn component<'a, V>(lexical: &Lexical<'a, V>, unit: Unit) -> Option<&'a str> {
    lexical.element(unit).map(|element| element.number().as_str())
}

/// Checks that the seconds of `lexical` are no finer than nanoseconds:
/// digits past the ninth of the fraction must be zeros.
///
/// `tempora` reports seconds with too many fraction digits and seconds that
/// are too large as the same error, so this comes before the conversion to a
/// value. What the conversion then refuses is out of range.
fn check_precision<V>(lexical: &Lexical<'_, V>) -> Result<(), UnsupportedPrecision> {
    let fraction = lexical.element(Unit::Seconds).and_then(|element| element.number().fraction());
    match fraction {
        Some((_, digits)) if digits.as_str().bytes().skip(9).any(|digit| digit != b'0') => Err(UnsupportedPrecision),
        _ => Ok(()),
    }
}

/// Returns `months` with `sign`.
///
/// Returns [`UnsupportedDuration`] if it overflows an `i32`.
fn signed_months(sign: Sign, months: u32) -> Result<i32, UnsupportedDuration> {
    let months = i32::try_from(months).map_err(|_| UnsupportedDuration)?;
    Ok(if sign == Sign::Negative { -months } else { months })
}

/// Returns the exact duration of `seconds`, which are no finer than
/// nanoseconds, with `sign`.
///
/// Returns [`UnsupportedDuration`] if it overflows a [`SignedDuration`].
fn signed_seconds(sign: Sign, seconds: Decimal) -> Result<SignedDuration, UnsupportedDuration> {
    let magnitude = time::Duration::try_from(xsd::DayTimeDuration::new(Sign::Positive, seconds)).map_err(|_| UnsupportedDuration)?;
    let seconds = SignedDuration::try_from(magnitude).map_err(|_| UnsupportedDuration)?;
    Ok(if sign == Sign::Negative { -seconds } else { seconds })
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
            ("PT1.5000000000000000000000000000000000000000000000S", "PT1.5S"),
            ("P0000000000000000000000000000000000000000000001Y", "P1Y"),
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
            "P2147483648M",
            "P4294967296M",
            "P99999999999999999999Y",
            "PT99999999999999999999H",
            "P340282366920938463463374607431768211456D",
            "PT340282366920938463463374607431768211456.5S",
            "PT9223372036854775808S",
        ] {
            let lexical_repr = Duration::new(input).unwrap();
            assert!(
                matches!(lexical_repr.try_as_value(), Err(DurationValueError::UnsupportedDuration(_))),
                "{input}"
            );
        }

        for input in [
            "PT1.1234567891S",
            "PT.0000000000001S",
            "P1YT99999999999999999999.0000000001S",
            "PT0.0000000000000000000000000000000000000000000001S",
        ] {
            let lexical_repr = Duration::new(input).unwrap();
            assert!(
                matches!(lexical_repr.try_as_value(), Err(DurationValueError::UnsupportedPrecision(_))),
                "{input}"
            );
        }
    }
}
