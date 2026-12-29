//! A duration as the seconds in an `i64` and the nanoseconds from which another crate makes its signed duration.

use crate::{Datatype, Error, error::cause::Requirement, temporal::DayTimeDuration};

/// The whole seconds and the nanoseconds, both with the sign of the duration.
///
/// Returns [`NoCounterpart`](crate::error::ErrorKind::NoCounterpart) for a fraction below a nanosecond and for seconds that do not fit.
pub(super) fn to_signed_parts(duration: DayTimeDuration) -> Result<(i64, i32), Error> {
    let (is_negative, length) = duration.to_length()?;
    let (seconds, nanoseconds) = (length.as_secs(), length.subsec_nanos().cast_signed());
    let (seconds, nanoseconds) = if is_negative {
        (0_i64.checked_sub_unsigned(seconds), -nanoseconds)
    } else {
        (0_i64.checked_add_unsigned(seconds), nanoseconds)
    };
    let refused = || Error::no_counterpart(Datatype::DayTimeDuration, Requirement::LengthInRange);
    Ok((seconds.ok_or_else(refused)?, nanoseconds))
}
