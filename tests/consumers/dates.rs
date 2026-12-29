//! Dates and times that have to be sorted and handed to a date library.

use crate::Outcome;
use jiff::{Timestamp, ZonedDateTime, civil};
use xsd_rs::{
    error::ErrorKind,
    temporal::{DateTime, DateTimeStamp, TimezoneOffset},
};

/// Literals with an offset have an order. Those without one are sorted after an offset is agreed, or are kept apart.
pub(crate) fn literals_are_sorted_with_and_without_an_offset() -> Outcome {
    let literals = ["2025-03-01T12:00:00Z", "2025-03-01T12:00:00", "2025-03-01T12:00:00+02:00"];
    let read = literals.into_iter().map(xsd_rs::parse::<DateTime>).collect::<Result<Vec<_>, _>>()?;

    let (mut stamps, mut without_offset) = (Vec::new(), Vec::new());
    for value in &read {
        match DateTimeStamp::try_from(*value) {
            Ok(stamp) => stamps.push(stamp),
            Err(_) => without_offset.push(*value),
        }
    }
    stamps.sort();
    let sorted = stamps.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(sorted, ["2025-03-01T12:00:00+02:00", "2025-03-01T12:00:00Z"]);
    assert_eq!(without_offset.len(), 1);

    let mut agreed = read.iter().map(|value| value.assume_timezone_offset(TimezoneOffset::UTC)).collect::<Vec<_>>();
    agreed.sort();
    assert_eq!(agreed.first().map(ToString::to_string).as_deref(), Some("2025-03-01T12:00:00+02:00"));
    Ok(())
}

/// An instant loses its offset in a `Timestamp` and keeps it in a `ZonedDateTime`.
pub(crate) fn an_instant_goes_to_jiff_and_back() -> Outcome {
    let stamp: DateTimeStamp = xsd_rs::parse("2025-03-01T12:00:00+02:00")?;
    let instant: Timestamp = stamp.try_into()?;
    assert_eq!(instant, "2025-03-01T10:00:00Z".parse()?);
    assert_eq!(DateTimeStamp::from(instant).to_string(), "2025-03-01T10:00:00Z");

    let zoned: ZonedDateTime = stamp.try_into()?;
    assert_eq!(DateTimeStamp::try_from(&zoned)?.to_string(), "2025-03-01T12:00:00+02:00");

    let local: DateTime = xsd_rs::parse("2025-03-01T12:00:00")?;
    assert_eq!(civil::DateTime::try_from(local)?, civil::date(2025, 3, 1).at(12, 0, 0, 0));
    let refused = Timestamp::try_from(local).map_err(|error| error.kind());
    assert_eq!(refused, Err(ErrorKind::NoCounterpart));
    Ok(())
}
