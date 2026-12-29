//! How do I sort times when some have no offset?
//!
//! You need this for a log or a feed that several programs write. A time without an offset can be up to 14 hours away from
//! what it shows, so it has no order beside a time that is near. `<` and `>` are both false then, and `partial_cmp`
//! returns `None`.
//!
//! `total_cmp` sorts them anyway and counts a missing offset as UTC. The order is then always the same, but it can be
//! wrong. If you know where the times come from, fill in the offset first with `assume_timezone_offset`.

use std::error::Error;
use xsd_rs::temporal::{DateTime, DateTimeStamp, TimezoneOffset};

fn main() -> Result<(), Box<dyn Error>> {
    let log = ["2025-03-01T12:00:00Z", "2025-03-01T12:30:00", "2025-03-01T12:00:00+02:00"];
    let mut times: Vec<DateTime> = log.into_iter().map(xsd_rs::parse).collect::<Result<_, _>>()?;

    times.sort_by(DateTime::total_cmp);
    assert_eq!(
        times.iter().map(DateTime::to_string).collect::<Vec<_>>(),
        ["2025-03-01T12:00:00+02:00", "2025-03-01T12:00:00Z", "2025-03-01T12:30:00"]
    );

    // The last two can't be compared. A time that is more than 14 hours away can.
    let local: DateTime = xsd_rs::parse("2025-03-01T12:30:00")?;
    let noon: DateTime = xsd_rs::parse("2025-03-01T12:00:00Z")?;
    let tomorrow: DateTime = xsd_rs::parse("2025-03-02T12:00:00Z")?;
    assert_eq!(local.partial_cmp(&noon), None);
    assert!(local < tomorrow);

    // The source writes local times in Paris, so the time without an offset comes before noon in Greenwich.
    let paris: TimezoneOffset = "+01:00".parse()?;
    let mut stamps: Vec<DateTimeStamp> = times.iter().map(|time| time.assume_timezone_offset(paris)).collect();
    stamps.sort();
    assert_eq!(
        stamps.iter().map(DateTimeStamp::to_string).collect::<Vec<_>>(),
        ["2025-03-01T12:00:00+02:00", "2025-03-01T12:30:00+01:00", "2025-03-01T12:00:00Z"]
    );
    for stamp in &stamps {
        println!("{stamp}");
    }
    Ok(())
}
