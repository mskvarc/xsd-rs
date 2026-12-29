//! The conversions between the durations, and those from and to the length of `core`.

use crate::{
    Datatype,
    Error,
    error::{ErrorKind, cause::Requirement},
    temporal::duration::{DayTimeDuration, Duration, YearMonthDuration, sign},
};
use core::time;
use tempora::xsd;

/// The same value.
impl From<YearMonthDuration> for Duration {
    fn from(duration: YearMonthDuration) -> Duration {
        Duration(duration.0.into())
    }
}

/// The same value.
impl From<DayTimeDuration> for Duration {
    fn from(duration: DayTimeDuration) -> Duration {
        Duration(duration.0.into())
    }
}

/// The same value. A duration with seconds is refused.
impl TryFrom<Duration> for YearMonthDuration {
    type Error = Error;

    fn try_from(duration: Duration) -> Result<YearMonthDuration, Error> {
        duration
            .0
            .try_into()
            .map(YearMonthDuration)
            .map_err(|_| Error::because(ErrorKind::ValueSpace, Datatype::YearMonthDuration, Requirement::MonthsAlone))
    }
}

/// The same value. A duration with months is refused.
impl TryFrom<Duration> for DayTimeDuration {
    type Error = Error;

    fn try_from(duration: Duration) -> Result<DayTimeDuration, Error> {
        duration
            .0
            .try_into()
            .map(DayTimeDuration)
            .map_err(|_| Error::because(ErrorKind::ValueSpace, Datatype::DayTimeDuration, Requirement::SecondsAlone))
    }
}

/// The same length as the `Duration` of `core`.
impl From<time::Duration> for DayTimeDuration {
    fn from(duration: time::Duration) -> DayTimeDuration {
        DayTimeDuration(duration.into())
    }
}

/// The same length as the `Duration` of `core`, without months.
impl From<time::Duration> for Duration {
    fn from(duration: time::Duration) -> Duration {
        Duration::from(DayTimeDuration::from(duration))
    }
}

impl DayTimeDuration {
    /// The duration of this length, or its negative. A length of zero has no sign.
    pub(crate) fn from_length(is_negative: bool, length: time::Duration) -> DayTimeDuration {
        let magnitude = xsd::DayTimeDuration::from(length).seconds();
        DayTimeDuration(xsd::DayTimeDuration::new(sign(is_negative), magnitude))
    }

    /// Whether the duration is below zero, and its length without the sign.
    ///
    /// # Errors
    ///
    /// Returns [`NoCounterpart`](ErrorKind::NoCounterpart) for a fraction below a nanosecond and for more than `u64::MAX`
    /// seconds.
    pub(crate) fn to_length(self) -> Result<(bool, time::Duration), Error> {
        let length = Duration::from(self).magnitude();
        if length.is_finer {
            return Err(Error::no_counterpart(Datatype::DayTimeDuration, Requirement::WholeNanoseconds));
        }
        let seconds = u64::try_from(length.seconds).map_err(|_| Error::no_counterpart(Datatype::DayTimeDuration, Requirement::LengthInRange))?;
        Ok((length.is_negative, time::Duration::new(seconds, length.nanosecond)))
    }
}

/// The same length as a `Duration` of `core`.
///
/// A negative duration, a fraction below a nanosecond and more than `u64::MAX` seconds have no counterpart.
impl TryFrom<DayTimeDuration> for time::Duration {
    type Error = Error;

    fn try_from(duration: DayTimeDuration) -> Result<time::Duration, Error> {
        match duration.to_length()? {
            (false, length) => Ok(length),
            (true, _) => Err(Error::no_counterpart(Datatype::DayTimeDuration, Requirement::NotNegative)),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        error::ErrorKind,
        temporal::{DayTimeDuration, Duration, YearMonthDuration},
    };
    use core::time;

    #[test]
    fn a_duration_converts_only_into_the_type_that_has_its_fields() {
        let minute = DayTimeDuration::from(time::Duration::from_secs(60));
        let duration = Duration::from(minute);
        assert_eq!(DayTimeDuration::try_from(duration), Ok(minute));
        let refused = YearMonthDuration::try_from(duration).map_err(|error| error.kind());
        assert_eq!(refused, Err(ErrorKind::ValueSpace));
    }

    #[test]
    fn some_durations_have_no_length_of_core() {
        let length = |literal: &str| literal.parse().and_then(|duration: DayTimeDuration| time::Duration::try_from(duration));
        assert_eq!(length("PT18446744073709551615.999999999S"), Ok(time::Duration::MAX));
        for literal in ["-PT1S", "PT0.0000000001S", "PT18446744073709551616S"] {
            assert_eq!(length(literal).map_err(|error| error.kind()), Err(ErrorKind::NoCounterpart), "{literal}");
        }
    }

    #[test]
    fn a_length_of_core_comes_back() {
        let length = time::Duration::new(90, 500);
        assert_eq!(time::Duration::try_from(DayTimeDuration::from(length)), Ok(length));
        let back = DayTimeDuration::try_from(Duration::from(length)).and_then(time::Duration::try_from);
        assert_eq!(back, Ok(length));
    }
}
