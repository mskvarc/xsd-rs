//! The literals of the nine date and time datatypes, each made of the fragments that its datatype has (XSD 1.1 Part 2
//! sections 3.3.7 to 3.3.14 and 3.4.28).
//!
//! A function of this module gives what a literal writes to its argument `map` and returns what that makes of it. So the check
//! of a literal computes no value, and the reading of one passes no properties through memory.
//!
//! `map` gets the local date and time, and the offset. A literal beyond a limit is valid all the same, so `map` then gets the
//! limit in place of the date and time. Where there are two limits, it gets that of the year.
#![expect(
    clippy::inline_always,
    reason = "with a hint alone the date and the end of a literal lend their scanner, which then goes through memory"
)]

use crate::{
    error::Limit,
    scan::{
        Scanner,
        fault::{Expected, Fault, Field},
    },
    temporal::{TimezoneOffset, model::Properties},
};

/// The local date and time that a literal writes, or the limit that keeps the crate from holding it.
type Written = Result<Properties, Limit>;

/// Reads a literal of `xs:dateTime`, `dateTimeLexicalRep` (production 16).
pub(super) fn date_time<T>(literal: &str, map: impl FnOnce(Written, Option<TimezoneOffset>) -> T) -> Result<T, Fault> {
    expect_year(literal)?;
    let mut scanner = Scanner::new(literal);
    let date = scanner.date()?;
    scanner.expect(b'T')?;
    let time = scanner.time_of_day()?;
    let written = match (date, time) {
        (Ok(date), Ok(time)) => Ok(Properties { time: Some(time), ..date }),
        (Err(limit), _) | (Ok(_), Err(limit)) => Err(limit),
    };
    scanner.last(Field::Second, written, map)
}

/// Refuses a text of another kind at its first character, before anything is read in more than one way.
#[inline]
fn expect_year(literal: &str) -> Result<(), Fault> {
    match literal.as_bytes().first() {
        Some(b'-' | b'0'..=b'9') => Ok(()),
        Some(_) | None => Err(Scanner::new(literal).fault(Expected::YearLength)),
    }
}

/// Reads a literal of `xs:dateTimeStamp`, a literal of `xs:dateTime` with an offset (section 3.4.28.1).
pub(super) fn date_time_stamp<T>(literal: &str, map: impl FnOnce(Written, TimezoneOffset) -> T) -> Result<T, Fault> {
    match date_time(literal, |written, offset| offset.map(|offset| map(written, offset)))? {
        Some(result) => Ok(result),
        None => Err(Scanner::at(literal, literal.len()).fault(Expected::MissingOffset)),
    }
}

/// Reads a literal of `xs:time`, `timeLexicalRep` (production 17).
pub(super) fn time<T>(literal: &str, map: impl FnOnce(Written, Option<TimezoneOffset>) -> T) -> Result<T, Fault> {
    let mut scanner = Scanner::new(literal);
    if !scanner.is_at_digit() {
        return Err(scanner.fault(Expected::Digit));
    }
    let written = scanner.time_of_day()?.map(|time| Properties {
        time: Some(time),
        ..Properties::default()
    });
    scanner.last(Field::Second, written, map)
}

/// Reads a literal of `xs:date`, `dateLexicalRep` (production 18).
pub(super) fn date<T>(literal: &str, map: impl FnOnce(Written, Option<TimezoneOffset>) -> T) -> Result<T, Fault> {
    expect_year(literal)?;
    let mut scanner = Scanner::new(literal);
    let date = scanner.date()?;
    scanner.last(Field::Day, date, map)
}

/// Reads a literal of `xs:gYearMonth`, `gYearMonthLexicalRep` (production 19).
pub(super) fn g_year_month<T>(literal: &str, map: impl FnOnce(Written, Option<TimezoneOffset>) -> T) -> Result<T, Fault> {
    expect_year(literal)?;
    let mut scanner = Scanner::new(literal);
    let year = scanner.year()?;
    scanner.expect(b'-')?;
    let month = Some(scanner.month()?);
    let written = year.held().map(|year| Properties {
        year: Some(year),
        month,
        ..Properties::default()
    });
    scanner.last(Field::Month, written, map)
}

/// Reads a literal of `xs:gYear`, `gYearLexicalRep` (production 20).
pub(super) fn g_year<T>(literal: &str, map: impl FnOnce(Written, Option<TimezoneOffset>) -> T) -> Result<T, Fault> {
    expect_year(literal)?;
    let mut scanner = Scanner::new(literal);
    let written = scanner.year()?.held().map(|year| Properties {
        year: Some(year),
        ..Properties::default()
    });
    scanner.last(Field::Year, written, map)
}

/// Reads a literal of `xs:gMonthDay`, `gMonthDayLexicalRep` (production 21).
pub(super) fn g_month_day<T>(literal: &str, map: impl FnOnce(Written, Option<TimezoneOffset>) -> T) -> Result<T, Fault> {
    let mut scanner = Scanner::new(literal);
    scanner.expect(b'-')?;
    let (month, day) = scanner.month_and_day(None)?;
    let written = Properties {
        month: Some(month),
        day: Some(day),
        ..Properties::default()
    };
    scanner.last(Field::Day, Ok(written), map)
}

/// Reads a literal of `xs:gDay`, `gDayLexicalRep` (production 22).
pub(super) fn g_day<T>(literal: &str, map: impl FnOnce(Written, Option<TimezoneOffset>) -> T) -> Result<T, Fault> {
    let mut scanner = Scanner::new(literal);
    let Some([_, _, _, day @ 1..=31, ..]) = scanner.form(b"---00") else {
        return Err(Scanner::new(literal).fault_behind_hyphens(3, 31, Expected::Day));
    };
    let written = Properties {
        day: Some(day),
        ..Properties::default()
    };
    scanner.last(Field::Day, Ok(written), map)
}

/// Reads a literal of `xs:gMonth`, `gMonthLexicalRep` (production 23).
pub(super) fn g_month<T>(literal: &str, map: impl FnOnce(Written, Option<TimezoneOffset>) -> T) -> Result<T, Fault> {
    let mut scanner = Scanner::new(literal);
    let Some([_, _, month @ 1..=12, ..]) = scanner.form(b"--00") else {
        return Err(Scanner::new(literal).fault_behind_hyphens(2, 12, Expected::Month));
    };
    let written = Properties {
        month: Some(month),
        ..Properties::default()
    };
    scanner.last(Field::Month, Ok(written), map)
}

/// Reads an offset that stands alone, `timezoneFrag` (production 63).
pub(super) fn timezone_offset(text: &str) -> Result<TimezoneOffset, Fault> {
    let mut scanner = Scanner::new(text);
    let Some(offset) = scanner.offset()? else {
        return Err(scanner.fault(Expected::MissingOffset));
    };
    scanner.end(Expected::End)?;
    Ok(offset)
}

impl Scanner<'_> {
    /// Moves over `yearFrag '-' monthFrag '-' dayFrag`.
    #[inline(always)]
    fn date(&mut self) -> Result<Written, Fault> {
        let year = self.year()?;
        let (month, day) = self.month_and_day(Some(year))?;
        Ok(year.held().map(|year| Properties {
            year: Some(year),
            month: Some(month),
            day: Some(day),
            time: None,
        }))
    }

    /// The fault of a text that does not start with so many hyphens and a number of two digits from 1 to `last`. The hyphens
    /// stand for the fragments that a datatype leaves out.
    #[cold]
    fn fault_behind_hyphens(mut self, hyphens: usize, last: u8, reason: Expected) -> Fault {
        match (0..hyphens).try_for_each(|_| self.expect(b'-')) {
            Ok(()) => self.two_digits_fault(last, reason),
            Err(fault) => fault,
        }
    }

    /// Reads the offset, with which every literal ends, and gives it to `map` with what is written before it. `field` is the
    /// last field there.
    #[inline(always)]
    fn last<T>(mut self, field: Field, written: Written, map: impl FnOnce(Written, Option<TimezoneOffset>) -> T) -> Result<T, Fault> {
        let offset = self.offset()?;
        self.end(if offset.is_some() { Expected::End } else { Expected::OffsetAfter(field) })?;
        Ok(map(written, offset))
    }
}

#[cfg(test)]
mod tests;
