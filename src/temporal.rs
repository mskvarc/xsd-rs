//! Dates, times and durations.
//!
//! Every type is `Copy`. The calendar is the Gregorian one for every year, with a year 0.
//!
//! # Dates and times
//!
//! - [`DateTime`]: `xs:dateTime`, a date and a time of day.
//! - [`DateTimeStamp`]: `xs:dateTimeStamp`, a date and a time of day with an offset.
//! - [`Date`]: `xs:date`, a day.
//! - [`Time`]: `xs:time`, a time of day.
//! - [`TimezoneOffset`]: an offset from UTC in minutes.
//!
//! # Parts of the calendar
//!
//! - [`GYearMonth`] and [`GYear`]: `xs:gYearMonth` and `xs:gYear`, one month and one year.
//! - [`GMonthDay`], [`GDay`] and [`GMonth`]: `xs:gMonthDay`, `xs:gDay` and `xs:gMonth`, which recur.
//!
//! # Durations
//!
//! - [`Duration`]: `xs:duration`, months and seconds.
//! - [`YearMonthDuration`]: `xs:yearMonthDuration`, months only.
//! - [`DayTimeDuration`]: `xs:dayTimeDuration`, seconds only.
//!
//! A duration holds a number of months and a number of seconds, which `total_months` and `total_seconds` return. The
//! methods `years`, `months`, `days`, `hours`, `minutes` and `seconds` return the parts that its canonical text shows.
//!
//! # Comparing and sorting
//!
//! A date or time keeps its fields as they were written, with an optional offset from UTC. `==` and `<` compare the
//! moments at which two values start, so `12:00:00Z` equals `13:00:00+01:00`. [`identical`](crate::XsdType::identical)
//! tells the two apart.
//!
//! A value without an offset can lie anywhere within 14 hours. So it can't always be compared with one that has an
//! offset, and then `<` and `>` are both false. [`DateTimeStamp`] always has an offset, and it's the only date or time
//! type with `Ord`.
//!
//! `values.sort_by(DateTime::total_cmp)` sorts a list of any of these types, durations included.
//! [`total_cmp`](crate::XsdType::total_cmp) counts a missing offset as UTC. If you know the offset, fill it in first
//! with [`DateTime::assume_timezone_offset`].
//!
//! [`Time`], [`GMonthDay`], [`GDay`] and [`GMonth`] recur, and two of them are compared within one round. The order
//! doesn't start again where a round ends.
//!
//! # Making and changing a value
//!
//! A constructor such as [`DateTime::new`] makes a value at a whole second without an offset. Add the rest with
//! `with_nanosecond` and `replace_timezone_offset`. [`DateTime::date`] and [`DateTime::time`] return the two parts of a
//! value, and [`Date::at`] joins a date and a time.
//!
//! `checked_add` moves a value by a duration, and `checked_sub` moves it back. [`Time`] has `wrapping_add` and
//! `wrapping_sub` instead, which take a [`DayTimeDuration`] and start again after midnight. The other three types that
//! recur have neither. `since` is the time between two values, as in [`DateTime::since`].
//!
//! `replace_timezone_offset` keeps the clock and changes the instant, and `without_timezone_offset` removes the offset.
//! [`DateTime::at_timezone_offset`] and [`DateTimeStamp::at_timezone_offset`] keep the instant and move the clock, for
//! example to UTC.
//!
//! # Years and fractions of a second
//!
//! You give and get a year as an `i64`. The types hold the years of an `i32`, and a year beyond them is
//! [`Unsupported`](crate::error::ErrorKind::Unsupported). A later version can hold more years. A second has at most
//! nine fraction digits, and that won't change within the major version.
//!
//! # Conversions with `chrono` and `jiff`
//!
//! The features `chrono-0_4` and `jiff-1` add conversions with the types of the two crates. A conversion never rounds,
//! cuts or guesses. It's a `From` where every value has a counterpart. Otherwise it's a `TryFrom`, and its error says
//! what the other side can't hold. This is where the types differ.
//!
//! | | This crate | `chrono` 0.4 | `jiff` 1 |
//! |---|---|---|---|
//! | Years | those of an `i32` | −262,143 to 262,142 | −9999 to 9999 |
//! | Instants | all in these years | all in these years at UTC | `-9999-01-02T01:59:59Z` to `9999-12-30T22:00:00.999999999Z` |
//! | Offsets from UTC | whole minutes, up to 14 hours | whole seconds, up to 23:59:59 | whole seconds, up to 25:59:59 |
//! | Seconds of a time | nanoseconds | nanoseconds | nanoseconds |
//! | Leap seconds | none | the second before with 1,000,000,000 nanoseconds or more | none |
//! | Seconds of a duration | up to 38 fraction digits | up to 9,223,372,036,854,775.807 either way, with nanoseconds | those of an `i64` and nanoseconds |
//! | Years and hours of a duration | those of a `u64` of months, and of the seconds | none | up to 19,998 years and 175,307,616 hours |
//!
//! These are the pairs, with what each direction refuses. A refused value of this crate has the kind
//! [`NoCounterpart`](crate::error::ErrorKind::NoCounterpart). A refused value of the other crate has the kind
//! [`ValueSpace`](crate::error::ErrorKind::ValueSpace).
//!
//! | This crate | The other crate | Refused on the way out | Refused on the way in |
//! |---|---|---|---|
//! | [`Date`] | `NaiveDate` of `chrono`, `civil::Date` of `jiff` | an offset, a year out of range | nothing |
//! | [`Time`] | `NaiveTime` of `chrono` | an offset | a leap second |
//! | [`Time`] | `civil::Time` of `jiff` | an offset | nothing |
//! | [`DateTime`] | `NaiveDateTime` of `chrono` | an offset, a year out of range | a leap second |
//! | [`DateTime`] | `civil::DateTime` of `jiff` | an offset, a year out of range | nothing |
//! | [`DateTime`] | `DateTime<Utc>` of `chrono` | no offset, an instant out of range | a leap second |
//! | [`DateTime`] | `Timestamp` of `jiff` | no offset, an instant out of range | nothing |
//! | [`DateTime`] | `DateTime<FixedOffset>` of `chrono` | no offset, a year or an instant out of range | a leap second, an offset with seconds or beyond 14 hours |
//! | [`DateTime`] | `ZonedDateTime` of `jiff` | no offset, an instant out of range | an offset with seconds or beyond 14 hours |
//! | [`DateTimeStamp`] | `DateTime<Utc>` of `chrono` | an instant out of range | a leap second |
//! | [`DateTimeStamp`] | `Timestamp` of `jiff` | an instant out of range | nothing |
//! | [`DateTimeStamp`] | `DateTime<FixedOffset>` of `chrono` | a year or an instant out of range | a leap second, an offset with seconds or beyond 14 hours |
//! | [`DateTimeStamp`] | `ZonedDateTime` of `jiff` | an instant out of range | an offset with seconds or beyond 14 hours |
//! | [`TimezoneOffset`] | `FixedOffset` of `chrono`, `Offset` of `jiff` | nothing | seconds, more than 14 hours |
//! | [`DayTimeDuration`] | `TimeDelta` of `chrono`, `SignedDuration` of `jiff` | a part of a nanosecond, seconds out of range | nothing |
//! | [`Duration`], [`YearMonthDuration`] | `Span` of `jiff` | a part of a nanosecond, a number out of range | there is no way in |
//!
//! Two things are lost. A `DateTime<Utc>` and a `Timestamp` hold no offset, so a value that comes back from one is at
//! UTC. A `ZonedDateTime` keeps its offset here, and loses the name and the rules of its time zone. The same goes for a
//! `DateTime` of `chrono` in another time zone, once its method `fixed_offset` has made one that converts.
//!
//! A day of a duration has 24 hours, while a day of a `Span` can have 23 or 25 in a time zone. So the `Span` of `P1D`
//! has 24 hours and no days, which keeps its length. If you mean days of the calendar, call `Span::round`.

mod arithmetic;
mod calendar;
mod canonical;
mod date;
mod date_time;
mod duration;
mod fragment;
mod gregorian;
mod mapping;
mod model;
mod offset;
pub(crate) mod rank;
mod representation;
mod subtraction;
mod time;
pub(crate) mod timeline;
mod usual_form;
mod value;

pub use date::Date;
pub use date_time::{DateTime, DateTimeStamp};
pub use duration::{DayTimeDuration, Duration, YearMonthDuration};
pub use gregorian::{GDay, GMonth, GMonthDay, GYear, GYearMonth};
pub use offset::TimezoneOffset;
pub use time::Time;
