//! The positions that the numbers of `fn:substring` and `fn:subsequence` select (XQuery 1.0 and XPath 2.0 Functions and
//! Operators sections 7.4.3 and 15.1.10).

use crate::xpath::{
    operators::{numeric::Number, rounding::Rounding},
    sequence::Sequence,
};
use core::ops::Range;

/// The positions from `start` on, at most `length` of them. Without a length all of them are selected.
///
/// Both numbers are of the type `xs:double`. `start` is counted from 1, and the result is counted from 0. NaN selects
/// nothing.
pub(super) fn selected(start: &Sequence<'_>, length: Option<&Sequence<'_>>) -> Range<u128> {
    let start = Rounding::HalfUp.whole_binary(double(start));
    let end = length.map_or(f64::INFINITY, |length| start + Rounding::HalfUp.whole_binary(double(length)));
    if start.is_nan() || end.is_nan() {
        return 0..0;
    }
    positions_before(start)..positions_before(end)
}

/// The value of an argument of the type `xs:double`.
fn double(argument: &Sequence<'_>) -> f64 {
    let item = argument.iter().next();
    match item.as_ref().and_then(Number::of) {
        Some(Number::Double(number)) => number,
        Some(Number::Integer(_) | Number::Decimal(_) | Number::Float(_)) | None => f64::NAN,
    }
}

/// The number of positions that are less than a whole number. The first position is 1.
fn positions_before(number: f64) -> u128 {
    if number <= 1.0 {
        return 0;
    }
    let number = Number::Double(number).as_integer();
    number.map_or(u128::MAX, |number| number.unsigned_abs() - 1)
}
