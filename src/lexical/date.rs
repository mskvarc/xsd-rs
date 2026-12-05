//! Lexical space of the `xsd:date` datatype.

use crate::{DateValueError, InvalidDateValue, lexical::parse_timezone, utils::byte_index_of};

use super::{
    LexicalFormOf,
    date_time::parse_date,
    grammar::{all, byte, day, month, opt, timezone, year},
};
use crate::macros::str_newtype;

str_newtype! {
    /// Date.
    ///
    /// ```abnf
    /// date = year "-" month "-" day [timezone]
    ///
    /// year = [ "-" ] year-number
    ///
    /// year-number = NZDIGIT 3*DIGIT
    ///             / "0" 3DIGIT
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
    pub struct Date(str);

    /// Owned Date.
    pub struct DateBuf(String);

    pub struct InvalidDate;

    datatype: "date",
    as_ref: as_date,
    validate: validate,
}

fn validate(s: &str) -> bool {
    all(s, |s| {
        let s = year(s)?;
        let s = byte(s, b'-')?;
        let s = month(s)?;
        let s = byte(s, b'-')?;
        let s = day(s)?;
        Some(opt(s, timezone))
    })
}

impl Date {
    /// Splits this lexical form into its date and timezone parts.
    pub fn parts(&self) -> Parts<'_> {
        let year_end = byte_index_of(self.0.as_bytes(), 4, b'-').unwrap();
        let month_end = year_end + 3;
        let day_end = month_end + 3;

        Parts {
            year: &self.0[..year_end],
            month: &self.0[(year_end + 1)..month_end],
            day: &self.0[(month_end + 1)..day_end],
            timezone: if day_end == self.0.len() { None } else { Some(&self.0[day_end..]) },
        }
    }
}

impl LexicalFormOf<crate::Date> for Date {
    type ValueError = DateValueError;

    fn try_as_value(&self) -> Result<crate::Date, Self::ValueError> {
        self.parts().to_date()
    }
}

#[derive(Debug, PartialEq, Eq)]
/// Parts of an `xsd:date` lexical representation.
pub struct Parts<'a> {
    year: &'a str,
    month: &'a str,
    day: &'a str,
    timezone: Option<&'a str>,
}

impl<'a> Parts<'a> {
    /// Assembles the parts of an `xsd:date` lexical representation.
    pub fn new(year: &'a str, month: &'a str, day: &'a str, timezone: Option<&'a str>) -> Self {
        Self { year, month, day, timezone }
    }

    fn to_date(&self) -> Result<crate::Date, DateValueError> {
        let date = parse_date(self.year, self.month, self.day)?.ok_or(InvalidDateValue)?;

        Ok(crate::Date::new(date, self.timezone.map(parse_timezone)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let vectors = [
            ("2002-05-31+01:00", Parts::new("2002", "05", "31", Some("+01:00"))),
            ("2002-10-10-05:00", Parts::new("2002", "10", "10", Some("-05:00"))),
        ];

        for (input, parts) in vectors {
            let lexical_repr = Date::new(input).unwrap();
            assert_eq!(lexical_repr.parts(), parts);

            let value = lexical_repr.try_as_value().unwrap();
            assert_eq!(value.to_string().as_str(), input)
        }
    }
    #[test]
    fn unsupported_year() {
        let lexical_repr = Date::new("202002-10-10-05:00").unwrap();
        assert!(matches!(lexical_repr.try_as_value(), Err(DateValueError::UnsupportedYear(_))));
    }
    #[test]
    fn year_syntax() {
        for input in ["1-03-01", "-05-03-01", "123-03-01", "00123-03-01"] {
            assert!(Date::new(input).is_err(), "{input}");
        }

        let value = Date::new("0000-03-01").unwrap().try_as_value().unwrap();
        assert_eq!(value.date.year(), 0);
        assert_eq!(value.to_string(), "0000-03-01");
    }
}
