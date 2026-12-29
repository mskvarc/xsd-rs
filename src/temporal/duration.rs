//! `xs:duration`, `xs:yearMonthDuration` and `xs:dayTimeDuration`.

use crate::{
    Context,
    Datatype,
    Error,
    XsdType,
    canonical_text::{append, debug_as_text, write_in_parts},
    error::{ErrorKind, Limit, cause::Requirement},
    numeric::Decimal,
    scan::fault::{Expected, Fault},
    xsd_type::{
        read_from_str,
        sealed::{Internal, LexicalMapping},
        total_cmp,
    },
};
use alloc::string::String;
use core::{cmp::Ordering, fmt};
use tempora::{
    Sign,
    Unit,
    lexical::Lexical,
    xsd::{self, OutOfRange, ParseError},
};

mod conversion;
mod equality;
mod order;
mod parts;
mod sum;
mod usual_form;

/// A value of `xs:duration`, a number of months and a number of seconds (XSD 1.1 Part 2 section 3.3.6).
///
/// A year is 12 months and a day is 86,400 seconds, so `P1Y` equals `P12M` and `P1D` equals `PT24H`. A month has no
/// fixed length, so `P1M` and `P30D` are neither equal nor ordered. The two numbers never have different signs.
///
/// ```
/// use std::time;
/// use xsd_rs::temporal::{DayTimeDuration, Duration};
///
/// let term: Duration = xsd_rs::parse("P1Y2M3DT4H")?;
/// assert_eq!((term.years(), term.months()), (1, 2));
/// assert_eq!((term.days(), term.hours()), (3, 4));
/// assert_eq!(term.total_months(), 14);
/// assert_eq!(term.total_seconds().to_string(), "273600");
/// assert_eq!(term, Duration::from_months_and_seconds(14, 273_600)?);
///
/// let month: Duration = xsd_rs::parse("P1M")?;
/// assert_eq!(month.partial_cmp(&xsd_rs::parse("P30D")?), None);
/// assert!(month < xsd_rs::parse("P32D")?);
///
/// let cycle: Duration = xsd_rs::parse("P400Y")?;
/// assert_eq!(cycle.partial_cmp(&xsd_rs::parse("P146097D")?), None);
///
/// let timeout: Duration = xsd_rs::parse("PT30S")?;
/// let length = time::Duration::try_from(DayTimeDuration::try_from(timeout)?)?;
/// assert_eq!(length, time::Duration::from_secs(30));
/// # Ok::<(), xsd_rs::Error>(())
/// ```
///
/// [`total_months`](Duration::total_months) and [`total_seconds`](Duration::total_seconds) return the two numbers. The
/// methods from [`years`](Duration::years) to [`seconds`](Duration::seconds) return the parts that the canonical text
/// shows, so `P14M` has one year and two months.
///
/// `P400Y` and `P146097D` have no order either. Whatever date you add them to, both lead to the same one, but durations
/// are equal only if both of their numbers are.
///
/// A [`core::time::Duration`] converts into this type, so you can pass one to the methods that add a duration. The way
/// back goes through [`DayTimeDuration`], because months have no fixed length.
#[doc(alias("Period", "Interval"))]
#[derive(Clone, Copy)]
pub struct Duration(xsd::Duration);

/// A value of `xs:yearMonthDuration`, a number of months (XSD 1.1 Part 2 section 3.4.26).
///
/// ```
/// use xsd_rs::temporal::YearMonthDuration;
///
/// let warranty: YearMonthDuration = xsd_rs::parse("P2Y6M")?;
/// assert_eq!((warranty.years(), warranty.months()), (2, 6));
/// assert_eq!(warranty.total_months(), 30);
/// assert!(warranty > YearMonthDuration::from_years(2)?);
/// assert_eq!(YearMonthDuration::from_months(-14)?.to_string(), "-P1Y2M");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct YearMonthDuration(xsd::YearMonthDuration);

/// A value of `xs:dayTimeDuration`, a number of seconds (XSD 1.1 Part 2 section 3.4.27).
///
/// It converts to and from [`core::time::Duration`].
///
/// ```
/// use std::time;
/// use xsd_rs::temporal::DayTimeDuration;
///
/// let timeout: DayTimeDuration = xsd_rs::parse("PT1M30S")?;
/// assert_eq!(timeout.minutes(), 1);
/// assert_eq!(timeout.total_seconds().to_string(), "90");
/// assert_eq!(
///     time::Duration::try_from(timeout)?,
///     time::Duration::from_secs(90)
/// );
/// assert_eq!(
///     DayTimeDuration::from(time::Duration::from_millis(1_500)).to_string(),
///     "PT1.5S"
/// );
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct DayTimeDuration(xsd::DayTimeDuration);

/// The absolute value of a duration, with its sign.
pub(super) struct Magnitude {
    /// Whether the duration is below zero.
    pub(super) is_negative: bool,
    /// The months.
    pub(super) months: u64,
    /// The whole seconds.
    pub(super) seconds: u128,
    /// The whole nanoseconds of the fraction of a second.
    pub(super) nanosecond: u32,
    /// Whether the fraction has a part of a nanosecond beside them.
    pub(super) is_finer: bool,
}

/// The sign of a duration.
fn sign(is_negative: bool) -> Sign {
    if is_negative { Sign::Negative } else { Sign::Positive }
}

/// The absolute value of the months that a constructor of `datatype` is given.
fn magnitude_of_months(months: i128, datatype: Datatype) -> Result<u64, Error> {
    u64::try_from(months.unsigned_abs()).map_err(|_| Error::unsupported(datatype, Limit::DurationMonths))
}

/// The absolute value of the seconds that a constructor of `datatype` is given.
fn magnitude_of_seconds(seconds: &Decimal, datatype: Datatype) -> Result<tempora::Decimal, Error> {
    seconds.magnitude().ok_or_else(|| Error::unsupported(datatype, Limit::DurationSeconds))
}

impl Duration {
    /// A duration of this many months and seconds.
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](ErrorKind::ValueSpace) if one number is positive and the other negative, and
    /// [`Unsupported`](ErrorKind::Unsupported) beyond a [`Limit`](crate::error::Limit).
    pub fn from_months_and_seconds(months: impl Into<i128>, seconds: impl Into<Decimal>) -> Result<Duration, Error> {
        let (months, seconds) = (months.into(), seconds.into());
        let is_negative = months < 0 || seconds.is_negative();
        if is_negative && (months > 0 || seconds > Decimal::from(0)) {
            return Err(Error::because(ErrorKind::ValueSpace, Datatype::Duration, Requirement::SameSign));
        }
        let months = magnitude_of_months(months, Datatype::Duration)?;
        let seconds = magnitude_of_seconds(&seconds, Datatype::Duration)?;
        Ok(Duration(xsd::Duration::new(sign(is_negative), months, seconds)))
    }

    /// All months of the duration, with twelve for each year. Negative for a negative duration.
    #[must_use]
    pub fn total_months(self) -> i128 {
        let months = i128::from(self.0.months());
        if self.is_negative() { -months } else { months }
    }

    /// All seconds of the duration, including those of the days, hours and minutes. Negative for a negative duration.
    #[doc(alias = "as_secs")]
    #[must_use]
    pub fn total_seconds(self) -> Decimal {
        let seconds = self.0.seconds();
        Decimal::from_parts(self.is_negative(), seconds.mantissa(), seconds.scale())
    }

    /// Whether the value is below zero.
    fn is_negative(self) -> bool {
        self.0.sign() == Sign::Negative
    }

    /// The numbers that an addition needs.
    pub(super) fn magnitude(self) -> Magnitude {
        let (seconds, fraction) = (self.0.seconds().integer_part(), self.0.seconds().fractional_part());
        let nanoseconds = match fraction.scale() {
            scale @ 0..=9 => fraction.mantissa() * 10_u128.pow(u32::from(9 - scale)),
            scale => fraction.mantissa() / 10_u128.pow(u32::from(scale - 9)),
        };
        Magnitude {
            is_negative: self.is_negative(),
            months: self.0.months(),
            seconds,
            // The fraction is below one, so these 32 bits hold its nanoseconds.
            nanosecond: (nanoseconds & 0xFFFF_FFFF) as u32,
            // The last digit is never a zero.
            is_finer: fraction.scale() > 9,
        }
    }
}

impl YearMonthDuration {
    /// A duration of this many months.
    ///
    /// # Errors
    ///
    /// Returns [`Unsupported`](ErrorKind::Unsupported) beyond `u64::MAX` months either way.
    pub fn from_months(months: impl Into<i128>) -> Result<YearMonthDuration, Error> {
        let months = months.into();
        let magnitude = magnitude_of_months(months, Datatype::YearMonthDuration)?;
        Ok(YearMonthDuration(xsd::YearMonthDuration::new(sign(months < 0), magnitude)))
    }

    /// All months of the duration, with twelve for each year. Negative for a negative duration.
    #[must_use]
    pub fn total_months(self) -> i128 {
        Duration::from(self).total_months()
    }
}

impl DayTimeDuration {
    /// A duration of this many seconds.
    ///
    /// ```
    /// use xsd_rs::temporal::DayTimeDuration;
    ///
    /// assert_eq!(DayTimeDuration::from_seconds(-90)?.to_string(), "-PT1M30S");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Unsupported`](ErrorKind::Unsupported) beyond a [`Limit`](crate::error::Limit).
    #[doc(alias = "from_secs")]
    pub fn from_seconds(seconds: impl Into<Decimal>) -> Result<DayTimeDuration, Error> {
        let seconds = seconds.into();
        let magnitude = magnitude_of_seconds(&seconds, Datatype::DayTimeDuration)?;
        Ok(DayTimeDuration(xsd::DayTimeDuration::new(sign(seconds.is_negative()), magnitude)))
    }

    /// All seconds of the duration, including those of the days, hours and minutes. Negative for a negative duration.
    #[doc(alias = "as_secs")]
    #[must_use]
    pub fn total_seconds(self) -> Decimal {
        Duration::from(self).total_seconds()
    }
}

/// The error for a literal that the grammar of `datatype` refuses at this byte, with the one reason that the datatype has.
fn lexical(datatype: Datatype, literal: &str, reason: Expected, position: usize) -> Error {
    Error::lexical(datatype, Fault { position, reason }.within(literal))
}

/// Whether a literal is the canonical representation of a value that no limit concerns.
///
/// Such a literal has no element of zero and none that belongs into a larger unit. The answer is `false` for zero itself and
/// for very long numbers too, which the caller has to look at more closely.
fn is_canonical<V>(literal: &Lexical<'_, V>) -> bool {
    /// The most digits of the years or the days, and of the fraction of a second. The months are below 2^64 with them, and
    /// the digits of the seconds below 2^128.
    const FEW: (usize, usize) = (18, 14);
    let is_below = |digits: &[u8], end: &[u8; 2]| match digits {
        [b'0', ..] => false,
        [_] => true,
        [tens, units] => [*tens, *units] < *end,
        [..] => false,
    };
    literal.elements().all(|element| {
        let digits = element.number().as_str().as_bytes();
        match element.unit() {
            Unit::Years | Unit::Days => matches!(digits, [b'1'..=b'9', rest @ ..] if rest.len() < FEW.0),
            Unit::Months => is_below(digits, b"12"),
            Unit::Hours => is_below(digits, b"24"),
            Unit::Minutes => is_below(digits, b"60"),
            Unit::Seconds => match digits.iter().position(|byte| *byte == b'.').map(|point| digits.split_at(point)) {
                None => is_below(digits, b"60"),
                Some((whole, fraction)) => (whole == b"0" || is_below(whole, b"60")) && fraction.len() <= 1 + FEW.1 && !fraction.ends_with(b"0"),
            },
            Unit::Weeks => false,
        }
    })
}

/// Writes what the three types share.
macro_rules! duration {
    ($($(#[$display:meta])* $type:ident;)*) => {
        $(
            impl LexicalMapping for $type {
                #[inline]
                fn check(literal: &str, _: Internal) -> Result<(), Error> {
                    /// Checks a literal in any form.
                    #[cold]
                    #[inline(never)]
                    fn check_any_form(literal: &str) -> Result<(), Error> {
                        if let Some(position) = usual_form::fault_of::<xsd::$type>(literal) {
                            return Err(lexical(Datatype::$type, literal, Expected::$type, position));
                        }
                        match xsd::$type::parse_lexical(literal) {
                            Ok(_) => Ok(()),
                            Err(refusal) => Err(lexical(Datatype::$type, literal, Expected::$type, refusal.position())),
                        }
                    }

                    match usual_form::is_canonical::<xsd::$type>(literal) {
                        Some(_) => Ok(()),
                        None => check_any_form(literal),
                    }
                }

                #[inline]
                fn read_common<R>(literal: &str, _: Internal, then: impl FnOnce(Self) -> R) -> Option<R> {
                    usual_form::read(literal, |duration| then($type(duration)))
                }

                #[cold]
                fn read(literal: &str, _: &Context<'_>, _: Internal) -> Result<$type, Error> {
                    if let Some(position) = usual_form::fault_of::<xsd::$type>(literal) {
                        return Err(lexical(Datatype::$type, literal, Expected::$type, position));
                    }
                    match literal.parse() {
                        Ok(duration) => Ok($type(duration)),
                        Err(ParseError::Syntax(refusal)) => Err(lexical(Datatype::$type, literal, Expected::$type, refusal.position())),
                        Err(ParseError::OutOfRange(OutOfRange::Months)) => Err(Error::unsupported(Datatype::$type, Limit::DurationMonths)),
                        Err(ParseError::OutOfRange(OutOfRange::Seconds)) => Err(Error::unsupported(Datatype::$type, Limit::DurationSeconds)),
                    }
                }

                #[inline]
                fn is_canonical(literal: &str, _: Internal) -> bool {
                    usual_form::is_canonical::<xsd::$type>(literal)
                        .unwrap_or_else(|| xsd::$type::parse_lexical(literal).is_ok_and(|lexical| is_canonical(&lexical)))
                }
            }

            impl XsdType for $type {
                const DATATYPE: Datatype = Datatype::$type;

                /// The order of `<`, with an answer for every pair.
                ///
                /// If `<` leaves two durations open, the four dates of XSD 1.1 Part 2 section 3.3.6.1 decide one after
                /// the other. If the two durations lead from each of them to the same date, the one with fewer months
                /// comes first.
                fn total_cmp(&self, other: &$type) -> Ordering {
                    Duration::from(*self).total_order((*other).into())
                }

                fn append_to(&self, text: &mut String) {
                    usual_form::append_to(&self.0, text).unwrap_or_else(|| append(self, text));
                }
            }

            read_from_str!($type);
            debug_as_text!($type);

            $(#[$display])*
            impl fmt::Display for $type {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    usual_form::write(&self.0, f).unwrap_or_else(|| write_in_parts(f, |out| write!(out, "{}", self.0)))
                }
            }
        )*
    };
}

duration! {
    /// Writes the canonical representation, such as `P1Y2M3DT4H5M6.7S`. Zero is `PT0S`. A width and a fill apply, and a
    /// precision has no effect.
    Duration;
    /// Writes the canonical representation, such as `P1Y2M`. Zero is `P0M`. A width and a fill apply, and a precision has
    /// no effect.
    YearMonthDuration;
    /// Writes the canonical representation, such as `P3DT4H5M6.7S`. Zero is `PT0S`. A width and a fill apply, and a
    /// precision has no effect.
    DayTimeDuration;
}

total_cmp! {
    temporal::Duration: "P30D", "P1M";
    temporal::YearMonthDuration: "P1Y", "P6M";
    temporal::DayTimeDuration: "P1D", "PT12H";
}
