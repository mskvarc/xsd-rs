//! The functions on dates and times (XQuery 1.0 and XPath 2.0 Functions and Operators sections 5.2, 10.5.7 to 10.5.21 and
//! 10.7).
//!
//! The components are those of the local value, so the implicit time zone does not matter for them.

use crate::{
    Datatype,
    Error,
    Value,
    numeric::Decimal,
    temporal::{Date, DateTime, DayTimeDuration, Time, TimezoneOffset},
    xpath::{
        error_code::ErrorCode,
        evaluator::Outcome,
        failure::Failure,
        functions::{Function, one, two},
        item::{AtomicType, Item},
        sequence::Sequence,
        sequence_type::{ItemType, SequenceType},
    },
};

/// The date and the time of `fn:dateTime` have different offsets.
const TWO_OFFSETS: ErrorCode = ErrorCode::new(*b"FORG0008");
/// A duration is not a valid offset of a time zone.
const NO_OFFSET: ErrorCode = ErrorCode::new(*b"FODT0003");

/// `xs:dateTime?`.
const OPTIONAL_DATE_TIME: SequenceType = SequenceType::optional(ItemType::of(Datatype::DateTime));
/// `xs:date?`.
const OPTIONAL_DATE: SequenceType = SequenceType::optional(ItemType::of(Datatype::Date));
/// `xs:time?`.
const OPTIONAL_TIME: SequenceType = SequenceType::optional(ItemType::of(Datatype::Time));
/// `xs:dayTimeDuration?`.
const OPTIONAL_TIMEZONE: SequenceType = SequenceType::optional(ItemType::of(Datatype::DayTimeDuration));

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    two("dateTime", [OPTIONAL_DATE, OPTIONAL_TIME], |_, date, time| {
        of(&date, |date| of(&time, |time| joined(date, time)))
    }),
    one("year-from-dateTime", [OPTIONAL_DATE_TIME], |_, argument| {
        of(&argument, |value: DateTime| Ok(integer(value.year())))
    }),
    one("month-from-dateTime", [OPTIONAL_DATE_TIME], |_, argument| {
        of(&argument, |value: DateTime| Ok(integer(value.month())))
    }),
    one("day-from-dateTime", [OPTIONAL_DATE_TIME], |_, argument| {
        of(&argument, |value: DateTime| Ok(integer(value.day())))
    }),
    one("year-from-date", [OPTIONAL_DATE], |_, argument| {
        of(&argument, |value: Date| Ok(integer(value.year())))
    }),
    one("month-from-date", [OPTIONAL_DATE], |_, argument| {
        of(&argument, |value: Date| Ok(integer(value.month())))
    }),
    one("day-from-date", [OPTIONAL_DATE], |_, argument| {
        of(&argument, |value: Date| Ok(integer(value.day())))
    }),
    one("hours-from-dateTime", [OPTIONAL_DATE_TIME], |_, argument| {
        of(&argument, |value: DateTime| Ok(integer(value.hour())))
    }),
    one("minutes-from-dateTime", [OPTIONAL_DATE_TIME], |_, argument| {
        of(&argument, |value: DateTime| Ok(integer(value.minute())))
    }),
    one("seconds-from-dateTime", [OPTIONAL_DATE_TIME], |_, argument| {
        of(&argument, |value: DateTime| seconds(value.second(), value.nanosecond()))
    }),
    one("hours-from-time", [OPTIONAL_TIME], |_, argument| {
        of(&argument, |value: Time| Ok(integer(value.hour())))
    }),
    one("minutes-from-time", [OPTIONAL_TIME], |_, argument| {
        of(&argument, |value: Time| Ok(integer(value.minute())))
    }),
    one("seconds-from-time", [OPTIONAL_TIME], |_, argument| {
        of(&argument, |value: Time| seconds(value.second(), value.nanosecond()))
    }),
    one("timezone-from-dateTime", [OPTIONAL_DATE_TIME], |_, argument| {
        of(&argument, |value: DateTime| timezone(value.timezone_offset()))
    }),
    one("timezone-from-date", [OPTIONAL_DATE], |_, argument| {
        of(&argument, |value: Date| timezone(value.timezone_offset()))
    }),
    one("timezone-from-time", [OPTIONAL_TIME], |_, argument| {
        of(&argument, |value: Time| timezone(value.timezone_offset()))
    }),
    one("adjust-dateTime-to-timezone", [OPTIONAL_DATE_TIME], |evaluation, argument| {
        of(&argument, |value| adjusted_date_time(value, Some(evaluation.context.clock.implicit_timezone)))
    }),
    two(
        "adjust-dateTime-to-timezone",
        [OPTIONAL_DATE_TIME, OPTIONAL_TIMEZONE],
        |_, argument, timezone| of(&argument, |value| adjusted_date_time(value, offset(&timezone)?)),
    ),
    one("adjust-date-to-timezone", [OPTIONAL_DATE], |evaluation, argument| {
        of(&argument, |value| adjusted_date(value, Some(evaluation.context.clock.implicit_timezone)))
    }),
    two("adjust-date-to-timezone", [OPTIONAL_DATE, OPTIONAL_TIMEZONE], |_, argument, timezone| {
        of(&argument, |value| adjusted_date(value, offset(&timezone)?))
    }),
    one("adjust-time-to-timezone", [OPTIONAL_TIME], |evaluation, argument| {
        of(&argument, |value| adjusted_time(value, Some(evaluation.context.clock.implicit_timezone)))
    }),
    two("adjust-time-to-timezone", [OPTIONAL_TIME, OPTIONAL_TIMEZONE], |_, argument, timezone| {
        of(&argument, |value| adjusted_time(value, offset(&timezone)?))
    }),
];

/// Applies a function to the value of an argument. The empty sequence stays empty.
fn of<'a, T: for<'v> TryFrom<&'v Value, Error = Error>>(argument: &Sequence<'_>, function: impl FnOnce(T) -> Outcome<'a>) -> Outcome<'a> {
    match argument.iter().next() {
        Some(item) => function(T::try_from(item.value())?),
        None => Ok(Sequence::EMPTY),
    }
}

/// A component as an `xs:integer`.
fn integer<'a>(component: impl Into<Decimal>) -> Sequence<'a> {
    Item::integer(component.into()).into()
}

/// The second with its fraction, as an `xs:decimal`.
fn seconds<'a>(second: u8, nanosecond: u32) -> Outcome<'a> {
    let nanoseconds = 1_000_000_000 * i128::from(second) + i128::from(nanosecond);
    Ok(Item::new(Decimal::new(nanoseconds, 9)?, AtomicType::DECIMAL).into())
}

/// An offset as an `xs:dayTimeDuration`. Without an offset the result is the empty sequence.
pub(super) fn timezone<'a>(offset: Option<TimezoneOffset>) -> Outcome<'a> {
    let Some(offset) = offset else { return Ok(Sequence::EMPTY) };
    Ok(Item::new(ahead_of_utc(offset)?, AtomicType::BuiltIn(Datatype::DayTimeDuration)).into())
}

/// The time by which the local time at an offset is ahead of UTC.
fn ahead_of_utc(offset: TimezoneOffset) -> Result<DayTimeDuration, Error> {
    DayTimeDuration::from_seconds(60 * i32::from(offset.minutes()))
}

/// `fn:dateTime` (section 5.2). Two different offsets are an error.
fn joined<'a>(date: Date, time: Time) -> Outcome<'a> {
    let joined = date.at(time).map_err(|_| TWO_OFFSETS)?;
    Ok(Item::new(joined, AtomicType::BuiltIn(Datatype::DateTime)).into())
}

/// The offset that an argument of the type `xs:dayTimeDuration?` gives (section 10.7). The empty sequence stands for no
/// offset.
fn offset(timezone: &Sequence<'_>) -> Result<Option<TimezoneOffset>, Failure> {
    let Some(timezone) = timezone.iter().next() else { return Ok(None) };
    let seconds = i32::try_from(&DayTimeDuration::try_from(timezone.value())?.total_seconds()).map_err(|_| NO_OFFSET)?;
    let minutes = i16::try_from(seconds / 60).ok().filter(|_| seconds % 60 == 0);
    minutes.and_then(TimezoneOffset::from_minutes).map(Some).ok_or(NO_OFFSET.into())
}

/// The change of the local time when one offset is replaced by another one and the instant stays the same. When one of the
/// two is missing, the local time does not change.
fn shift(from: Option<TimezoneOffset>, to: Option<TimezoneOffset>) -> Result<DayTimeDuration, Error> {
    match (from, to) {
        (Some(from), Some(to)) => DayTimeDuration::from_seconds(60 * (i32::from(to.minutes()) - i32::from(from.minutes()))),
        (_, _) => DayTimeDuration::from_seconds(0),
    }
}

/// `fn:adjust-dateTime-to-timezone` (section 10.7.1). Without an offset the result has none.
fn adjusted_date_time<'a>(value: DateTime, offset: Option<TimezoneOffset>) -> Outcome<'a> {
    let value = value.checked_add(shift(value.timezone_offset(), offset)?)?.replace_optional_offset(offset);
    Ok(Item::new(value, AtomicType::BuiltIn(Datatype::DateTime)).into())
}

/// `fn:adjust-date-to-timezone` (section 10.7.2). The result is the date at the new offset when the day starts at the old
/// one. Without an offset the date stays the same.
fn adjusted_date<'a>(value: Date, offset: Option<TimezoneOffset>) -> Outcome<'a> {
    let value = value.checked_add(shift(value.timezone_offset(), offset)?)?.replace_optional_offset(offset);
    Ok(Item::new(value, AtomicType::BuiltIn(Datatype::Date)).into())
}

/// `fn:adjust-time-to-timezone` (section 10.7.3). Without an offset the result has none.
fn adjusted_time<'a>(value: Time, offset: Option<TimezoneOffset>) -> Outcome<'a> {
    let value = value.wrapping_add(shift(value.timezone_offset(), offset)?)?.replace_optional_offset(offset);
    Ok(Item::new(value, AtomicType::BuiltIn(Datatype::Time)).into())
}
