//! The lexical fragments that the literals of dates and times are made of (XSD 1.1 Part 2 section D.2.2).
#![expect(
    clippy::inline_always,
    reason = "with a hint alone the time of day and the offset lend their scanner, which then goes through memory"
)]

use crate::{
    error::Limit,
    scan::{
        Digits,
        Scanner,
        fault::{Expected, Fault},
        find,
    },
    temporal::{TimezoneOffset, calendar::days_in_month, model::TimeOfDay},
};

/// A year, `yearFrag` (production 56).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Year {
    /// The year. `None` when it does not fit.
    pub(super) number: Option<i32>,
    /// The number of the last four digits, which say for a year of any size whether it is a leap year.
    pub(super) last_four: u16,
}

impl From<i64> for Year {
    fn from(year: i64) -> Year {
        Year {
            number: i32::try_from(year).ok(),
            last_four: (year.unsigned_abs() % 10_000) as u16,
        }
    }
}

impl Year {
    /// The year as a property, or the limit that it is beyond.
    #[inline]
    pub(super) fn held(self) -> Result<i64, Limit> {
        self.number.map(i64::from).ok_or(Limit::Year)
    }
}

/// The last day of a month, with what a refusal of a later one says. Without a year, February has 29 days.
pub(super) fn last_day(year: Option<Year>, month: u8) -> (u8, Expected) {
    let days = days_in_month(year.map_or(0, |year| i64::from(year.last_four)), month);
    let reason = match year.and_then(|year| year.number) {
        _ if days == 31 => Expected::Day,
        Some(year) => Expected::DayOfMonth { year, month, days },
        None => Expected::DayOfMonthAlone { month, days },
    };
    (days, reason)
}

impl<'a> Scanner<'a> {
    /// Whether the next byte is a digit.
    #[inline]
    pub(super) fn is_at_digit(self) -> bool {
        self.peek().is_some_and(|byte| byte.is_ascii_digit())
    }

    /// Moves over a year of four digits or more, with an optional `-`.
    #[inline]
    pub(super) fn year(&mut self) -> Result<Year, Fault> {
        let is_negative = self.eat(b'-');
        let start = *self;
        if let Some(year) = self.four_digits()
            && !self.is_at_digit()
        {
            return Ok(Year {
                number: Some(if is_negative { -i32::from(year) } else { i32::from(year) }),
                last_four: year,
            });
        }
        let (year, end) = start.long_year(is_negative)?;
        *self = end;
        Ok(year)
    }

    /// The year of more than four digits at this place, with the place behind it.
    #[cold]
    fn long_year(mut self, is_negative: bool) -> Result<(Year, Scanner<'a>), Fault> {
        let start = self.position();
        let digits = self.digits(0);
        let Some((Digits { text, number }, last_four)) = digits.and_then(|digits| Some((digits, digits.text.last_chunk::<4>()?))) else {
            return Err(self.fault(Expected::YearLength));
        };
        if text.first() == Some(&b'0') {
            return Err(Fault {
                position: start + 4,
                reason: Expected::YearZero,
            });
        }
        // An `i32` has at most ten digits.
        let magnitude = if text.len() <= 10 { i64::try_from(number).ok() } else { None };
        let year = Year {
            number: magnitude.and_then(|year| i32::try_from(if is_negative { -year } else { year }).ok()),
            last_four: last_four.iter().fold(0, |number, digit| 10 * number + u16::from(digit - b'0')),
        };
        Ok((year, self))
    }

    /// Moves over a month, `monthFrag` (production 57).
    #[inline]
    pub(super) fn month(&mut self) -> Result<u8, Fault> {
        self.two_digits(1..=12, Expected::Month)
    }

    /// Moves over `'-' monthFrag '-' dayFrag` (productions 57 and 58), under the constraint on Day-of-month Representations
    /// (sections 3.3.7.2 and 3.3.12.2).
    #[inline]
    pub(super) fn month_and_day(&mut self, year: Option<Year>) -> Result<(u8, u8), Fault> {
        let start = *self;
        // Every month has these days.
        if let Some([_, month @ 1..=12, _, _, day @ 1..=28, ..]) = self.form(b"-00-00") {
            return Ok((month, day));
        }
        let (month, day, end) = start.month_and_last_day(year)?;
        *self = end;
        Ok((month, day))
    }

    /// A month with one of its last days, with the place behind them, or the fault. February has 29 days where there is
    /// no `year`.
    #[cold]
    fn month_and_last_day(mut self, year: Option<Year>) -> Result<(u8, u8, Scanner<'a>), Fault> {
        self.expect(b'-')?;
        let month = self.month()?;
        self.expect(b'-')?;
        let (days, reason) = last_day(year, month);
        let day = self.two_digits(1..=days, reason).map_err(|fault| {
            // No month has a day 00, so the length of this one is not the reason.
            if fault.reason == reason && self.peek() == Some(b'0') {
                Fault {
                    reason: Expected::Day,
                    ..fault
                }
            } else {
                fault
            }
        })?;
        Ok((month, day, self))
    }

    /// Moves over a time of day, `hourFrag ':' minuteFrag ':' secondFrag` or `endOfDayFrag` (productions 59 to 62).
    ///
    /// It returns the limit in place of the time where nanoseconds do not hold the fraction.
    #[inline(always)]
    pub(super) fn time_of_day(&mut self) -> Result<Result<TimeOfDay, Limit>, Fault> {
        let start = *self;
        if let Some([hour @ 0..=23, _, _, minute @ 0..=59, _, _, second @ 0..=59, _]) = self.form(b"00:00:00") {
            let nanosecond = if self.eat(b'.') { nanoseconds(self.fraction()?) } else { Some(0) };
            let time = nanosecond.map(|nanosecond| TimeOfDay {
                hour,
                minute,
                second,
                nanosecond,
            });
            return Ok(time.ok_or(Limit::SecondFraction));
        }
        let (hour, end) = start.end_of_day()?;
        *self = end;
        Ok(Ok(TimeOfDay { hour, ..TimeOfDay::default() }))
    }

    /// The hour of `24:00:00` and any zeros after a point, `endOfDayFrag` (production 62), with the place behind them. It is the
    /// only time that has the hour 24, so the fault of every other text is found here too.
    #[cold]
    fn end_of_day(mut self) -> Result<(u8, Scanner<'a>), Fault> {
        let hour = self.two_digits(0..=24, Expected::Hour)?;
        let (most, minutes, seconds) = if hour == 24 {
            (0, Expected::EndOfDay, Expected::EndOfDay)
        } else {
            (59, Expected::Minute, Expected::Second)
        };
        self.expect(b':')?;
        self.two_digits(0..=most, minutes)?;
        self.expect(b':')?;
        self.two_digits(0..=most, seconds)?;
        if self.eat(b'.') {
            let start = self.position();
            let zeros = self.fraction()?.text;
            let length = find(zeros, |digit| digit != b'0');
            if length < zeros.len() {
                return Err(Fault {
                    position: start + length,
                    reason: Expected::EndOfDay,
                });
            }
        }
        Ok((hour, self))
    }

    /// Moves over the digits after the point of a second.
    #[inline]
    fn fraction(&mut self) -> Result<Digits<'a>, Fault> {
        match self.digits(0) {
            Some(digits) => Ok(digits),
            None => Err(self.fault(Expected::Digit)),
        }
    }

    /// Moves over a time zone offset, `timezoneFrag` (production 63). `None` when neither a `Z` nor a sign is next.
    #[inline(always)]
    pub(super) fn offset(&mut self) -> Result<Option<TimezoneOffset>, Fault> {
        if self.eat(b'Z') {
            return Ok(Some(TimezoneOffset::UTC));
        }
        let is_negative = self.eat(b'-');
        if !is_negative && !self.eat(b'+') {
            return Ok(None);
        }
        let start = *self;
        if let Some([hours, _, _, minutes @ 0..=59, ..]) = self.form(b"00:00") {
            let minutes = 60 * i16::from(hours) + i16::from(minutes);
            // There is none beyond 14 hours.
            if let Some(offset) = TimezoneOffset::from_minutes(if is_negative { -minutes } else { minutes }) {
                return Ok(Some(offset));
            }
        }
        Err(start.offset_fault())
    }

    /// The fault of a text behind a sign that is not the rest of an offset.
    #[cold]
    fn offset_fault(mut self) -> Fault {
        let hours = match self.two_digits(0..=14, Expected::Offset) {
            Ok(hours) => hours,
            Err(fault) => return fault,
        };
        if !self.eat(b':') {
            // A longer date starts like an offset, so `2002-10-10` ends here when it is given as an `xs:gYear`.
            return self.fault(Expected::OffsetColon);
        }
        let (most, reason) = if hours == 14 { (0, Expected::Offset) } else { (59, Expected::Minute) };
        self.two_digits_fault(most, reason)
    }
}

/// The nanoseconds of the digits after the point of a second. `None` when a digit after the ninth is not a zero.
#[inline]
fn nanoseconds(Digits { text, number }: Digits<'_>) -> Option<u32> {
    /// The nanoseconds of one unit in the last place, by the number of digits.
    const UNITS: [u32; 10] = [1_000_000_000, 100_000_000, 10_000_000, 1_000_000, 100_000, 10_000, 1_000, 100, 10, 1];
    match UNITS.get(text.len()) {
        Some(unit) => u32::try_from(number).ok()?.checked_mul(*unit),
        None => nanoseconds_of_many(text),
    }
}

/// The nanoseconds of more than nine digits.
#[cold]
fn nanoseconds_of_many(text: &[u8]) -> Option<u32> {
    let (nine, finer) = text.split_first_chunk::<9>()?;
    let is_exact = finer.iter().all(|digit| *digit == b'0');
    is_exact.then(|| nine.iter().fold(0, |number, digit| 10 * number + u32::from(digit - b'0')))
}

#[cfg(test)]
mod tests;
