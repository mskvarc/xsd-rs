//! The usual form of a duration, which nearly every sender writes, read and written with the kernels.
//!
//! `tempora` reads and writes every other literal and every other value. It also finds the fault of a text where the kernel does not
//! know it for sure.

use crate::{
    canonical_text::pad,
    kernel::{
        duration::{DAY_TO_SECOND, Duration, YEAR_TO_MONTH, YEAR_TO_SECOND, duration, fault},
        word_text::{WordText, append, written},
    },
    temporal::duration::sign,
};
use alloc::string::String;
use core::fmt;
use tempora::{Decimal, Sign, xsd};

/// The nanoseconds of a second.
const NANOSECONDS: u64 = 1_000_000_000;

/// 10^0 to 10^9.
pub(super) const POWERS_OF_TEN: [u64; 10] = [1, 10, 100, 1000, 10_000, 100_000, 1_000_000, 10_000_000, 100_000_000, NANOSECONDS];

/// A duration of `tempora` as numbers of months and seconds.
pub(super) trait Numbers: Sized {
    /// The first and the last rank of the designators that its literals have.
    const DESIGNATORS: (u8, u8);

    /// The duration of a literal. `None` when it does not fit, which is never so in the usual form.
    fn from_literal(numbers: Duration) -> Option<Self>;

    /// The sign, the months and the seconds.
    fn parts(&self) -> (Sign, u64, Decimal);
}

impl Numbers for xsd::Duration {
    const DESIGNATORS: (u8, u8) = YEAR_TO_SECOND;

    #[inline]
    fn from_literal(numbers: Duration) -> Option<xsd::Duration> {
        Some(xsd::Duration::new(sign(numbers.is_negative), numbers.months, seconds(numbers)?))
    }

    #[inline]
    fn parts(&self) -> (Sign, u64, Decimal) {
        (self.sign(), self.months(), self.seconds())
    }
}

impl Numbers for xsd::YearMonthDuration {
    const DESIGNATORS: (u8, u8) = YEAR_TO_MONTH;

    #[inline]
    fn from_literal(numbers: Duration) -> Option<xsd::YearMonthDuration> {
        Some(xsd::YearMonthDuration::new(sign(numbers.is_negative), numbers.months))
    }

    #[inline]
    fn parts(&self) -> (Sign, u64, Decimal) {
        (self.sign(), self.months(), Decimal::ZERO)
    }
}

impl Numbers for xsd::DayTimeDuration {
    const DESIGNATORS: (u8, u8) = DAY_TO_SECOND;

    #[inline]
    fn from_literal(numbers: Duration) -> Option<xsd::DayTimeDuration> {
        Some(xsd::DayTimeDuration::new(sign(numbers.is_negative), seconds(numbers)?))
    }

    #[inline]
    fn parts(&self) -> (Sign, u64, Decimal) {
        (self.sign(), 0, self.seconds())
    }
}

/// The seconds of a literal with their fraction.
#[inline]
fn seconds(Duration { seconds, fraction, places, .. }: Duration) -> Option<Decimal> {
    if places == 0 {
        return Some(Decimal::from_integer(seconds.into()));
    }
    let power = *POWERS_OF_TEN.get(usize::from(places))?;
    Decimal::new(u128::from(seconds) * u128::from(power) + u128::from(fraction), places).ok()
}

/// Whether a text is a literal in the usual form. `Some` also says whether it is surely the canonical representation of its value.
#[inline]
pub(super) fn is_canonical<V: Numbers>(literal: &str) -> Option<bool> {
    duration(literal.as_bytes(), V::DESIGNATORS).map(|numbers| numbers.is_shortest)
}

/// The byte at which a text that is no literal in the usual form is surely none at all. It is where `tempora` finds the fault too,
/// which takes several times as long.
pub(super) fn fault_of<V: Numbers>(text: &str) -> Option<usize> {
    fault(text.as_bytes(), V::DESIGNATORS)
}

/// Reads a literal and returns what `then` makes of the value. Each caller has a `then` of its own and with it a function of its
/// own, so nothing goes through memory on the way to it.
#[inline]
pub(super) fn read<V: Numbers, R>(literal: &str, then: impl FnOnce(V) -> R) -> Option<R> {
    V::from_literal(duration(literal.as_bytes(), V::DESIGNATORS)?).map(then)
}

/// The room for the text of a duration whose years and days have at most four digits. It has at most 35 characters.
const SHORT: usize = 48;

/// The room for the text of any duration, which has at most 80 characters.
const LARGE: usize = 88;

/// Writes the canonical representation of a value as one text. `None` for zero and for more than nine digits of a second, which
/// `tempora` writes.
///
/// The type of the value is a parameter down to the kernel, so each type has a function of its own without what it lacks.
#[inline]
pub(super) fn write<V: Numbers>(value: &V, f: &mut fmt::Formatter<'_>) -> Option<fmt::Result> {
    let parts = Parts::of(value)?;
    Some(match parts.short() {
        Some(short) => pad(f, written(|text| push_short(value, short, text)).as_str()),
        None => pad(f, written(|text| push_large(value, parts, text)).as_str()),
    })
}

/// Appends the canonical representation of a value to another text. `None` as for [`write`].
#[inline]
pub(super) fn append_to<V: Numbers>(value: &V, text: &mut String) -> Option<()> {
    let parts = Parts::of(value)?;
    match parts.short() {
        Some(short) => append(text, |text| push_short(value, short, text)),
        None => append(text, |text| push_large(value, parts, text)),
    }
    Some(())
}

/// The months, the whole seconds and the nanoseconds behind them. The sign comes from the value.
#[derive(Clone, Copy)]
struct Parts<M, S> {
    /// The months.
    months: M,
    /// The whole seconds.
    seconds: S,
    /// The nanoseconds.
    nanosecond: u32,
}

impl Parts<u64, u128> {
    /// The parts of a value that is not zero and has at most nine digits of a second.
    #[inline]
    fn of<V: Numbers>(value: &V) -> Option<Parts<u64, u128>> {
        let (_, months, seconds) = value.parts();
        let (seconds, nanosecond) = split(seconds)?;
        let is_zero = months == 0 && seconds == 0 && nanosecond == 0;
        (!is_zero).then_some(Parts { months, seconds, nanosecond })
    }

    /// The same parts when the years and the days have at most four digits each.
    #[inline]
    fn short(self) -> Option<Parts<u32, u32>> {
        Some(Parts {
            months: u32::try_from(self.months).ok().filter(|months| *months < 120_000)?,
            seconds: u32::try_from(self.seconds).ok().filter(|seconds| *seconds < 864_000_000)?,
            nanosecond: self.nanosecond,
        })
    }
}

/// Whether a value is below zero.
#[inline]
fn is_negative<V: Numbers>(value: &V) -> bool {
    value.parts().0 == Sign::Negative
}

/// Adds the canonical representation of a value with short parts.
#[inline]
fn push_short<V: Numbers>(value: &V, parts: Parts<u32, u32>, text: &mut WordText<'_, SHORT>) {
    text.push_duration(is_negative(value), parts.months, parts.seconds, parts.nanosecond);
}

/// Adds the canonical representation of a value of any size.
#[inline]
fn push_large<V: Numbers>(value: &V, parts: Parts<u64, u128>, text: &mut WordText<'_, LARGE>) {
    text.push_large_duration(is_negative(value), parts.months, parts.seconds, parts.nanosecond);
}

/// The whole seconds and the nanoseconds behind them.
#[inline]
fn split(seconds: Decimal) -> Option<(u128, u32)> {
    let mantissa = seconds.mantissa();
    let places = usize::from(seconds.scale());
    if places == 0 {
        return Some((mantissa, 0));
    }
    let unit = *POWERS_OF_TEN.get(9_usize.checked_sub(places)?)?;
    let power = *POWERS_OF_TEN.get(places)?;
    let (whole, rest) = match u64::try_from(mantissa) {
        Ok(mantissa) => ((mantissa / power).into(), mantissa % power),
        Err(_) => (mantissa / u128::from(power), u64::try_from(mantissa % u128::from(power)).ok()?),
    };
    Some((whole, u32::try_from(rest * unit).ok()?))
}

#[cfg(test)]
mod tests;
