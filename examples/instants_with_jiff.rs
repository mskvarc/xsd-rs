//! How do I convert dates and times to `jiff` and back?
//!
//! You need this for time zones, for a calendar or for the current time, which this crate doesn't have. The feature
//! `jiff-1` adds the conversions.
//!
//! Pick the type of `jiff` by what you want to keep. A `Timestamp` is only the instant, so `09:30:00+02:00` comes back as
//! `07:30:00Z`. A `ZonedDateTime` keeps the offset. An `xs:dateTime` may have no offset, and then only a
//! `civil::DateTime` fits. If you know the offset, fill it in with `assume_timezone_offset`.

use jiff::{Timestamp, ZonedDateTime, civil};
use std::error::Error;
use xsd_rs::temporal::{DateTime, DateTimeStamp, TimezoneOffset};

fn main() -> Result<(), Box<dyn Error>> {
    let start: DateTimeStamp = xsd_rs::parse("2025-06-01T09:30:00+02:00")?;

    let instant: Timestamp = start.try_into()?;
    let back = DateTimeStamp::from(instant);
    assert_eq!(back.to_string(), "2025-06-01T07:30:00Z");
    // They are equal, because they are the same instant.
    assert_eq!(back, start);

    let zoned: ZonedDateTime = start.try_into()?;
    assert_eq!(DateTimeStamp::try_from(&zoned)?.to_string(), "2025-06-01T09:30:00+02:00");
    println!("{instant} and {zoned}");

    let local: DateTime = xsd_rs::parse("2025-06-01T09:30:00")?;
    assert_eq!(civil::DateTime::try_from(local)?, civil::date(2025, 6, 1).at(9, 30, 0, 0));
    assert!(Timestamp::try_from(local).is_err());
    let known = local.assume_timezone_offset("+02:00".parse::<TimezoneOffset>()?);
    assert_eq!(Timestamp::try_from(known)?, instant);

    // XSD has years beyond 9999, and `jiff` doesn't.
    let far: DateTimeStamp = xsd_rs::parse("12025-06-01T09:30:00Z")?;
    assert!(Timestamp::try_from(far).is_err());
    Ok(())
}
