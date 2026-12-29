//! The seven-property model of dates and times (XSD 1.1 Part 2 section D.2.1), which the nine datatypes share.

/// The seconds of a day.
pub(super) const DAY: u64 = 86_400;

/// The year that an absent one counts as (section D.2.1). It is a leap year, so 29 February has a place on the timeline.
///
/// `newDateTime` (section E.3.2) takes the year 1 instead, in which `--02-29` would become `--03-01`. That contradicts
/// section 3.3.12.1, which has 29 February as a value of `xs:gMonthDay`.
pub(super) const ABSENT_YEAR: i64 = 1972;

/// The month that an absent one counts as.
pub(super) const ABSENT_MONTH: u8 = 12;

/// The local date and time of a value, which are its six primary properties. A datatype leaves out those that it does not have.
///
/// The seventh property is the offset. It goes beside these, because some datatypes have it always and others may have it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Properties {
    /// The year, with a year 0 before year 1.
    pub(super) year: Option<i64>,
    /// The month, from 1.
    pub(super) month: Option<u8>,
    /// The day of the month, from 1.
    pub(super) day: Option<u8>,
    /// The hour, the minute and the second, which a datatype has together or not at all.
    pub(super) time: Option<TimeOfDay>,
}

/// A time of day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct TimeOfDay {
    /// The hour. It is 24 only in the literal of the end of a day, and never in a value.
    pub(super) hour: u8,
    /// The minute, up to 59.
    pub(super) minute: u8,
    /// The whole second, up to 59.
    pub(super) second: u8,
    /// The fraction of the second.
    pub(super) nanosecond: u32,
}

impl TimeOfDay {
    /// The time of day at a whole second.
    pub(super) fn whole_second(hour: u8, minute: u8, second: u8) -> TimeOfDay {
        TimeOfDay {
            hour,
            minute,
            second,
            nanosecond: 0,
        }
    }

    /// The time of day after so many whole seconds from the start of a day, which can be an earlier one.
    #[inline]
    pub(super) fn after(seconds: u64, nanosecond: u32) -> TimeOfDay {
        let seconds = (seconds % DAY) as u32;
        TimeOfDay {
            hour: (seconds / 3600 % 24) as u8,
            minute: (seconds / 60 % 60) as u8,
            second: (seconds % 60) as u8,
            nanosecond,
        }
    }

    /// The whole seconds from the start of the day.
    #[inline]
    pub(super) fn seconds(self) -> i64 {
        3600 * i64::from(self.hour) + 60 * i64::from(self.minute) + i64::from(self.second)
    }
}
