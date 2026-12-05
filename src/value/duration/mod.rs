use crate::{
    Datatype,
    DurationDatatype,
    ParseXsd,
    XsdValue,
    format_nanoseconds,
    lexical::{InvalidDuration, LexicalFormOf},
};
use core::{
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
};
use jiff::{SignedDuration, Span, civil};
use std::str::FromStr;

/// Value space of the `xsd:dayTimeDuration` datatype.
pub mod day_time_duration;
pub use day_time_duration::*;

/// Value space of the `xsd:yearMonthDuration` datatype.
pub mod year_month_duration;
pub use year_month_duration::*;

#[derive(Debug, thiserror::Error)]
#[error("duration outside the supported range")]
/// Error raised when a lexical form denotes a duration this crate cannot
/// represent.
///
/// XSD sets no bound on durations. This crate holds `xsd:duration` and
/// `xsd:yearMonthDuration` values in a [`jiff::Span`], which supports up to
/// 239,976 months (19,998 years) and 631,107,417,600 seconds (7,304,484 days)
/// either way, and `xsd:dayTimeDuration` values in a
/// [`jiff::SignedDuration`], which supports up to `i64::MAX` seconds either
/// way. Both exceed the 119,999 months and 31,622,400 seconds that XSD 1.1
/// Part 2 §5.4 requires of every processor. A duration outside this range is
/// not invalid: it is beyond what this crate can process.
pub struct UnsupportedDuration;

#[derive(Debug, thiserror::Error)]
/// Error raised when a lexical form cannot be turned into an `xsd:duration`
/// or `xsd:dayTimeDuration` value.
pub enum DurationValueError {
    #[error(transparent)]
    /// The duration is outside the range this crate supports.
    UnsupportedDuration(#[from] UnsupportedDuration),

    #[error(transparent)]
    /// The seconds are finer than this crate supports.
    UnsupportedPrecision(#[from] crate::UnsupportedPrecision),
}

#[derive(Debug, Clone, Copy)]
/// Value space of the `xsd:duration` datatype: a number of months and an
/// exact number of seconds, both non-negative or both non-positive.
///
/// The value is a [`Span`] with only its months, seconds and nanoseconds
/// set, and fewer nanoseconds than a second. It adds to a date the way XSD
/// adds a duration to a `dateTime`: months first, then seconds.
///
/// Two durations are equal when their months and seconds are. They are
/// ordered as XSD 1.1 Part 2 §3.3.6.1 orders them, by adding each to the
/// four `dateTime` values `1696-09-01T00:00:00Z`, `1697-02-01T00:00:00Z`,
/// `1903-03-01T00:00:00Z` and `1903-07-01T00:00:00Z` with
/// `·dateTimePlusDuration·` (§E.3.3): one duration is less than another
/// when it gives the earlier instant from all four. When the four disagree,
/// the durations are incomparable and `partial_cmp` returns `None`. `P1M`
/// and `P30D` are: a month from `1697-02-01` is 28 days, but a month from
/// `1903-03-01` is 31. The order is partial, so `Duration` does not
/// implement [`Ord`]; it agrees with the total orders of
/// [`YearMonthDuration`] and [`DayTimeDuration`] on the durations those
/// types hold.
///
/// Durations that differ can still give the same instant from all four
/// `dateTime` values: `P400Y` and `P146097D` do, as every 400 years of the
/// Gregorian calendar have 146,097 days. §3.3.6.1 holds that only identical
/// durations are equal, so these are incomparable.
///
/// The four `dateTime` values do not give every length a number of months
/// can have: 9 months from a 1 May span 276 days, but from those values only
/// 273 to 275. This order still puts `P9M` before `P276D`, as §3.3.6.1
/// defines it.
pub struct Duration(Span);

impl Duration {
    /// Creates a duration from its months and seconds.
    ///
    /// Returns `None` if they have opposite signs, or if they are outside the
    /// range of a [`Span`].
    pub fn new(months: i32, seconds: SignedDuration) -> Option<Self> {
        if (months < 0 && seconds.is_positive()) || (months > 0 && seconds.is_negative()) {
            return None;
        }

        Span::new()
            .try_months(months)
            .and_then(|span| span.try_seconds(seconds.as_secs()))
            .and_then(|span| span.try_nanoseconds(seconds.subsec_nanos()))
            .ok()
            .map(Self)
    }

    /// Returns the months of this duration.
    pub fn months(&self) -> i32 {
        self.0.get_months()
    }

    /// Returns the seconds of this duration.
    pub fn seconds(&self) -> SignedDuration {
        // The nanoseconds are fewer than a second, so they fit an `i32`.
        SignedDuration::new(self.0.get_seconds(), self.0.get_nanoseconds() as i32)
    }

    /// Returns this duration as a [`Span`] of months, seconds and
    /// nanoseconds.
    pub fn as_span(&self) -> Span {
        self.0
    }

    /// Consumes this value, returning its lexical representation.
    pub fn into_string(self) -> String {
        self.to_string()
    }

    /// Returns the instant `·dateTimePlusDuration·` (XSD 1.1 Part 2 §E.3.3)
    /// gives when adding this duration to `00:00:00Z` on `start`, the first
    /// day of a month, in nanoseconds since `1970-01-01T00:00:00Z`.
    ///
    /// The day of `start` is the first, so adding months never pins it: the
    /// months lead to the first day of another month, and the seconds count
    /// on from there. Unlike adding the [`Span`] to a `jiff::civil::DateTime`,
    /// this never fails: the months move the year by at most 19,998 and the
    /// seconds by under 20,000 more, so the result stays within about
    /// 1.3 × 10^21 nanoseconds either way, far inside an `i128`.
    fn nanoseconds_after(&self, start: civil::Date) -> i128 {
        let month = i64::from(start.year()) * 12 + i64::from(start.month() - 1) + i64::from(self.months());
        let days = days_to_month_start(month.div_euclid(12), month.rem_euclid(12) + 1);

        i128::from(days) * NANOSECONDS_PER_DAY + self.seconds().as_nanos()
    }
}

/// Number of nanoseconds in a day: XSD ignores leap seconds (§E.3.3).
const NANOSECONDS_PER_DAY: i128 = 86_400 * 1_000_000_000;

/// Dates of the four `dateTime` values, all at `00:00:00Z`, from which XSD
/// 1.1 Part 2 §3.3.6.1 orders durations.
///
/// Each is the first day of a month, which [`Duration::nanoseconds_after`]
/// relies on.
const ORDER_REFERENCES: [civil::Date; 4] = [
    civil::date(1696, 9, 1),
    civil::date(1697, 2, 1),
    civil::date(1903, 3, 1),
    civil::date(1903, 7, 1),
];

/// Returns the number of days from `1970-01-01` to the first day of `month`
/// (1 to 12) in `year`, in the proleptic Gregorian calendar with a year 0,
/// that of XSD 1.1 Part 2 §E.3.2.
///
/// Unlike `jiff::civil::Date`, it covers years beyond -9999..=9999. The
/// algorithm is Howard Hinnant's `days_from_civil`, which counts from March
/// so that a leap day ends its year. Its `i64` arithmetic is exact far
/// beyond the years -18,302 to 21,901 that durations reach.
fn days_to_month_start(year: i64, month: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;

    era * 146_097 + day_of_era - 719_468
}

impl PartialEq for Duration {
    fn eq(&self, other: &Self) -> bool {
        self.0.fieldwise() == other.0.fieldwise()
    }
}

impl Eq for Duration {}

impl Hash for Duration {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.fieldwise().hash(state)
    }
}

impl PartialOrd for Duration {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self == other {
            return Some(Ordering::Equal);
        }

        let [first, rest @ ..] = ORDER_REFERENCES.map(|start| self.nanoseconds_after(start).cmp(&other.nanoseconds_after(start)));

        // Equal instants from all four `dateTime` values do not make
        // different durations equal: §3.3.6.1 equates only identical ones.
        (first != Ordering::Equal && rest.iter().all(|&order| order == first)).then_some(first)
    }
}

impl From<Duration> for Span {
    fn from(value: Duration) -> Self {
        value.0
    }
}

impl XsdValue for Duration {
    fn datatype(&self) -> Datatype {
        Datatype::Duration(DurationDatatype::Duration)
    }
}

impl ParseXsd for Duration {
    type LexicalForm = crate::lexical::Duration;
}

#[derive(Debug, thiserror::Error)]
/// Error raised when parsing a string as an `xsd:duration` value.
pub enum DurationFromStrError {
    #[error(transparent)]
    /// The string is not in the `xsd:duration` lexical space.
    Syntax(#[from] InvalidDuration<String>),

    #[error(transparent)]
    /// The string is a valid lexical form but denotes a duration this crate
    /// does not support.
    Value(#[from] DurationValueError),
}

impl FromStr for Duration {
    type Err = DurationFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lexical_value = crate::lexical::Duration::new(s).map_err(InvalidDuration::into_owned)?;
        lexical_value.try_as_value().map_err(Into::into)
    }
}

impl fmt::Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        format_duration(self.months(), self.seconds(), f)
    }
}

/// Writes the canonical lexical form of the duration of `months` and
/// `seconds`, which do not have opposite signs.
///
/// A zero duration is written `PT0S`, as XSD does for `xsd:duration` and
/// `xsd:dayTimeDuration`.
pub(crate) fn format_duration(months: i32, seconds: SignedDuration, f: &mut fmt::Formatter) -> fmt::Result {
    if months < 0 || seconds.is_negative() {
        f.write_str("-")?;
    }

    f.write_str("P")?;

    let months = months.unsigned_abs();
    let (year, month) = (months / 12, months % 12);

    if year > 0 {
        write!(f, "{year}Y")?;
    }

    if month > 0 {
        write!(f, "{month}M")?;
    }

    let seconds = seconds.unsigned_abs();
    let nanoseconds = seconds.subsec_nanos();
    let seconds = seconds.as_secs();
    let (day, seconds) = (seconds / 86_400, seconds % 86_400);
    let (hour, seconds) = (seconds / 3_600, seconds % 3_600);
    let (minute, second) = (seconds / 60, seconds % 60);

    if day > 0 {
        write!(f, "{day}D")?;
    }

    if hour > 0 || minute > 0 || second > 0 || nanoseconds > 0 || (months == 0 && day == 0) {
        f.write_str("T")?;

        if hour > 0 {
            write!(f, "{hour}H")?;
        }

        if minute > 0 {
            write!(f, "{minute}M")?;
        }

        if second > 0 || nanoseconds > 0 || (months == 0 && day == 0 && hour == 0 && minute == 0) {
            write!(f, "{second}")?;
            format_nanoseconds(nanoseconds, f)?;
            f.write_str("S")?;
        }
    }

    Ok(())
}

#[cfg(feature = "serde")]
impl serde::Serialize for Duration {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.into_string().serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Duration {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = Duration;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a http://www.w3.org/2001/XMLSchema#duration")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                v.parse().map_err(|e| E::custom(e))
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_consistent_order;

    fn duration(s: &str) -> Duration {
        s.parse().unwrap()
    }

    fn days(days: i64) -> Duration {
        Duration::new(0, SignedDuration::from_secs(days * 86_400)).unwrap()
    }

    /// Deterministic xorshift generator, so failures reproduce.
    struct Rng(u64);

    impl Rng {
        /// Returns a number in `0..n`.
        fn below(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % n
        }

        /// Returns a number in `-bound..=bound`.
        fn signed(&mut self, bound: i64) -> i64 {
            self.below(2 * bound as u64 + 1) as i64 - bound
        }

        /// Returns a duration of up to `months` months and `seconds` seconds
        /// either way. One in four has no months, one in four no seconds,
        /// and half of the others whole seconds.
        fn duration(&mut self, months: i64, seconds: i64) -> Duration {
            let sign = if self.below(2) == 0 { 1 } else { -1 };
            let months = if self.below(4) == 0 { 0 } else { self.signed(months).abs() };
            let (seconds, nanoseconds) = match self.below(4) {
                0 => (0, 0),
                1 | 2 => (self.signed(seconds).abs(), 0),
                _ => (self.signed(seconds).abs(), self.below(1_000_000_000) as i32),
            };

            Duration::new((sign * months) as i32, SignedDuration::new(sign * seconds, sign as i32 * nanoseconds)).unwrap()
        }

        /// Returns a duration close to `duration` in the order: up to 60
        /// months more or fewer, made up for by the days of as many average
        /// months fewer or more, give or take three days and up to a day of
        /// seconds. `None` if months and seconds come out with opposite
        /// signs.
        fn near(&mut self, duration: Duration) -> Option<Duration> {
            let months = self.signed(60);
            // 400 years have 4,800 months and 146,097 days.
            let days = (months * 146_097).div_euclid(4_800) + self.signed(3);
            let jitter = match self.below(4) {
                0 => SignedDuration::ZERO,
                1 => SignedDuration::from_secs(self.signed(86_400)),
                2 => SignedDuration::from_nanos(self.signed(1_000_000_000)),
                _ => SignedDuration::from_nanos(self.signed(1)),
            };

            Duration::new(
                duration.months() + months as i32,
                duration.seconds() - SignedDuration::from_secs(days * 86_400) + jitter,
            )
        }

        /// Returns a duration that differs from `duration` but gives the
        /// same instant from every `dateTime`: 400 years traded for their
        /// 146,097 days, one way or the other. `None` if months and seconds
        /// come out with opposite signs.
        fn four_centuries_traded(&mut self, duration: Duration) -> Option<Duration> {
            let sign = if self.below(2) == 0 { 1 } else { -1 };
            Duration::new(
                duration.months() - sign * 4_800,
                duration.seconds() + SignedDuration::from_secs(i64::from(sign) * 146_097 * 86_400),
            )
        }
    }

    /// Number of days in `month` of `year`: `·daysInMonth·`, XSD 1.1 Part 2
    /// §E.3.2.
    fn days_in_month(year: i64, month: i64) -> i64 {
        match month {
            2 if year % 400 == 0 || (year % 4 == 0 && year % 100 != 0) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    #[test]
    fn days_to_month_start_matches_jiff() {
        let epoch = civil::date(1970, 1, 1);
        for year in civil::Date::MIN.year()..=civil::Date::MAX.year() {
            for month in 1..=12 {
                let expected = civil::date(year, month, 1).duration_since(epoch).as_secs() / 86_400;
                assert_eq!(days_to_month_start(year.into(), month.into()), expected, "{year}-{month:02}-01");
            }
        }
    }

    #[test]
    fn days_to_month_start_beyond_jiff() {
        // Past the years of `jiff`, through those durations reach from the
        // four `dateTime` values, each month is as long as `·daysInMonth·`
        // says.
        for year in -20_000..=22_000 {
            for month in 1..=12 {
                let (next_year, next_month) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
                let length = days_to_month_start(next_year, next_month) - days_to_month_start(year, month);
                assert_eq!(length, days_in_month(year, month), "{year}-{month:02}");
            }
        }
    }

    #[test]
    fn order_spec_examples() {
        // XSD 1.1 Part 2 §3.3.6.1: "1697-02-01T00:00:00Z + P1M <
        // 1697-02-01T00:00:00Z + P30D, but 1903-03-01T00:00:00Z + P1M >
        // 1903-03-01T00:00:00Z + P30D, so that P1M <> P30D."
        let (month, thirty_days) = (duration("P1M"), duration("P30D"));
        let start = civil::date(1697, 2, 1);
        assert!(month.nanoseconds_after(start) < thirty_days.nanoseconds_after(start));
        let start = civil::date(1903, 3, 1);
        assert!(month.nanoseconds_after(start) > thirty_days.nanoseconds_after(start));
        assert_eq!(month.partial_cmp(&thirty_days), None);

        // §2.2.3: "P1M is ·incomparable· with P31D."
        assert_eq!(duration("P1M").partial_cmp(&duration("P31D")), None);

        // XSD 1.0 Part 2 §3.2.6.2, which orders durations from the same
        // four `dateTime` values: "P1Y > P364D <> P365D <> P366D < P367D",
        // "P1M > P27D <> P28D <> P29D <> P30D <> P31D < P32D" and
        // "P5M > P149D <> P150D <> P151D <> P152D <> P153D < P154D".
        for (months, fewest, most) in [("P1Y", 365, 366), ("P1M", 28, 31), ("P5M", 150, 153)] {
            let months = duration(months);
            assert_eq!(months.partial_cmp(&days(fewest - 1)), Some(Ordering::Greater), "{months}");
            for between in (fewest..=most).map(days) {
                assert_eq!(months.partial_cmp(&between), None, "{months} <=> {between}");
            }
            assert_eq!(months.partial_cmp(&days(most + 1)), Some(Ordering::Less), "{months}");
        }

        // XSD 1.0 Part 2 §3.2.6.2 also gives the fewest and the most days in
        // 1 to 13 months, "to compare durations of a small number of months
        // against days".
        let fewest = [28, 59, 89, 120, 150, 181, 212, 242, 273, 303, 334, 365, 393];
        let mut most = [31, 62, 92, 123, 153, 184, 215, 245, 276, 306, 337, 366, 397];
        // But for 9 months: 276 days is their length from a 1 May, which none
        // of the four `dateTime` values is. 9 months from those span 273 to
        // 275 days, so the order of §3.3.6.1 puts `P9M` before `P276D`.
        assert_eq!(duration("P9M").partial_cmp(&duration("P276D")), Some(Ordering::Less));
        most[8] = 275;

        for (months, (fewest, most)) in (1..).zip(fewest.into_iter().zip(most)) {
            let months = Duration::new(months, SignedDuration::ZERO).unwrap();
            assert_eq!(months.partial_cmp(&days(fewest - 1)), Some(Ordering::Greater), "{months}");
            for between in (fewest..=most).map(days) {
                assert_eq!(months.partial_cmp(&between), None, "{months} <=> {between}");
            }
            assert_eq!(months.partial_cmp(&days(most + 1)), Some(Ordering::Less), "{months}");
        }
    }

    #[test]
    fn order_with_sign() {
        let ordered = [
            "-P1Y",
            "-P1M",
            "-P1D",
            "-PT1S",
            "-PT0.000000001S",
            "PT0S",
            "PT0.000000001S",
            "PT1S",
            "P1D",
            "P1M",
            "P1Y",
        ]
        .map(duration);
        for (i, a) in ordered.iter().enumerate() {
            for (j, b) in ordered.iter().enumerate() {
                assert_eq!(a.partial_cmp(b), Some(i.cmp(&j)), "{a} <=> {b}");
            }
        }

        assert_eq!(duration("-P1M").partial_cmp(&duration("-P30D")), None);
        assert_eq!(duration("-P1Y").partial_cmp(&duration("-P364D")), Some(Ordering::Less));
        assert_eq!(duration("-P1Y").partial_cmp(&duration("-P367D")), Some(Ordering::Greater));
        assert_eq!(duration("P1M1D").partial_cmp(&duration("P1M")), Some(Ordering::Greater));
        assert_eq!(duration("-P1M1D").partial_cmp(&duration("-P1M")), Some(Ordering::Less));
        // Equal from `1696-09-01` and `1697-02-01`, later from the 1903 ones.
        assert_eq!(duration("P1Y").partial_cmp(&duration("P11M31D")), None);
    }

    #[test]
    fn order_matches_year_month_duration() {
        let mut rng = Rng(0x2545_f491_4f6c_dd1d);
        let mut months = vec![-239_976, -239_975, -4_800, -13, -12, -1, 0, 1, 12, 13, 4_800, 239_975, 239_976];
        months.extend((0..200).map(|_| rng.signed(239_976) as i32));

        for &a in &months {
            for &b in &months {
                let expected = YearMonthDuration::new(a).unwrap().cmp(&YearMonthDuration::new(b).unwrap());
                let (a, b) = (Duration::new(a, SignedDuration::ZERO).unwrap(), Duration::new(b, SignedDuration::ZERO).unwrap());
                assert_eq!(a.partial_cmp(&b), Some(expected), "{a} <=> {b}");
            }
        }
    }

    #[test]
    fn order_matches_day_time_duration() {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        let limit = 631_107_417_600;
        let mut seconds = vec![
            SignedDuration::new(-limit, -999_999_999),
            SignedDuration::from_secs(-limit),
            SignedDuration::from_secs(-146_097 * 86_400),
            SignedDuration::from_secs(-86_400),
            SignedDuration::from_secs(-1),
            SignedDuration::from_nanos(-1),
            SignedDuration::ZERO,
            SignedDuration::from_nanos(1),
            SignedDuration::from_secs(1),
            SignedDuration::from_secs(86_400),
            SignedDuration::from_secs(146_097 * 86_400),
            SignedDuration::from_secs(limit),
            SignedDuration::new(limit, 999_999_999),
        ];
        seconds.extend((0..200).map(|_| SignedDuration::new(rng.signed(limit), rng.signed(999_999_999) as i32)));

        for &a in &seconds {
            for &b in &seconds {
                let expected = DayTimeDuration::new(a).cmp(&DayTimeDuration::new(b));
                let (a, b) = (Duration::new(0, a).unwrap(), Duration::new(0, b).unwrap());
                assert_eq!(a.partial_cmp(&b), Some(expected), "{a} <=> {b}");
            }
        }
    }

    #[test]
    fn order_extremes() {
        let (max, min) = (duration("P19998Y7304484DT0.999999999S"), duration("-P19998Y7304484DT0.999999999S"));
        assert_eq!((max.months(), max.seconds()), (239_976, SignedDuration::new(631_107_417_600, 999_999_999)));

        // `jiff` cannot add these to the four `dateTime` values.
        let start = civil::date(1903, 3, 1).at(0, 0, 0, 0);
        assert!(start.checked_add(duration("P19998Y").as_span()).is_err());
        assert!(start.checked_add(duration("-P7304484D").as_span()).is_err());

        let values = [
            "-P19998Y7304484DT0.999999999S",
            "-P19998Y7304484D",
            "-P7304484D",
            "-P19998Y",
            "-P7304119D",
            "-P400Y",
            "-P146097D",
            "-P1M",
            "-P30D",
            "PT0S",
            "P30D",
            "P1M",
            "P146097D",
            "P400Y",
            "P7304119D",
            "P19998Y",
            "P7304484D",
            "P19998Y7304484D",
            "P19998Y7304484DT0.999999999S",
        ]
        .map(duration);
        assert_consistent_order(&values);

        for value in &values[1..values.len() - 1] {
            assert_eq!(min.partial_cmp(value), Some(Ordering::Less), "{value}");
            assert_eq!(max.partial_cmp(value), Some(Ordering::Greater), "{value}");
        }

        // 19,998 years have 7,304,119 days from `1696-09-01` and
        // `1697-02-01`, and 7,304,120 from the 1903 values. Back from them,
        // the other way round.
        let years = duration("P19998Y");
        assert_eq!(years.partial_cmp(&days(7_304_118)), Some(Ordering::Greater));
        assert_eq!(years.partial_cmp(&days(7_304_119)), None);
        assert_eq!(years.partial_cmp(&days(7_304_120)), None);
        assert_eq!(years.partial_cmp(&days(7_304_121)), Some(Ordering::Less));
        assert_eq!(years.partial_cmp(&days(7_304_484)), Some(Ordering::Less));

        let years = duration("-P19998Y");
        assert_eq!(years.partial_cmp(&days(-7_304_118)), Some(Ordering::Less));
        assert_eq!(years.partial_cmp(&days(-7_304_119)), None);
        assert_eq!(years.partial_cmp(&days(-7_304_120)), None);
        assert_eq!(years.partial_cmp(&days(-7_304_121)), Some(Ordering::Greater));
        assert_eq!(years.partial_cmp(&days(-7_304_484)), Some(Ordering::Greater));
    }

    #[test]
    fn same_instants_are_not_equal() {
        // Every 400 years of the Gregorian calendar have 146,097 days, so
        // these pairs give the same instant from all four `dateTime` values.
        for (a, b) in [("P400Y", "P146097D"), ("P401Y", "P1Y146097D"), ("-P400Y1M", "-P1M146097D")] {
            let (a, b) = (duration(a), duration(b));
            for start in ORDER_REFERENCES {
                assert_eq!(a.nanoseconds_after(start), b.nanoseconds_after(start), "{a}, {b} from {start}");
            }
            assert_ne!(a, b);
            assert_eq!(a.partial_cmp(&b), None, "{a} <=> {b}");
        }

        let years = duration("P400Y");
        assert_eq!(years.partial_cmp(&duration("P146097DT0.000000001S")), Some(Ordering::Less));
        assert_eq!(years.partial_cmp(&duration("P146096DT23H59M59.999999999S")), Some(Ordering::Greater));
    }

    #[test]
    fn order_matches_jiff() {
        // The four `dateTime` values of XSD 1.1 Part 2 §3.3.6.1. All are in
        // UTC, so their civil date-times order as their instants do.
        let starts =
            ["1696-09-01T00:00:00", "1697-02-01T00:00:00", "1903-03-01T00:00:00", "1903-07-01T00:00:00"].map(|s| s.parse::<civil::DateTime>().unwrap());

        // `jiff` adds the months of a `Span` to the date, then the seconds,
        // as `·dateTimePlusDuration·` does (§E.3.3). Its years end at -9999
        // and 9999, so the durations stay within 4,000 years and 126 billion
        // seconds, about 3,993 years, either way.
        let mut rng = Rng(0xd1b5_4a32_d192_ed03);
        let (mut less, mut greater, mut equal, mut incomparable, mut same_instants) = (0, 0, 0, 0, 0);
        let mut pairs = 0;
        while pairs < 100_000 {
            let a = rng.duration(48_000, 126_000_000_000);
            let b = match rng.below(8) {
                0 | 1 => Some(rng.duration(48_000, 126_000_000_000)),
                2..=5 => rng.near(a),
                6 => Some(a),
                _ => rng.four_centuries_traded(a),
            };
            let Some(b) = b else { continue };
            pairs += 1;

            let orders = starts.map(|start| start.checked_add(a.as_span()).unwrap().cmp(&start.checked_add(b.as_span()).unwrap()));
            let expected = if a == b {
                assert_eq!(orders, [Ordering::Equal; 4], "{a} == {b}");
                equal += 1;
                Some(Ordering::Equal)
            } else if orders.iter().all(|&order| order == orders[0]) {
                match orders[0] {
                    Ordering::Less => less += 1,
                    Ordering::Greater => greater += 1,
                    Ordering::Equal => same_instants += 1,
                }
                (orders[0] != Ordering::Equal).then_some(orders[0])
            } else {
                incomparable += 1;
                None
            };

            assert_eq!(a.partial_cmp(&b), expected, "{a} <=> {b}: {orders:?}");
            assert_eq!(b.partial_cmp(&a), expected.map(Ordering::reverse), "{b} <=> {a}: {orders:?}");
        }

        // Every outcome occurs often enough to be tested.
        for count in [less, greater, equal, incomparable, same_instants] {
            assert!(
                count >= 1_000,
                "{less} less, {greater} greater, {equal} equal, {incomparable} incomparable, {same_instants} same instants"
            );
        }
    }

    #[test]
    fn consistent_order() {
        // Durations close to each other in the order, so that many pairs
        // are incomparable, and pairs with the same instants.
        let mut rng = Rng(0x94d0_49bb_1331_11eb);
        let mut values = vec![duration("PT0S")];
        while values.len() < 300 {
            let last = values[values.len() - 1];
            let next = match rng.below(8) {
                0 => Some(rng.duration(239_976, 631_107_417_600)),
                1 => rng.four_centuries_traded(last),
                2 => Some(last),
                _ => rng.near(last),
            };
            values.extend(next);
        }

        assert_consistent_order(&values);
    }

    #[test]
    fn new() {
        let second = SignedDuration::from_secs(1);
        assert!(Duration::new(1, second).is_some());
        assert!(Duration::new(-1, -second).is_some());
        assert!(Duration::new(-1, SignedDuration::ZERO).is_some());
        assert!(Duration::new(1, -second).is_none());
        assert!(Duration::new(-1, second).is_none());
        assert!(Duration::new(239_977, SignedDuration::ZERO).is_none());

        let duration = Duration::new(-14, -SignedDuration::new(90_061, 5)).unwrap();
        assert_eq!(duration.months(), -14);
        assert_eq!(duration.seconds(), -SignedDuration::new(90_061, 5));
        assert_eq!(duration.to_string(), "-P1Y2M1DT1H1M1.000000005S");
    }
}
