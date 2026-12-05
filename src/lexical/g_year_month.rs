//! Lexical space of the `xsd:gYearMonth` datatype.

use crate::{
    UnsupportedYear,
    lexical::{parse_timezone, parse_year},
    utils::byte_index_of,
};

use super::{
    LexicalFormOf,
    grammar::{all, byte, month, opt, timezone, year},
};
use crate::macros::str_newtype;

str_newtype! {
    /// GYearMonth.
    ///
    /// ```abnf
    /// g-year-month = year "-" month [timezone]
    ///
    /// year = [ "-" ] year-number
    ///
    /// year-number = NZDIGIT 3*DIGIT
    ///             / "0" 3DIGIT
    ///
    /// month = "0" NZDIGIT
    ///       / "1" ( "0" / "1" / "2" )
    ///
    /// minute = ("0" / "1" / "2" / "3" / "4" / "5") DIGIT
    ///
    /// timezone = ("+" / "-") ((("0" DIGIT / "1" ("0" / "1" / "2" / "3")) ":" minute) / "14:00")
    ///          / %s"Z"
    ///
    /// NZDIGIT = "1" / "2" / "3" / "4" / "5" / "6" / "7" / "8" / "9"
    /// ```
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct GYearMonth(str);

    /// Owned GYearMonth.
    pub struct GYearMonthBuf(String);

    pub struct InvalidGYearMonth;

    datatype: "gYearMonth",
    as_ref: as_g_year_month,
    validate: validate,
}

fn validate(s: &str) -> bool {
    all(s, |s| {
        let s = year(s)?;
        let s = byte(s, b'-')?;
        Some(opt(month(s)?, timezone))
    })
}

impl GYearMonth {
    /// Splits this lexical form into its year, month and timezone parts.
    pub fn parts(&self) -> Parts<'_> {
        let year_end = byte_index_of(self.0.as_bytes(), 4, b'-').unwrap();
        let month_end = year_end + 3;

        Parts {
            year: &self.0[..year_end],
            month: &self.0[(year_end + 1)..month_end],
            timezone: if self.0.len() > month_end { Some(&self.0[month_end..]) } else { None },
        }
    }
}

impl LexicalFormOf<crate::GYearMonth> for GYearMonth {
    type ValueError = UnsupportedYear;

    fn try_as_value(&self) -> Result<crate::GYearMonth, UnsupportedYear> {
        self.parts().to_g_year_month()
    }
}

#[derive(Debug, PartialEq, Eq)]
/// Parts of an `xsd:gYearMonth` lexical representation.
pub struct Parts<'a> {
    /// Year, four digits or more.
    pub year: &'a str,
    /// Month, two digits.
    pub month: &'a str,
    /// Timezone offset, if present.
    pub timezone: Option<&'a str>,
}

impl<'a> Parts<'a> {
    /// Assembles the parts of an `xsd:gYearMonth` lexical representation.
    pub fn new(year: &'a str, month: &'a str, timezone: Option<&'a str>) -> Self {
        Self { year, month, timezone }
    }

    fn to_g_year_month(&self) -> Result<crate::GYearMonth, UnsupportedYear> {
        // The grammar admits only months 01 to 12, so only the year can fail.
        crate::GYearMonth::new(parse_year(self.year)?, self.month.parse().unwrap(), self.timezone.map(parse_timezone)).ok_or(UnsupportedYear)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let vectors = [
            ("2014-01", Parts::new("2014", "01", None)),
            ("-0001-02Z", Parts::new("-0001", "02", Some("Z"))),
            ("9999-03+05:00", Parts::new("9999", "03", Some("+05:00"))),
            ("-9999-12", Parts::new("-9999", "12", None)),
        ];

        for (input, parts) in vectors {
            let lexical_repr = GYearMonth::new(input).unwrap();
            assert_eq!(lexical_repr.parts(), parts);

            let value = lexical_repr.try_as_value().unwrap();
            assert_eq!(value.to_string().as_str(), input)
        }
    }

    #[test]
    fn unsupported_years() {
        for input in ["10000-03+05:00", "-10000-01", "99999999999-01", "-99999999999999999999-12Z"] {
            let lexical_repr = GYearMonth::new(input).unwrap();
            assert!(matches!(lexical_repr.try_as_value(), Err(UnsupportedYear)), "{input}");
        }
    }
}
