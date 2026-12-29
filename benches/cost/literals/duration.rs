//! Literals of the three datatypes for durations. All of them are canonical.

use crate::{
    draw::Draw,
    literals::{Spelling, number::fraction},
};

/// A number of up to `largest` and its unit in three of five cases, and nothing in the others.
fn element(draw: &mut Draw, largest: u64, unit: char) -> String {
    if draw.chance(60) {
        format!("{}{unit}", draw.number(1, largest))
    } else {
        String::new()
    }
}

/// Years and months, each of them in three of five cases.
fn months(draw: &mut Draw) -> String {
    element(draw, 20, 'Y') + &element(draw, 11, 'M')
}

/// Seconds, with three digits behind the point in three of ten cases.
fn seconds(draw: &mut Draw) -> String {
    let whole = draw.number(1, 59);
    if draw.chance(30) {
        format!("{whole}.{}S", fraction(draw, 3))
    } else {
        format!("{whole}S")
    }
}

/// Days, hours, minutes and seconds, each of them in three of five cases.
fn days_and_time(draw: &mut Draw) -> String {
    let days = element(draw, 30, 'D');
    let clock = element(draw, 23, 'H') + &element(draw, 59, 'M');
    let clock = if draw.chance(60) { clock + &seconds(draw) } else { clock };
    if clock.is_empty() { days } else { format!("{days}T{clock}") }
}

/// The sign, which one in ten has, the `P`, and the elements, or `otherwise` where there are none.
fn assembled(draw: &mut Draw, elements: &str, otherwise: &str) -> String {
    let sign = if draw.chance(10) { "-" } else { "" };
    format!("{sign}P{}", if elements.is_empty() { otherwise } else { elements })
}

/// A `duration`.
pub(crate) fn duration(draw: &mut Draw, _spelling: Spelling) -> String {
    let elements = months(draw) + &days_and_time(draw);
    assembled(draw, &elements, "T30S")
}

/// A `yearMonthDuration`.
pub(crate) fn year_month(draw: &mut Draw, _spelling: Spelling) -> String {
    let elements = months(draw);
    assembled(draw, &elements, "6M")
}

/// A `dayTimeDuration`.
pub(crate) fn day_time(draw: &mut Draw, _spelling: Spelling) -> String {
    let elements = days_and_time(draw);
    assembled(draw, &elements, "T30S")
}
