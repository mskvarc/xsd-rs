//! The casts between the durations, and from `xs:dateTime` and `xs:date` to the types of their parts (XQuery 1.0 and XPath
//! 2.0 Functions and Operators sections 17.1.4 and 17.1.5).
//!
//! A cast copies the local fields of the value. It copies the offset as well, if the value has one.

use crate::{
    Value,
    temporal::{Date, DateTime, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, YearMonthDuration},
    xpath::{budget::Budget, error_code::ErrorCode, failure::Failure},
};

/// The duration that a value holds.
fn duration(value: &Value) -> Result<Duration, Failure> {
    if let Value::Duration(duration) = value {
        Ok(*duration)
    } else {
        Err(ErrorCode::TYPE.into())
    }
}

/// Casts a duration to `xs:yearMonthDuration`, which keeps its months.
pub(super) fn year_month_duration(value: &Value, _: &mut Budget) -> Result<Value, Failure> {
    Ok(YearMonthDuration::from_months(duration(value)?.total_months())?.into())
}

/// Casts a duration to `xs:dayTimeDuration`, which keeps its seconds.
pub(super) fn day_time_duration(value: &Value, _: &mut Budget) -> Result<Value, Failure> {
    Ok(DayTimeDuration::from_seconds(duration(value)?.total_seconds())?.into())
}

/// The date of an `xs:date` or an `xs:dateTime`.
fn day(value: &Value) -> Result<Date, Failure> {
    if let Value::Date(date) = value {
        Ok(*date)
    } else if let Value::DateTime(moment) = value {
        Ok(moment.date())
    } else {
        Err(ErrorCode::TYPE.into())
    }
}

/// Casts an `xs:date` to `xs:dateTime`, which is the start of the day.
pub(super) fn date_time(value: &Value, _: &mut Budget) -> Result<Value, Failure> {
    let day = day(value)?;
    let start = DateTime::new(day.year(), day.month(), day.day(), 0, 0, 0)?;
    Ok(start.replace_optional_offset(day.timezone_offset()).into())
}

/// Casts an `xs:dateTime` to `xs:time`.
pub(super) fn time(value: &Value, _: &mut Budget) -> Result<Value, Failure> {
    if let Value::DateTime(moment) = value {
        Ok(moment.time().into())
    } else {
        Err(ErrorCode::TYPE.into())
    }
}

/// Casts an `xs:dateTime` to `xs:date`.
pub(super) fn date(value: &Value, _: &mut Budget) -> Result<Value, Failure> {
    day(value).map(Value::from)
}

/// Casts an `xs:dateTime` or an `xs:date` to `xs:gYearMonth`.
pub(super) fn g_year_month(value: &Value, _: &mut Budget) -> Result<Value, Failure> {
    let day = day(value)?;
    Ok(GYearMonth::new(day.year(), day.month())?.replace_optional_offset(day.timezone_offset()).into())
}

/// Casts an `xs:dateTime` or an `xs:date` to `xs:gYear`.
pub(super) fn g_year(value: &Value, _: &mut Budget) -> Result<Value, Failure> {
    let day = day(value)?;
    Ok(GYear::new(day.year())?.replace_optional_offset(day.timezone_offset()).into())
}

/// Casts an `xs:dateTime` or an `xs:date` to `xs:gMonthDay`.
pub(super) fn g_month_day(value: &Value, _: &mut Budget) -> Result<Value, Failure> {
    let day = day(value)?;
    Ok(GMonthDay::new(day.month(), day.day())?.replace_optional_offset(day.timezone_offset()).into())
}

/// Casts an `xs:dateTime` or an `xs:date` to `xs:gDay`.
pub(super) fn g_day(value: &Value, _: &mut Budget) -> Result<Value, Failure> {
    let day = day(value)?;
    Ok(GDay::new(day.day())?.replace_optional_offset(day.timezone_offset()).into())
}

/// Casts an `xs:dateTime` or an `xs:date` to `xs:gMonth`.
pub(super) fn g_month(value: &Value, _: &mut Budget) -> Result<Value, Failure> {
    let day = day(value)?;
    Ok(GMonth::new(day.month())?.replace_optional_offset(day.timezone_offset()).into())
}
