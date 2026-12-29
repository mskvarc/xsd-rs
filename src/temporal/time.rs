//! `xs:time`.

use crate::{
    Datatype,
    Error,
    temporal::{
        TimezoneOffset,
        model::{Properties, TimeOfDay},
        timeline::Moment,
        value::{date_time_value, optional_offset, with_properties},
    },
    xsd_type::total_cmp,
};

/// A value of `xs:time`, a time of day with an optional offset (XSD 1.1 Part 2 section 3.3.8).
///
/// `24:00:00` is a valid way to write midnight, and it reads as `00:00:00`. There are no leap seconds.
///
/// Two times are compared on one day, each at its own offset, so the order doesn't start again at midnight.
/// `23:00:00-03:00` comes after `02:00:00Z`, although both show the same clock in UTC.
///
/// ```
/// use xsd_rs::temporal::Time;
///
/// let closing: Time = xsd_rs::parse("17:30:00.250")?;
/// assert_eq!(
///     (closing.hour(), closing.minute(), closing.second()),
///     (17, 30, 0)
/// );
/// assert_eq!(closing, Time::new(17, 30, 0)?.with_nanosecond(250_000_000)?);
/// assert_eq!(closing.to_string(), "17:30:00.25");
///
/// let late: Time = xsd_rs::parse("23:00:00-03:00")?;
/// assert!(late > xsd_rs::parse("02:00:00Z")?);
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct Time {
    /// The value.
    moment: Moment,
}

impl Time {
    /// The time of day at a whole second, without an offset.
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](crate::error::ErrorKind::ValueSpace) for an hour above 23, and for a minute or a second above 59.
    pub fn new(hour: u8, minute: u8, second: u8) -> Result<Time, Error> {
        let properties = Properties {
            time: Some(TimeOfDay::whole_second(hour, minute, second)),
            ..Properties::default()
        };
        properties.checked_value(Datatype::Time, None).map(|moment| Time { moment })
    }

    /// The value with this time of day.
    pub(super) fn of(time: TimeOfDay, timezone_offset: Option<TimezoneOffset>) -> Time {
        let properties = Properties {
            time: Some(time),
            ..Properties::default()
        };
        Time {
            moment: Moment::new(properties, timezone_offset),
        }
    }

    /// The time with these fields, which the caller knows to be in range.
    #[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
    pub(crate) fn from_parts(hour: u8, minute: u8, second: u8, nanosecond: u32) -> Time {
        let time = TimeOfDay {
            hour,
            minute,
            second,
            nanosecond,
        };
        Time::of(time, None)
    }
}

date_time_value! {
    Time: time, time;
}

optional_offset!(Time: "09:30:00");

with_properties!(Time);

total_cmp! {
    temporal::Time: "12:00:00Z", "09:30:00";
}
