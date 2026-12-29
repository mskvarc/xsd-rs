//! The casts to `xs:float`, `xs:double`, `xs:decimal`, `xs:integer` and `xs:boolean` (XQuery 1.0 and XPath 2.0 Functions and
//! Operators sections 17.1.3 and 17.1.6).

use crate::{
    Value,
    numeric::{Decimal, Double, Float},
    xpath::{
        budget::Budget,
        error_code::ErrorCode,
        failure::Failure,
        operators::{
            floating_point::{BIAS, FRACTION_BITS, parts},
            numeric,
            rounding::Rounding,
        },
    },
};
use alloc::format;

/// NaN and the infinities cannot be cast to a decimal (section 17.1.3.3).
const NO_EXACT_VALUE: ErrorCode = ErrorCode::new(*b"FOCA0002");

/// The operand of a cast to a number or a boolean.
enum NumericSource<'v> {
    /// A value of `xs:decimal`.
    Exact(&'v Decimal),
    /// A value of `xs:double` or `xs:float`. For an `xs:boolean` it is 1 or 0.
    Binary(f64),
}

impl NumericSource<'_> {
    /// The number for a value. The error is that the cast is not supported.
    fn of(value: &Value) -> Result<NumericSource<'_>, Failure> {
        match value {
            Value::Decimal(number) => Ok(NumericSource::Exact(number)),
            Value::Float(number) => Ok(NumericSource::Binary(number.get().into())),
            Value::Double(number) => Ok(NumericSource::Binary(number.get())),
            Value::Boolean(truth) => Ok(NumericSource::Binary(f64::from(u8::from(*truth)))),
            Value::String(_)
            | Value::Duration(_)
            | Value::DateTime(_)
            | Value::Time(_)
            | Value::Date(_)
            | Value::GYearMonth(_)
            | Value::GYear(_)
            | Value::GMonthDay(_)
            | Value::GDay(_)
            | Value::GMonth(_)
            | Value::HexBinary(_)
            | Value::Base64Binary(_)
            | Value::AnyUri(_)
            | Value::QName(_)
            | Value::Notation(_)
            | Value::List(_) => Err(ErrorCode::TYPE.into()),
        }
    }
}

/// Casts a value to `xs:float` (section 17.1.3.1).
pub(super) fn float(value: &Value, budget: &mut Budget) -> Result<Value, Failure> {
    let number = match NumericSource::of(value)? {
        NumericSource::Exact(number) => numeric::to_f32(number, budget)?,
        NumericSource::Binary(number) => shortened(number),
    };
    Ok(Float::new(number).into())
}

/// Casts a value to `xs:double` (section 17.1.3.2).
pub(super) fn double(value: &Value, budget: &mut Budget) -> Result<Value, Failure> {
    let number = match NumericSource::of(value)? {
        NumericSource::Exact(number) => numeric::to_f64(number, budget)?,
        NumericSource::Binary(number) => number,
    };
    Ok(Double::new(number).into())
}

/// Casts a value to `xs:decimal` (section 17.1.3.3). An `xs:integer` never gets here, because it is an `xs:decimal` already.
pub(super) fn decimal(value: &Value, budget: &mut Budget) -> Result<Value, Failure> {
    match NumericSource::of(value)? {
        NumericSource::Exact(_) => Err(ErrorCode::TYPE.into()),
        NumericSource::Binary(number) => exact(number, budget).map(Value::from),
    }
}

/// Casts a value to `xs:integer`, which drops the fraction (section 17.1.3.4).
pub(super) fn integer(value: &Value, budget: &mut Budget) -> Result<Value, Failure> {
    let number = match NumericSource::of(value)? {
        NumericSource::Exact(number) => Rounding::TowardZero.whole(number, budget)?,
        NumericSource::Binary(number) => exact(Rounding::TowardZero.whole_binary(number), budget)?,
    };
    Ok(number.into())
}

/// Casts a value to `xs:boolean`. Zero and NaN become false (section 17.1.6).
pub(super) fn boolean(value: &Value, _: &mut Budget) -> Result<Value, Failure> {
    let is_false = match NumericSource::of(value)? {
        NumericSource::Exact(number) => number.cmp_zero().is_eq(),
        NumericSource::Binary(number) => number == 0.0 || number.is_nan(),
    };
    Ok((!is_false).into())
}

/// The decimal number with exactly the value of a binary number (section 17.1.3.3). The section requires the closest decimal
/// number that the implementation supports, and this crate supports the exact one.
pub(in crate::xpath) fn exact(number: f64, budget: &mut Budget) -> Result<Decimal, Failure> {
    if !number.is_finite() {
        return Err(NO_EXACT_VALUE.into());
    }
    let (exponent, mantissa) = parts(number);
    // The number is an integer times 2^−`places`, so it has at most this many digits after the point.
    let places = if mantissa == 0 {
        0
    } else {
        (BIAS + u64::from(FRACTION_BITS)).saturating_sub(exponent + u64::from(mantissa.trailing_zeros()))
    };
    let places = usize::try_from(places).unwrap_or(usize::MAX);
    // Three bits hold less than one decimal digit. The first digit, the sign and the point are added.
    let digits_before_point = usize::try_from(exponent.saturating_sub(BIAS) / 3).unwrap_or(usize::MAX);
    budget.build_text(digits_before_point.saturating_add(places).saturating_add(3))?;
    format!("{number:.places$}").parse().map_err(Failure::from)
}

/// Casts an `xs:double` to `xs:float` (section 17.1.3.1). The result is not always the nearest one.
///
/// The section truncates the mantissa to 24 bits. When the exponent is out of range after that, the result is an infinity or
/// zero. So a number that needs all 24 bits never becomes a subnormal number.
pub(in crate::xpath) fn shortened(number: f64) -> f32 {
    /// The number of mantissa bits that are dropped.
    const EXTRA_BITS: u32 = 29;
    /// The biased exponent of an `f64` that corresponds to the biased exponent 0 of an `f32`.
    const SMALLEST: u64 = BIAS - 127;
    if number.is_nan() {
        return f32::NAN;
    }
    let (exponent, mantissa) = parts(number);
    // The bits of the result without the sign.
    let bits = if exponent >= SMALLEST + 255 {
        f32::INFINITY.to_bits().into()
    } else if exponent > SMALLEST {
        // The leading bit of the mantissa is not stored. Here it adds one to the exponent, which was reduced by one for that.
        ((exponent - SMALLEST - 1) << 23) + (mantissa >> EXTRA_BITS)
    } else {
        // A subnormal number is an integer times 2^−149, and the bits are that integer.
        let excess = SMALLEST + 1 - exponent + u64::from(EXTRA_BITS);
        if u64::from(mantissa.trailing_zeros()) < excess {
            0
        } else {
            mantissa >> excess
        }
    };
    f32::from_bits((bits % (1 << 31)) as u32).copysign(if number.is_sign_negative() { -1.0 } else { 1.0 })
}
