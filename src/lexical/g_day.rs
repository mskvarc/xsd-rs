//! Lexical space of the `xsd:gDay` datatype.

use crate::lexical::parse_timezone;

use super::{
    LexicalFormOf,
    grammar::{all, day, opt, tag, timezone},
};
use crate::macros::str_newtype;

str_newtype! {
    /// GDay.
    ///
    /// ```abnf
    /// g-day = "---" day [timezone]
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
    pub struct GDay(str);

    /// Owned GDay.
    pub struct GDayBuf(String);

    pub struct InvalidGDay;

    datatype: "gDay",
    as_ref: as_g_day,
    validate: validate,
}

fn validate(s: &str) -> bool {
    all(s, |s| Some(opt(day(tag(s, b"---")?)?, timezone)))
}

impl GDay {
    /// Splits this lexical form into its day and timezone parts.
    pub fn parts(&self) -> Parts<'_> {
        Parts {
            day: &self.0[3..5],
            timezone: if self.0.len() > 5 { Some(&self.0[5..]) } else { None },
        }
    }
}

impl LexicalFormOf<crate::GDay> for GDay {
    type ValueError = std::convert::Infallible;

    fn try_as_value(&self) -> Result<crate::GDay, Self::ValueError> {
        Ok(self.parts().to_g_day())
    }
}

#[derive(Debug, PartialEq, Eq)]
/// Parts of an `xsd:gDay` lexical representation.
pub struct Parts<'a> {
    /// Day of the month, two digits.
    pub day: &'a str,
    /// Timezone offset, if present.
    pub timezone: Option<&'a str>,
}

impl<'a> Parts<'a> {
    /// Assembles the parts of an `xsd:gDay` lexical representation.
    pub fn new(day: &'a str, timezone: Option<&'a str>) -> Self {
        Self { day, timezone }
    }

    fn to_g_day(&self) -> crate::GDay {
        crate::GDay::new(self.day.parse().unwrap(), self.timezone.map(parse_timezone)).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let vectors = [
            ("---12", Parts::new("12", None)),
            ("---31Z", Parts::new("31", Some("Z"))),
            ("---20+05:00", Parts::new("20", Some("+05:00"))),
        ];

        for (input, parts) in vectors {
            let lexical_repr = GDay::new(input).unwrap();
            assert_eq!(lexical_repr.parts(), parts);

            let value = lexical_repr.try_as_value().unwrap();
            assert_eq!(value.to_string().as_str(), input)
        }
    }
}
