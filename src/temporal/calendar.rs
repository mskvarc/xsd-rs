//! The Gregorian calendar, which holds for every year and has a year 0 (XSD 1.1 Part 2 section D.2.1).
//!
//! Days are counted in both directions without a loop. The count takes a year to start in March. A leap day then ends its
//! year, and every month begins at a fixed place in the year.

/// The first year of the count, which starts on 1 March. It lies before every year of an `i32`, so that no number of the
/// count is negative, and a leap year of a new century, so that the count starts with a whole cycle of 400 years.
const FIRST_YEAR: i64 = -2_147_484_000;

/// The quarters of a day in a century on average. Only every fourth century ends with a leap day.
const CENTURY: u64 = 146_097;

/// The quarters of a day in a year on average, within one century.
const YEAR: u32 = 1461;

/// The months of 400 years, after which the calendar repeats.
pub(super) const CYCLE_MONTHS: u64 = 4_800;

/// The days of 400 years.
pub(super) const CYCLE_DAYS: u128 = 146_097;

/// A date of the calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CalendarDate {
    /// The year, with a year 0 before year 1.
    pub(super) year: i64,
    /// The month, from 1.
    pub(super) month: u8,
    /// The day of the month, from 1.
    pub(super) day: u8,
}

/// The number of days of a month, `daysInMonth` (section E.3.2).
///
/// 400 divides 10,000, so the number that the last four digits of a year write does as well as the year.
#[inline]
pub(super) fn days_in_month(year: i64, month: u8) -> u8 {
    if month == 2 {
        // A year that 4 and 25 divide is the first of a century, and such a year is a leap year when 400 divides it, which is
        // 16 times 25.
        let cycle = if year % 25 == 0 { 16 } else { 4 };
        if year % cycle == 0 { 29 } else { 28 }
    } else {
        // The odd months have 31 days up to July, and the even ones from August on.
        30 + ((month ^ (month >> 3)) & 1)
    }
}

/// The number of days of a year that starts in March which lie before its month `index`, where March is 0.
///
/// Five months have 153 days, as those from March to July and those from August to December. 979/32 is close enough to 153/5
/// for the twelve months, and a division by 32 is a shift.
#[inline]
fn days_before(index: u32) -> u32 {
    (979 * index + 18) / 32
}

impl CalendarDate {
    /// The number of days from the start of the count to this date, whose year fits an `i32`.
    #[inline]
    pub(super) fn day_number(self) -> i64 {
        let (year, month) = (self.year - FIRST_YEAR, u32::from(self.month));
        let (year, index) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
        let year = year.cast_unsigned();
        // A quarter of the years fits 32 bits, and a century has 25 times four years.
        let leap_days = ((year / 4) & 0xFFFF_FFFF) as u32;
        let century = leap_days / 25;
        let days = 365 * year + u64::from(leap_days - century + century / 4 + days_before(index));
        days.cast_signed() + i64::from(self.day) - 1
    }

    /// The date after so many days from the start of the count.
    ///
    /// The steps are those of C. Neri and L. Schneider, "Euclidean affine functions and their application to calendar
    /// algorithms". One product gives a quotient in its high half and the remainder, scaled, in its low half.
    #[inline]
    pub(super) fn from_day_number(number: u64) -> CalendarDate {
        /// 2^32 divided by the quarters of a day in a year, rounded up.
        const YEARS: u64 = (1 << 32) / YEAR as u64 + 1;
        // The last one of four centuries has the leap day, so a century starts up to three quarters of a day before the
        // average says. The same is true for the years of a century.
        let quarters = 4 * number + 3;
        let century = quarters / CENTURY;
        let product = YEARS * ((quarters % CENTURY) | 3);
        let year = century * 100 + (product >> 32);
        let day_of_year = ((product & 0xFFFF_FFFF) / YEARS / 4) as u32;
        // The month from March as 3 stands in the high half, and the day of it, scaled, in the low one.
        let month_and_day = 2141 * day_of_year + 197_913;
        let (month, day) = (month_and_day >> 16, (month_and_day & 0xFFFF) / 2141 + 1);
        // A year that starts in March has 306 days before January.
        let (year, month) = if day_of_year < 306 { (year, month) } else { (year + 1, month - 12) };
        // A month fits four bits, and a day five.
        CalendarDate {
            year: year.cast_signed() + FIRST_YEAR,
            month: (month & 0x0F) as u8,
            day: (day & 0x1F) as u8,
        }
    }
}

#[cfg(test)]
mod tests;
