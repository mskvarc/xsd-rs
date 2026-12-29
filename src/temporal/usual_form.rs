//! The usual form of a literal, which nearly every sender writes, with its values from [`date_time`](crate::kernel::date_time).
//!
//! A function of this module gives what a literal writes to its argument `map`, with how it is written, and returns what that makes
//! of it. It returns
//! `None` for a literal in another form and for a text that is none. The scanner then reads it and finds the fault.
//!
//! Each caller has a `map` of its own and with it a function of its own, so nothing goes through memory on the way to it.

use crate::{
    kernel::date_time,
    temporal::{
        TimezoneOffset,
        calendar::days_in_month,
        model::{Properties, TimeOfDay},
    },
};

/// How a literal in the usual form is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Spelling {
    /// It is the canonical representation of its value.
    Canonical,
    /// It has a zero that the canonical representation leaves out, or an offset of zero that is not `Z`.
    Long,
}

/// Writes the function that reads the literals of a datatype. It takes the kernel for the form and the properties that the
/// datatype has.
macro_rules! readers {
    ($($(#[$documentation:meta])* $name:ident: $kernel:ident, $($property:ident)+;)*) => {
        $(
            $(#[$documentation])*
            #[inline]
            pub(super) fn $name<T>(literal: &str, map: impl FnOnce(Properties, Option<TimezoneOffset>, Spelling) -> T) -> Option<T> {
                let fields = date_time::$kernel(literal.as_bytes())?;
                // Every month has 28 days. The year 0 stands for an absent one, and its February has 29. A day without a month has
                // no other limit.
                if fields.day > 28 && fields.month > 0 && fields.day > days_in_month(fields.year.into(), fields.month) {
                    return None;
                }
                let timezone_offset = match fields.offset {
                    Some(minutes) => Some(TimezoneOffset::from_minutes(minutes)?),
                    None => None,
                };
                let mut properties = Properties::default();
                $(properties.$property = Some(property!($property fields));)+
                let spelling = if fields.has_spare_zero { Spelling::Long } else { Spelling::Canonical };
                Some(map(properties, timezone_offset, spelling))
            }
        )*
    };
}

/// A property of these fields.
macro_rules! property {
    (year $fields:ident) => {
        $fields.year.into()
    };
    (month $fields:ident) => {
        $fields.month
    };
    (day $fields:ident) => {
        $fields.day
    };
    (time $fields:ident) => {
        TimeOfDay {
            hour: $fields.hour,
            minute: $fields.minute,
            second: $fields.second,
            nanosecond: $fields.nanosecond,
        }
    };
}

readers! {
    /// Reads a literal of `xs:dateTime`.
    date_time: date_and_time, year month day time;
    /// Reads a literal of `xs:time`.
    time: time, time;
    /// Reads a literal of `xs:date`.
    date: date, year month day;
    /// Reads a literal of `xs:gYearMonth`.
    g_year_month: year_and_month, year month;
    /// Reads a literal of `xs:gYear`.
    g_year: year, year;
    /// Reads a literal of `xs:gMonthDay`.
    g_month_day: month_and_day, month day;
    /// Reads a literal of `xs:gDay`.
    g_day: day, day;
    /// Reads a literal of `xs:gMonth`.
    g_month: month, month;
}

/// Reads a literal of `xs:dateTimeStamp`.
#[inline]
pub(super) fn date_time_stamp<T>(literal: &str, map: impl FnOnce(Properties, TimezoneOffset, Spelling) -> T) -> Option<T> {
    date_time(literal, |properties, timezone_offset, spelling| {
        Some(map(properties, timezone_offset?, spelling))
    })?
}

#[cfg(test)]
mod tests;
