//! The offset of a date or time from UTC.

use crate::{Datatype, Error, canonical_text::debug_as_text, temporal::representation};
use core::str::FromStr;

/// An offset from UTC in whole minutes, at most 14 hours either way (XSD 1.1 Part 2 section D.2.1).
///
/// ```
/// use xsd_rs::temporal::TimezoneOffset;
///
/// const INDIA: Option<TimezoneOffset> = TimezoneOffset::from_minutes(5 * 60 + 30);
/// assert_eq!(
///     INDIA.map(|offset| offset.to_string()),
///     Some(String::from("+05:30"))
/// );
/// assert_eq!(TimezoneOffset::from_minutes(15 * 60), None);
/// assert_eq!("+05:30".parse::<TimezoneOffset>().ok(), INDIA);
/// ```
#[doc(alias("FixedOffset", "UtcOffset"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimezoneOffset {
    /// The minutes east of UTC, from −840 to 840.
    minutes: i16,
}

impl TimezoneOffset {
    /// The offset of UTC, which can be written as `Z`, `+00:00` or `-00:00`.
    pub const UTC: TimezoneOffset = TimezoneOffset { minutes: 0 };

    /// The offset of this many minutes, positive east of UTC. `None` beyond 14 hours.
    #[must_use]
    pub const fn from_minutes(minutes: i16) -> Option<TimezoneOffset> {
        if minutes < -840 || minutes > 840 {
            None
        } else {
            Some(TimezoneOffset { minutes })
        }
    }

    /// The offset in minutes, positive east of UTC.
    #[must_use]
    pub fn minutes(self) -> i16 {
        self.minutes
    }
}

debug_as_text!(TimezoneOffset);

/// Reads `Z`, or a sign with hours and minutes, as in `-05:30` (XSD 1.1 Part 2 section D.2.2). Whitespace isn't
/// trimmed.
///
/// An offset isn't a datatype, so the error names `xs:dateTime`, whose values have such offsets.
impl FromStr for TimezoneOffset {
    type Err = Error;

    fn from_str(text: &str) -> Result<TimezoneOffset, Error> {
        representation::timezone_offset(text).map_err(|fault| Error::lexical(Datatype::DateTime, fault))
    }
}

#[cfg(test)]
mod tests {
    use crate::temporal::TimezoneOffset;

    #[test]
    fn an_offset_is_at_most_14_hours_either_way() {
        for minutes in [-840, -1, 0, 1, 840] {
            assert_eq!(TimezoneOffset::from_minutes(minutes).map(TimezoneOffset::minutes), Some(minutes));
        }
        for minutes in [i16::MIN, -841, 841, i16::MAX] {
            assert_eq!(TimezoneOffset::from_minutes(minutes), None);
        }
        assert_eq!(TimezoneOffset::from_minutes(0), Some(TimezoneOffset::UTC));
    }
}
