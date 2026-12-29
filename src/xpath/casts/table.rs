//! The table of the supported casts (XQuery 1.0 and XPath 2.0 Functions and Operators section 17.1).

use crate::{
    Datatype::{
        self,
        Base64Binary,
        Boolean,
        Date,
        DateTime,
        DayTimeDuration,
        Decimal,
        Double,
        Duration,
        Float,
        GDay,
        GMonth,
        GMonthDay,
        GYear,
        GYearMonth,
        HexBinary,
        Integer,
        Time,
        YearMonthDuration,
    },
    Value,
    binary,
    xpath::{
        budget::Budget,
        casts::{calendar, numbers},
        error_code::ErrorCode,
        failure::Failure,
    },
};

/// A function that casts a value and pays for the work.
pub(super) type Conversion = fn(&Value, &mut Budget) -> Result<Value, Failure>;

/// Each source type with the types that it can be cast to. The types are the primitive datatypes, `xs:integer` and the two
/// types derived from `xs:duration`.
///
/// A missing target is an `N` in the table of the standard. Some casts work for every source and are left out here. These are
/// the casts to the type itself, to a type that it is derived from, to `xs:string` and to `xs:untypedAtomic`. The rows of the
/// last two are left out as well.
static CASTS: &[(Datatype, &[(Datatype, Conversion)])] = &[
    (
        Float,
        &[
            (Double, numbers::double),
            (Decimal, numbers::decimal),
            (Integer, numbers::integer),
            (Boolean, numbers::boolean),
        ],
    ),
    (
        Double,
        &[
            (Float, numbers::float),
            (Decimal, numbers::decimal),
            (Integer, numbers::integer),
            (Boolean, numbers::boolean),
        ],
    ),
    (
        Decimal,
        &[
            (Float, numbers::float),
            (Double, numbers::double),
            (Integer, numbers::integer),
            (Boolean, numbers::boolean),
        ],
    ),
    (Integer, &[(Float, numbers::float), (Double, numbers::double), (Boolean, numbers::boolean)]),
    (
        Boolean,
        &[
            (Float, numbers::float),
            (Double, numbers::double),
            (Decimal, numbers::decimal),
            (Integer, numbers::integer),
        ],
    ),
    (
        Duration,
        &[
            (YearMonthDuration, calendar::year_month_duration),
            (DayTimeDuration, calendar::day_time_duration),
        ],
    ),
    (YearMonthDuration, &[(DayTimeDuration, calendar::day_time_duration)]),
    (DayTimeDuration, &[(YearMonthDuration, calendar::year_month_duration)]),
    (
        DateTime,
        &[
            (Time, calendar::time),
            (Date, calendar::date),
            (GYearMonth, calendar::g_year_month),
            (GYear, calendar::g_year),
            (GMonthDay, calendar::g_month_day),
            (GDay, calendar::g_day),
            (GMonth, calendar::g_month),
        ],
    ),
    (
        Date,
        &[
            (DateTime, calendar::date_time),
            (GYearMonth, calendar::g_year_month),
            (GYear, calendar::g_year),
            (GMonthDay, calendar::g_month_day),
            (GDay, calendar::g_day),
            (GMonth, calendar::g_month),
        ],
    ),
    (Base64Binary, &[(HexBinary, hex_binary)]),
    (HexBinary, &[(Base64Binary, base64_binary)]),
];

/// The type of the table that a datatype is or is derived from.
pub(super) fn row(datatype: Datatype) -> Datatype {
    let not_primitive = [Integer, YearMonthDuration, DayTimeDuration];
    let of_table = not_primitive.into_iter().find(|row| datatype == *row || datatype.is_derived_from(*row));
    of_table.or(datatype.primitive().map(Datatype::from)).unwrap_or(datatype)
}

/// The function that casts from one type of the table to another one.
///
/// # Errors
///
/// A cast that the standard does not support is a type error.
pub(super) fn conversion(source: Datatype, target: Datatype) -> Result<Conversion, Failure> {
    let casts = CASTS.iter().find(|(row, _)| *row == source).map_or(&[][..], |(_, casts)| *casts);
    let conversion = casts.iter().find(|(column, _)| *column == target).map(|(_, conversion)| *conversion);
    conversion.ok_or(ErrorCode::TYPE.into())
}

/// Casts an `xs:base64Binary` to `xs:hexBinary` (section 17.1.7).
fn hex_binary(value: &Value, budget: &mut Budget) -> Result<Value, Failure> {
    let Value::Base64Binary(octets) = value else {
        return Err(ErrorCode::TYPE.into());
    };
    budget.build_text(octets.len())?;
    Ok(binary::HexBinary::from(&**octets).into())
}

/// Casts an `xs:hexBinary` to `xs:base64Binary` (section 17.1.7).
fn base64_binary(value: &Value, budget: &mut Budget) -> Result<Value, Failure> {
    let Value::HexBinary(octets) = value else {
        return Err(ErrorCode::TYPE.into());
    };
    budget.build_text(octets.len())?;
    Ok(binary::Base64Binary::from(&**octets).into())
}
