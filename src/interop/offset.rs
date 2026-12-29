//! The offset of another crate, which counts seconds, as one of whole minutes.

use crate::{
    Datatype,
    Error,
    error::{ErrorKind, cause::Requirement},
    scan::fault::Expected,
    temporal::TimezoneOffset,
};

/// The offset of so many seconds, positive to the east of UTC. The refusal names `xs:dateTime`, whose values have such
/// offsets, because an offset is not a datatype.
pub(super) fn from_whole_seconds(seconds: i32) -> Result<TimezoneOffset, Error> {
    if seconds % 60 != 0 {
        return Err(Error::because(ErrorKind::ValueSpace, Datatype::DateTime, Requirement::WholeMinutes));
    }
    let offset = i16::try_from(seconds / 60).ok().and_then(TimezoneOffset::from_minutes);
    offset.ok_or_else(|| Error::because(ErrorKind::ValueSpace, Datatype::DateTime, Expected::Offset))
}
