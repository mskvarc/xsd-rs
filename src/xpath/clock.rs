//! The implicit time zone and the current time (XPath 2.0 section 2.1.2).

use crate::{
    Context,
    temporal::{DateTimeStamp, DayTimeDuration, TimezoneOffset},
};
use core::{cell::OnceCell, time::Duration};
#[cfg(all(feature = "std", not(any(target_os = "trusty", target_os = "unknown", target_os = "vexos", target_os = "zkvm"))))]
use std::time::SystemTime;

/// The implicit time zone and the current time of one assessment. Neither of them changes during the assessment (XSD 1.1 Part
/// 1 section 3.13.4.2).
///
/// The system clock is read once, when an expression first asks for the time.
#[derive(Debug)]
pub(crate) struct Clock {
    /// The offset that a date or time without one is treated as having.
    pub(super) implicit_timezone: TimezoneOffset,
    /// The current time, which is filled in when an expression first asks for it. `None` stands for an unknown time.
    now: OnceCell<Option<DateTimeStamp>>,
}

impl Clock {
    /// The clock for an assessment in this context.
    pub(crate) fn new(context: &Context<'_>) -> Clock {
        Clock {
            implicit_timezone: context.implicit_timezone,
            now: context.current_date_time.map_or_else(OnceCell::new, |now| OnceCell::from(Some(now))),
        }
    }

    /// The current time. `None` when neither the context nor a system clock gives it.
    pub(super) fn now(&self) -> Option<DateTimeStamp> {
        *self.now.get_or_init(|| system_time(self.implicit_timezone))
    }
}

/// The time of the system clock in the implicit time zone. `None` when [`since_1970`] knows no time.
fn system_time(timezone: TimezoneOffset) -> Option<DateTimeStamp> {
    let since_1970 = since_1970()?;
    let ahead_of_utc = DayTimeDuration::from_seconds(60 * i32::from(timezone.minutes())).ok()?;
    let local = DateTimeStamp::new(1970, 1, 1, 0, 0, 0, timezone).ok()?.checked_add(since_1970).ok()?;
    local.checked_add(ahead_of_utc).ok()
}

/// The time that has passed since the start of 1970. `None` when the clock is set to an earlier time, and where there is no
/// clock.
///
/// Only the standard library has access to a clock. It panics when it is asked for the time on a target without one, such as
/// `wasm32-unknown-unknown`, so those targets are named here.
fn since_1970() -> Option<Duration> {
    cfg_select! {
        all(feature = "std", not(any(target_os = "trusty", target_os = "unknown", target_os = "vexos", target_os = "zkvm"))) => {
            SystemTime::UNIX_EPOCH.elapsed().ok()
        }
        _ => None,
    }
}
