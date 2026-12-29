//! The seven-property model of dates and times, as XSD 1.1 Part 2 sections D.2.1 and E.3 write it.
//!
//! The functions keep the names, the steps and the loops of the Recommendation. Every number is an exact integer, and
//! seconds are counted in nanoseconds. Nothing here uses the crate.

use std::cmp::Ordering;

/// The nanoseconds of a second.
pub(crate) const SECOND: i128 = 1_000_000_000;

/// A `date/timeSevenPropertyModel`, or the arguments of `newDateTime`. `None` is the value absent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SevenProperties {
    pub(crate) year: Option<i128>,
    pub(crate) month: Option<i128>,
    pub(crate) day: Option<i128>,
    pub(crate) hour: Option<i128>,
    pub(crate) minute: Option<i128>,
    /// The second in nanoseconds.
    pub(crate) second: Option<i128>,
    /// The minutes east of UTC.
    pub(crate) timezone_offset: Option<i128>,
}

/// `normalizeMonth` (section E.3.1).
fn normalize_month(yr: &mut i128, mo: &mut i128) {
    *yr += (*mo - 1).div_euclid(12);
    *mo = (*mo - 1).rem_euclid(12) + 1;
}

/// `normalizeDay` (section E.3.1).
fn normalize_day(yr: &mut i128, mo: &mut i128, da: &mut i128) {
    normalize_month(yr, mo);
    while *da < 1 || *da > days_in_month(Some(*yr), *mo) {
        if *da > days_in_month(Some(*yr), *mo) {
            *da -= days_in_month(Some(*yr), *mo);
            *mo += 1;
            normalize_month(yr, mo);
        }
        if *da < 1 {
            *mo -= 1;
            normalize_month(yr, mo);
            *da += days_in_month(Some(*yr), *mo);
        }
    }
}

/// `normalizeMinute` (section E.3.1).
fn normalize_minute(yr: &mut i128, mo: &mut i128, da: &mut i128, hr: &mut i128, mi: &mut i128) {
    *hr += mi.div_euclid(60);
    *mi = mi.rem_euclid(60);
    *da += hr.div_euclid(24);
    *hr = hr.rem_euclid(24);
    normalize_day(yr, mo, da);
}

/// `normalizeSecond` (section E.3.1).
fn normalize_second(yr: &mut i128, mo: &mut i128, da: &mut i128, hr: &mut i128, mi: &mut i128, se: &mut i128) {
    *mi += se.div_euclid(60 * SECOND);
    *se = se.rem_euclid(60 * SECOND);
    normalize_minute(yr, mo, da, hr, mi);
}

/// `daysInMonth` (section E.3.2).
pub(crate) fn days_in_month(y: Option<i128>, m: i128) -> i128 {
    let is_leap = y.is_some_and(|y| y % 400 == 0 || y % 4 == 0 && y % 100 != 0);
    match m {
        2 if is_leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl SevenProperties {
    /// `newDateTime` (section E.3.2) of these arguments.
    ///
    /// An absent year is 1972 while the numbers are normalized, and not 1 as in the Recommendation. 1 is no leap year, so
    /// `--02-29` would become `--03-01`, although section 3.3.12.1 has it as a value.
    pub(crate) fn new_date_time(self) -> SevenProperties {
        let (mut yr, mut mo, mut da) = (self.year.unwrap_or(1972), self.month.unwrap_or(1), self.day.unwrap_or(1));
        let (mut hr, mut mi, mut se) = (self.hour.unwrap_or(0), self.minute.unwrap_or(0), self.second.unwrap_or(0));
        normalize_second(&mut yr, &mut mo, &mut da, &mut hr, &mut mi, &mut se);
        SevenProperties {
            year: self.year.and(Some(yr)),
            month: self.month.and(Some(mo)),
            day: self.day.and(Some(da)),
            hour: self.hour.and(Some(hr)),
            minute: self.minute.and(Some(mi)),
            second: self.second.and(Some(se)),
            timezone_offset: self.timezone_offset,
        }
    }

    /// `dateTimePlusDuration` (section E.3.3) for a duration of these months and nanoseconds, with the steps that the section
    /// adds for a value without some of the properties.
    pub(crate) fn plus_duration(self, months: i128, nanoseconds: i128) -> SevenProperties {
        let (mut yr, mut mo, mut da) = (self.year.unwrap_or(1), self.month.unwrap_or(1), self.day.unwrap_or(1));
        let (mut hr, mut mi, mut se) = (self.hour.unwrap_or(0), self.minute.unwrap_or(0), self.second.unwrap_or(0));
        mo += months;
        normalize_month(&mut yr, &mut mo);
        da = da.min(days_in_month(Some(yr), mo));
        se += nanoseconds;
        normalize_second(&mut yr, &mut mo, &mut da, &mut hr, &mut mi, &mut se);
        SevenProperties {
            year: self.year.and(Some(yr)),
            month: self.month.and(Some(mo)),
            day: self.day.and(Some(da)),
            hour: self.hour.and(Some(hr)),
            minute: self.minute.and(Some(mi)),
            second: self.second.and(Some(se)),
            timezone_offset: self.timezone_offset,
        }
    }

    /// `timeOnTimeline` (section E.3.4), in nanoseconds.
    pub(crate) fn time_on_timeline(self) -> i128 {
        let yr = self.year.map_or(1971, |year| year - 1);
        let mo = self.month.unwrap_or(12);
        let da = self.day.unwrap_or_else(|| days_in_month(Some(yr + 1), mo)) - 1;
        let (hr, mi, se) = (self.hour.unwrap_or(0), self.minute.unwrap_or(0), self.second.unwrap_or(0));
        let mi = mi - self.timezone_offset.unwrap_or(0);
        let mut on_timeline = 31_536_000 * yr;
        on_timeline += 86_400 * (yr.div_euclid(400) - yr.div_euclid(100) + yr.div_euclid(4));
        on_timeline += 86_400 * (1..mo).map(|m| days_in_month(Some(yr + 1), m)).sum::<i128>();
        on_timeline += 86_400 * da;
        on_timeline += 3600 * hr + 60 * mi;
        on_timeline * SECOND + se
    }

    /// The order of two values of one datatype (section D.2.1). `None` for incomparable values.
    pub(crate) fn order(self, other: SevenProperties) -> Option<Ordering> {
        let order = |a: SevenProperties, b: SevenProperties| a.time_on_timeline().cmp(&b.time_on_timeline());
        let imputed = |value: SevenProperties, minutes| SevenProperties {
            timezone_offset: Some(minutes),
            ..value
        };
        let (first, last) = match (self.timezone_offset, other.timezone_offset) {
            (Some(_), Some(_)) | (None, None) => return Some(order(self, other)),
            (None, Some(_)) => (order(imputed(self, 840), other), order(imputed(self, -840), other)),
            (Some(_), None) => (order(self, imputed(other, 840)), order(self, imputed(other, -840))),
        };
        (first == last && first.is_ne()).then_some(first)
    }

    /// The canonical representation, which joins the fragments of section E.3.6 as the canonical mappings do. An absent year
    /// and an absent month before a day leave their hyphens.
    pub(crate) fn canonical(self) -> String {
        let two_digits = |number: i128| format!("{number:02}");
        let date = match (self.year.map(year_canonical_fragment), self.month.map(two_digits), self.day.map(two_digits)) {
            (Some(year), Some(month), Some(day)) => format!("{year}-{month}-{day}"),
            (Some(year), Some(month), None) => format!("{year}-{month}"),
            (Some(year), None, None) => year,
            (None, Some(month), Some(day)) => format!("--{month}-{day}"),
            (None, None, Some(day)) => format!("---{day}"),
            (None, Some(month), None) => format!("--{month}"),
            (None, None, None) => String::new(),
            (Some(_), None, Some(_)) => panic!("no datatype has a year and a day without a month"),
        };
        let time = match (self.hour, self.minute, self.second) {
            (Some(hour), Some(minute), Some(second)) => format!("{hour:02}:{minute:02}:{}", second_canonical_fragment(second)),
            _absent => String::new(),
        };
        let separator = if date.is_empty() || time.is_empty() { "" } else { "T" };
        let offset = self.timezone_offset.map(timezone_canonical_fragment).unwrap_or_default();
        format!("{date}{separator}{time}{offset}")
    }
}

/// `yearCanonicalFragmentMap` (section E.3.6).
fn year_canonical_fragment(y: i128) -> String {
    if y.abs() > 9999 {
        y.to_string()
    } else {
        format!("{}{:04}", if y < 0 { "-" } else { "" }, y.abs())
    }
}

/// `secondCanonicalFragmentMap` (section E.3.6).
fn second_canonical_fragment(s: i128) -> String {
    let text = format!("{:02}.{:09}", s / SECOND, s % SECOND);
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// `timezoneCanonicalFragmentMap` (section E.3.6).
fn timezone_canonical_fragment(t: i128) -> String {
    match t.cmp(&0) {
        Ordering::Equal => "Z".to_owned(),
        Ordering::Less => format!("-{:02}:{:02}", -t / 60, -t % 60),
        Ordering::Greater => format!("+{:02}:{:02}", t / 60, t % 60),
    }
}
