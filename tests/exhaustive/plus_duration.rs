//! The addition of a duration, for each of the six date and time types that have one.

use xsd_rs::{
    Error,
    XsdType,
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GYear, GYearMonth, Time},
};

/// The types whose values a duration can be added to.
pub(crate) trait PlusDuration: Copy + XsdType {
    /// The sum of the value and the duration.
    fn plus_duration(self, duration: Duration) -> Result<Self, Error>;
}

/// Writes the sum of each type.
macro_rules! sums {
    ($($type:ident: |$start:ident, $duration:ident| $sum:expr;)*) => {
        $(
            impl PlusDuration for $type {
                fn plus_duration(self, $duration: Duration) -> Result<$type, Error> {
                    let $start = self;
                    $sum
                }
            }
        )*
    };
}

sums! {
    DateTime: |start, duration| start.checked_add(duration);
    DateTimeStamp: |start, duration| start.checked_add(duration);
    Date: |start, duration| start.checked_add(duration);
    // A time has no date that the months of a duration could move, so it takes the seconds alone.
    Time: |start, duration| start.wrapping_add(DayTimeDuration::from_seconds(duration.total_seconds())?);
    GYearMonth: |start, duration| start.checked_add(duration);
    GYear: |start, duration| start.checked_add(duration);
}
