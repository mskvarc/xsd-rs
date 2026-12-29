//! `xs:gYearMonth`, `xs:gYear`, `xs:gMonthDay`, `xs:gDay` and `xs:gMonth`.

use crate::{
    Datatype,
    Error,
    temporal::{
        model::Properties,
        timeline::Moment,
        value::{date_time_value, optional_offset, with_properties},
    },
    xsd_type::total_cmp,
};

/// A value of `xs:gYearMonth`, a month of one year with an optional offset (XSD 1.1 Part 2 section 3.3.10).
///
/// ```
/// use xsd_rs::temporal::GYearMonth;
///
/// let month: GYearMonth = xsd_rs::parse("2002-10")?;
/// assert_eq!((month.year(), month.month()), (2002, 10));
/// assert!(month < GYearMonth::new(2002, 11)?);
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct GYearMonth {
    /// The value.
    moment: Moment,
}

/// A value of `xs:gYear`, a year with an optional offset (XSD 1.1 Part 2 section 3.3.11).
///
/// ```
/// use xsd_rs::temporal::GYear;
///
/// let founded: GYear = xsd_rs::parse("-0044")?;
/// assert_eq!(founded, GYear::new(-44)?);
/// assert_eq!(GYear::new(12)?.to_string(), "0012");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct GYear {
    /// The value.
    moment: Moment,
}

/// A value of `xs:gMonthDay`, a day that recurs each year, with an optional offset (XSD 1.1 Part 2 section 3.3.12).
///
/// Two values are compared within one year, so `--12-31` comes after `--01-01` whatever their offsets are.
///
/// ```
/// use xsd_rs::temporal::GMonthDay;
///
/// let leap_day: GMonthDay = xsd_rs::parse("--02-29")?;
/// assert_eq!((leap_day.month(), leap_day.day()), (2, 29));
/// assert!(GMonthDay::new(2, 30).is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct GMonthDay {
    /// The value.
    moment: Moment,
}

/// A value of `xs:gDay`, a day that recurs each month, with an optional offset (XSD 1.1 Part 2 section 3.3.13).
///
/// Two values are compared within one month of 31 days, each from its first moment at its own offset. So `---15-11:00`
/// equals `---16+13:00`.
///
/// ```
/// use xsd_rs::temporal::GDay;
///
/// let payday: GDay = xsd_rs::parse("---25")?;
/// assert_eq!(payday, GDay::new(25)?);
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct GDay {
    /// The value.
    moment: Moment,
}

/// A value of `xs:gMonth`, a month that recurs each year, with an optional offset (XSD 1.1 Part 2 section 3.3.14).
///
/// Two values are compared within one year, so `--12` comes after `--01` whatever their offsets are.
///
/// ```
/// use xsd_rs::temporal::GMonth;
///
/// let may: GMonth = xsd_rs::parse("--05")?;
/// assert_eq!(may.month(), 5);
/// assert_eq!(GMonth::new(5)?.to_string(), "--05");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct GMonth {
    /// The value.
    moment: Moment,
}

impl GYearMonth {
    /// The month of a year, without an offset.
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](crate::error::ErrorKind::ValueSpace) for a month outside 1 to 12, and
    /// [`Unsupported`](crate::error::ErrorKind::Unsupported) for any other month in a year that doesn't fit an `i32`.
    pub fn new(year: i64, month: u8) -> Result<GYearMonth, Error> {
        let properties = Properties {
            year: Some(year),
            month: Some(month),
            ..Properties::default()
        };
        properties.checked_value(Datatype::GYearMonth, None).map(|moment| GYearMonth { moment })
    }
}

impl GYear {
    /// The year, without an offset.
    ///
    /// # Errors
    ///
    /// Returns [`Unsupported`](crate::error::ErrorKind::Unsupported) for a year that doesn't fit an `i32`.
    pub fn new(year: i64) -> Result<GYear, Error> {
        let properties = Properties {
            year: Some(year),
            ..Properties::default()
        };
        properties.checked_value(Datatype::GYear, None).map(|moment| GYear { moment })
    }
}

impl GMonthDay {
    /// The day of a month, without an offset. 29 February is a valid one.
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](crate::error::ErrorKind::ValueSpace) for a day that no year has.
    pub fn new(month: u8, day: u8) -> Result<GMonthDay, Error> {
        let properties = Properties {
            month: Some(month),
            day: Some(day),
            ..Properties::default()
        };
        properties.checked_value(Datatype::GMonthDay, None).map(|moment| GMonthDay { moment })
    }
}

impl GDay {
    /// The day of the month, without an offset.
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](crate::error::ErrorKind::ValueSpace) for a day outside 1 to 31.
    pub fn new(day: u8) -> Result<GDay, Error> {
        let properties = Properties {
            day: Some(day),
            ..Properties::default()
        };
        properties.checked_value(Datatype::GDay, None).map(|moment| GDay { moment })
    }
}

impl GMonth {
    /// The month, without an offset.
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](crate::error::ErrorKind::ValueSpace) for a month outside 1 to 12.
    pub fn new(month: u8) -> Result<GMonth, Error> {
        let properties = Properties {
            month: Some(month),
            ..Properties::default()
        };
        properties.checked_value(Datatype::GMonth, None).map(|moment| GMonth { moment })
    }
}

date_time_value! {
    GYearMonth: g_year_month, year month;
    GYear: g_year, year;
    GMonthDay: g_month_day, month day;
    GDay: g_day, day;
    GMonth: g_month, month;
}

optional_offset!(
    GYearMonth: "2025-06",
    GYear: "2025",
    GMonthDay: "--06-01",
    GDay: "---01",
    GMonth: "--06"
);

with_properties!(GYearMonth, GYear);

total_cmp! {
    temporal::GYearMonth: "2025-07", "2025-06";
    temporal::GYear: "2025", "2024";
    temporal::GMonthDay: "--07-01", "--06-30";
    temporal::GDay: "---02", "---01";
    temporal::GMonth: "--07", "--06";
}
