//! From what a literal writes, or the arguments of a constructor, to a value (XSD 1.1 Part 2 section E.3.5).

use crate::{
    Datatype,
    Error,
    error::{
        ErrorKind,
        Limit,
        cause::{Cause, Requirement},
    },
    scan::fault::Expected,
    temporal::{
        TimezoneOffset,
        fragment::{Year, last_day},
        model::Properties,
        timeline::Moment,
    },
};

/// The value that a literal maps to, by its local date and time and its offset. The error is the limit that keeps the crate from
/// holding it.
#[inline]
pub(super) fn value<O: Copy + Into<Option<TimezoneOffset>>>(written: Result<Properties, Limit>, timezone_offset: O) -> Result<Moment<O>, Limit> {
    let written = written?;
    // The last day of the last year ends in a year that no `i32` holds.
    let is_last_day = (written.year, written.month, written.day) == (Some(i32::MAX.into()), Some(12), Some(31));
    if is_last_day && written.time.is_some_and(|time| time.hour == 24) {
        return Err(Limit::Year);
    }
    Ok(Moment::new(written, timezone_offset))
}

impl Properties {
    /// The value of the numbers that a constructor of `datatype` is given. Nothing has checked them yet.
    ///
    /// Numbers that no value has are refused before a year that the crate does not hold.
    pub(super) fn checked_value<O: Copy + Into<Option<TimezoneOffset>>>(self, datatype: Datatype, timezone_offset: O) -> Result<Moment<O>, Error> {
        self.check(datatype)?;
        if self.year.is_some_and(|year| i32::try_from(year).is_err()) {
            return Err(Error::unsupported(datatype, Limit::Year));
        }
        Ok(Moment::new(self, timezone_offset))
    }

    /// Checks that some value has these numbers, whatever the size of the year.
    fn check(self, datatype: Datatype) -> Result<(), Error> {
        let refused = |cause: Cause| Err(Error::because(ErrorKind::ValueSpace, datatype, cause));
        let (days, reason) = self.month.map_or((31, Expected::Day), |month| last_day(self.year.map(Year::from), month));
        let time = self.time.unwrap_or_default();
        if self.month.is_some_and(|month| !(1..=12).contains(&month)) {
            refused(Expected::Month.into())
        } else if self.day == Some(0) {
            refused(Expected::Day.into())
        } else if self.day.is_some_and(|day| day > days) {
            refused(reason.into())
        } else if time.hour > 23 {
            refused(Requirement::HourOfDay.into())
        } else if time.minute > 59 {
            refused(Expected::Minute.into())
        } else if time.second > 59 {
            refused(Expected::Second.into())
        } else {
            Ok(())
        }
    }
}
