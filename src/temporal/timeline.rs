//! The place of a value on the timeline (XSD 1.1 Part 2 sections D.2.1 and E.3.4), and the relations that follow from it.

use crate::{
    numeric::Decimal,
    temporal::{
        DayTimeDuration,
        TimezoneOffset,
        calendar::{CalendarDate, days_in_month},
        model::{ABSENT_MONTH, ABSENT_YEAR, DAY, Properties, TimeOfDay},
    },
};
use core::{
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
    time,
};

/// The value of one of the nine datatypes, as its place on the timeline with its offset.
///
/// The two say what the local date and time are, so the six primary properties are computed when somebody asks for them. Two
/// values are then compared without the calendar.
#[derive(Clone, Copy)]
pub(super) struct Moment<O = Option<TimezoneOffset>> {
    /// The whole seconds from the first day of the calendar's count to the place. A local time without an offset is placed as
    /// one of UTC.
    seconds: i64,
    /// The fraction of the second in nanoseconds.
    nanosecond: u32,
    /// The offset from UTC.
    timezone_offset: O,
}

/// The place of a value on the timeline of the Recommendation. Two values of a datatype are equal exactly when their places
/// are.
pub(crate) struct Place {
    /// The whole seconds of `timeOnTimeline` (section E.3.4), which counts from `0001-01-01T00:00:00`.
    seconds: i64,
    /// The fraction of the second in nanoseconds.
    nanosecond: u32,
    /// Whether the value has an offset.
    has_offset: bool,
}

impl Place {
    /// The nanoseconds from `0001-01-01T00:00:00`.
    fn nanoseconds(&self) -> i128 {
        1_000_000_000 * i128::from(self.seconds) + i128::from(self.nanosecond)
    }

    /// The whole seconds and the nanoseconds from `0001-01-01T00:00:00`. A place without an offset counts as one of UTC.
    pub(crate) fn instant(&self) -> (i64, u32) {
        (self.seconds, self.nanosecond)
    }

    /// Whether the value has an offset.
    #[inline]
    pub(crate) fn has_offset(&self) -> bool {
        self.has_offset
    }

    /// Which one of two places comes first. A place without an offset counts as one of UTC.
    #[cfg(feature = "assertions")]
    pub(crate) fn order(&self, other: &Place) -> Ordering {
        self.instant().cmp(&other.instant())
    }

    /// The time from another place to this one, below zero when the other one is later. A place without an offset counts as one
    /// of UTC.
    pub(crate) fn since(&self, other: &Place) -> DayTimeDuration {
        let is_negative = self.instant() < other.instant();
        let (later, earlier) = if is_negative { (other, self) } else { (self, other) };
        let seconds = (later.seconds - earlier.seconds).unsigned_abs();
        let length = if later.nanosecond < earlier.nanosecond {
            time::Duration::new(seconds - 1, later.nanosecond + 1_000_000_000 - earlier.nanosecond)
        } else {
            time::Duration::new(seconds, later.nanosecond - earlier.nanosecond)
        };
        DayTimeDuration::from_length(is_negative, length)
    }
}

/// Writes the seconds from `0001-01-01T00:00:00` as a decimal number, with a `Z` behind them for a value with an offset.
///
/// Databases store the text, so it stays as it is whatever range of years the crate holds.
impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let seconds = Decimal::new(self.nanoseconds(), 9).map_err(|_| fmt::Error)?;
        write!(f, "{seconds}{}", if self.has_offset { "Z" } else { "" })
    }
}

/// `timeOnTimeline` (section E.3.4) in whole seconds and nanoseconds, apart from a constant. Two of them have the order of the
/// numbers that they stand for.
type TimeOnTimeline = (i64, u32);

impl<O: Copy + Into<Option<TimezoneOffset>>> Moment<O> {
    /// The value with these properties and this offset, `newDateTime` (section E.3.2) and `timeOnTimeline` (section E.3.4) in one.
    ///
    /// The numbers are those of a value, but the hour can be 24. That is the first hour of the next day.
    #[inline]
    pub(super) fn new(properties: Properties, timezone_offset: O) -> Moment<O> {
        let year = properties.year.unwrap_or(ABSENT_YEAR);
        let month = properties.month.unwrap_or(ABSENT_MONTH);
        let day = properties.day.unwrap_or_else(|| days_in_month(year, month));
        let time = properties.time.unwrap_or_default();
        // A day that is absent before the hour 24 is absent behind it too.
        let hour = if properties.day.is_none() && time.hour == 24 { 0 } else { time.hour };
        let days = CalendarDate { year, month, day }.day_number();
        let local = DAY.cast_signed() * days + TimeOfDay { hour, ..time }.seconds();
        Moment {
            seconds: local - offset_seconds(timezone_offset),
            nanosecond: time.nanosecond,
            timezone_offset,
        }
    }

    /// The seconds from the first day of the calendar's count to the local date and time.
    #[inline]
    fn local_seconds(self) -> u64 {
        (self.seconds + offset_seconds(self.timezone_offset)).cast_unsigned()
    }

    /// The local date.
    #[inline]
    fn date(self) -> CalendarDate {
        CalendarDate::from_day_number(self.local_seconds() / DAY)
    }

    /// The local year.
    #[inline]
    pub(super) fn year(self) -> i64 {
        self.date().year
    }

    /// The local month.
    #[inline]
    pub(super) fn month(self) -> u8 {
        self.date().month
    }

    /// The local day of the month.
    #[inline]
    pub(super) fn day(self) -> u8 {
        self.date().day
    }

    /// The local time of day.
    #[inline]
    pub(super) fn time(self) -> TimeOfDay {
        TimeOfDay::after(self.local_seconds(), self.nanosecond)
    }

    /// The offset from UTC.
    #[inline]
    pub(super) fn timezone_offset(self) -> O {
        self.timezone_offset
    }

    /// The value with the same local date and time and with another offset.
    #[inline]
    pub(super) fn replace_timezone_offset<P: Copy + Into<Option<TimezoneOffset>>>(self, timezone_offset: P) -> Moment<P> {
        Moment {
            seconds: self.seconds + offset_seconds(self.timezone_offset) - offset_seconds(timezone_offset),
            nanosecond: self.nanosecond,
            timezone_offset,
        }
    }

    /// The value with another fraction of the second. `None` for a whole second and more.
    #[inline]
    pub(super) fn with_nanosecond(self, nanosecond: u32) -> Option<Moment<O>> {
        (nanosecond < 1_000_000_000).then_some(Moment { nanosecond, ..self })
    }

    /// The place on the timeline.
    #[inline]
    fn time_on_timeline(self) -> TimeOnTimeline {
        (self.seconds, self.nanosecond)
    }

    /// The place on the timeline as one number, which two instructions compare. It has the seconds above the nanoseconds.
    #[inline]
    fn instant(self) -> i128 {
        i128::from(self.seconds) << 64 | i128::from(self.nanosecond)
    }

    /// The place on the timeline of the Recommendation, with what else equal values share.
    pub(super) fn place(self) -> Place {
        let start = CalendarDate { year: 1, month: 1, day: 1 }.day_number();
        Place {
            seconds: self.seconds - DAY.cast_signed() * start,
            nanosecond: self.nanosecond,
            has_offset: self.has_offset(),
        }
    }

    /// Whether the value has an offset.
    #[inline]
    fn has_offset(self) -> bool {
        self.timezone_offset.into().is_some()
    }

    /// Whether the two values have the same properties (section 2.2.1).
    #[inline]
    pub(super) fn is_identical(self, other: Moment<O>) -> bool {
        self.time_on_timeline() == other.time_on_timeline() && self.timezone_offset.into() == other.timezone_offset.into()
    }

    /// Whether the two values are equal, which means that they have the same place on the timeline (section D.2.1).
    #[inline]
    pub(super) fn is_equal(self, other: Moment<O>) -> bool {
        self.time_on_timeline() == other.time_on_timeline() && self.has_offset() == other.has_offset()
    }

    /// Hashes what equal values share.
    #[inline]
    pub(super) fn hash(self, state: &mut impl Hasher) {
        (self.time_on_timeline(), self.has_offset()).hash(state);
    }

    /// The place of the two values in one order of all values, for [`XsdType::total_cmp`](crate::XsdType::total_cmp). A value
    /// without an offset counts as one of UTC. Behind equal places, no offset comes before the smallest one.
    #[inline]
    pub(super) fn total_order(self, other: Moment<O>) -> Ordering {
        let minutes = |moment: Moment<O>| moment.timezone_offset.into().map(TimezoneOffset::minutes);
        self.time_on_timeline()
            .cmp(&other.time_on_timeline())
            .then_with(|| minutes(self).cmp(&minutes(other)))
    }

    /// The order of the two values (section D.2.1). `None` when they are incomparable.
    #[inline]
    pub(super) fn order(self, other: Moment<O>) -> Option<Ordering> {
        match (self.has_offset(), other.has_offset()) {
            (true, true) | (false, false) => Some(self.instant().cmp(&other.instant())),
            (false, true) => order_of_local(self.time_on_timeline(), other.time_on_timeline()),
            (true, false) => order_of_local(other.time_on_timeline(), self.time_on_timeline()).map(Ordering::reverse),
        }
    }
}

impl Moment<TimezoneOffset> {
    /// The order of two values that both have an offset, which is total.
    #[inline]
    pub(super) fn order_of_instants(self, other: Moment<TimezoneOffset>) -> Ordering {
        self.instant().cmp(&other.instant())
    }
}

/// The order of a value without an offset and one with an offset. It is the one that both offsets of 14 hours give.
#[inline]
fn order_of_local((seconds, nanosecond): TimeOnTimeline, other: TimeOnTimeline) -> Option<Ordering> {
    let widest = 14 * 3600;
    if (seconds + widest, nanosecond) < other {
        Some(Ordering::Less)
    } else if (seconds - widest, nanosecond) > other {
        Some(Ordering::Greater)
    } else {
        None
    }
}

/// The seconds by which a local time is ahead of UTC. A time without an offset counts as one of UTC.
#[inline]
fn offset_seconds(offset: impl Into<Option<TimezoneOffset>>) -> i64 {
    offset.into().map_or(0, |offset| 60 * i64::from(offset.minutes()))
}

#[cfg(test)]
mod tests;
