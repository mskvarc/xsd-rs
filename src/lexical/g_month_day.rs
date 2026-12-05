//! Lexical space of the `xsd:gMonthDay` datatype.

use crate::lexical::parse_timezone;

use super::{
    LexicalFormOf,
    grammar::{all, byte, day, month, opt, tag, timezone},
};
use crate::{MONTH_MAX_LEN, macros::str_newtype};

str_newtype! {
    /// GMonthDay.
    ///
    /// ```abnf
    /// g-month-day = "--" month "-" day [timezone]
    ///
    /// month = "0" NZDIGIT
    ///       / "1" ( "0" / "1" / "2" )
    ///
    /// day = "0" NZDIGIT
    ///     / ("1" / "2") DIGIT
    ///     / "3" ("0" / "1")
    ///
    /// minute = ("0" / "1" / "2" / "3" / "4" / "5") DIGIT
    ///
    /// timezone = ("+" / "-") ((("0" DIGIT / "1" ("0" / "1" / "2" / "3")) ":" minute) / "14:00")
    ///          / %s"Z"
    ///
    /// NZDIGIT = "1" / "2" / "3" / "4" / "5" / "6" / "7" / "8" / "9"
    /// ```
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct GMonthDay(str);

    /// Owned GMonthDay.
    pub struct GMonthDayBuf(String);

    pub struct InvalidGMonthDay;

    datatype: "gMonthDay",
    as_ref: as_g_month_day,
    validate: validate,
}

/// Checks the lexical form, including the XSD 1.1 constraint "Day-of-month
/// Representations": the day exists in the month, February 29 included.
fn validate(s: &str) -> bool {
    all(s, |s| {
        let month_digits = tag(s, b"--")?;
        let day_digits = byte(month(month_digits)?, b'-')?;
        let rest = day(day_digits)?;

        let number = |d: &[u8]| (d[0] - b'0') * 10 + (d[1] - b'0');
        let max_day = MONTH_MAX_LEN[usize::from(number(month_digits)) - 1];
        (number(day_digits) <= max_day).then(|| opt(rest, timezone))
    })
}

impl GMonthDay {
    /// Splits this lexical form into its month, day and timezone parts.
    pub fn parts(&self) -> Parts<'_> {
        Parts {
            month: &self.0[2..4],
            day: &self.0[5..7],
            timezone: if self.0.len() > 7 { Some(&self.0[7..]) } else { None },
        }
    }
}

impl LexicalFormOf<crate::GMonthDay> for GMonthDay {
    type ValueError = std::convert::Infallible;

    fn try_as_value(&self) -> Result<crate::GMonthDay, Self::ValueError> {
        Ok(self.parts().to_g_month_day())
    }
}

#[derive(Debug, PartialEq, Eq)]
/// Parts of an `xsd:gMonthDay` lexical representation.
pub struct Parts<'a> {
    /// Month, two digits.
    pub month: &'a str,
    /// Day of the month, two digits.
    pub day: &'a str,
    /// Timezone offset, if present.
    pub timezone: Option<&'a str>,
}

impl<'a> Parts<'a> {
    /// Assembles the parts of an `xsd:gMonthDay` lexical representation.
    pub fn new(month: &'a str, day: &'a str, timezone: Option<&'a str>) -> Self {
        Self { month, day, timezone }
    }

    fn to_g_month_day(&self) -> crate::GMonthDay {
        crate::GMonthDay::new(self.month.parse().unwrap(), self.day.parse().unwrap(), self.timezone.map(parse_timezone)).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let vectors = [
            ("--01-12", Parts::new("01", "12", None)),
            ("--03-31Z", Parts::new("03", "31", Some("Z"))),
            ("--02-20+05:00", Parts::new("02", "20", Some("+05:00"))),
        ];

        for (input, parts) in vectors {
            let lexical_repr = GMonthDay::new(input).unwrap();
            assert_eq!(lexical_repr.parts(), parts);

            let value = lexical_repr.try_as_value().unwrap();
            assert_eq!(value.to_string().as_str(), input)
        }
    }
    #[test]
    fn day_of_month() {
        for (input, valid) in [
            ("--02-29", true),
            ("--02-30", false),
            ("--04-30", true),
            ("--04-31", false),
            ("--12-31Z", true),
            ("--11-31Z", false),
        ] {
            assert_eq!(GMonthDay::new(input).is_ok(), valid, "{input}");
        }
    }
}
