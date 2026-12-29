//! Literals of `boolean` and of the numbers.

use crate::{draw::Draw, literals::Spelling};

/// The digits.
const DIGITS: &str = "0123456789";

/// The digits without zero.
const NOT_ZERO: &str = "123456789";

/// `count` digits, the first one not zero.
pub(crate) fn digits(draw: &mut Draw, count: u64) -> String {
    draw.text(NOT_ZERO, 1) + &draw.text(DIGITS, count - 1)
}

/// `count` digits, the last one not zero.
pub(crate) fn fraction(draw: &mut Draw, count: u64) -> String {
    draw.text(DIGITS, count - 1) + &draw.text(NOT_ZERO, 1)
}

/// One of the four literals of `boolean`. Half of those that are sent are digits.
pub(crate) fn boolean(draw: &mut Draw, spelling: Spelling) -> String {
    let literals = if spelling.differs(draw, 50) { ["0", "1"] } else { ["false", "true"] };
    draw.pick(&literals).to_owned()
}

/// An integer with this sign and these digits. One in 20 that are sent has a plus sign or a zero in front.
fn integer_of(draw: &mut Draw, spelling: Spelling, sign: &str, magnitude: &str) -> String {
    if !spelling.differs(draw, 5) {
        format!("{sign}{magnitude}")
    } else if sign.is_empty() && draw.chance(50) {
        format!("+{magnitude}")
    } else {
        format!("{sign}0{magnitude}")
    }
}

/// A minus sign in one of five cases.
fn sign(draw: &mut Draw) -> &'static str {
    if draw.chance(20) { "-" } else { "" }
}

/// 1 to 9 digits.
fn magnitude(draw: &mut Draw) -> String {
    let count = draw.number(1, 9);
    digits(draw, count)
}

/// An integer of 1 to 9 digits, negative in one of five cases.
pub(crate) fn integer(draw: &mut Draw, spelling: Spelling) -> String {
    let (sign, magnitude) = (sign(draw), magnitude(draw));
    integer_of(draw, spelling, sign, &magnitude)
}

/// A positive integer of 1 to 9 digits.
pub(crate) fn positive(draw: &mut Draw, spelling: Spelling) -> String {
    let magnitude = magnitude(draw);
    integer_of(draw, spelling, "", &magnitude)
}

/// A negative integer of 1 to 9 digits.
pub(crate) fn negative(draw: &mut Draw, spelling: Spelling) -> String {
    let magnitude = magnitude(draw);
    integer_of(draw, spelling, "-", &magnitude)
}

/// The digits of a number from 1 to `largest`, with every count of digits equally likely.
fn up_to(draw: &mut Draw, largest: u64) -> String {
    let longest = u64::from(largest.ilog10()) + 1;
    let low = (1..draw.number(1, longest)).fold(1, |power: u64, _| power * 10);
    draw.number(low, largest.min(low.saturating_mul(10) - 1)).to_string()
}

/// A number of a signed type whose largest one is `LARGEST`, negative in one of five cases.
pub(crate) fn signed<const LARGEST: u64>(draw: &mut Draw, spelling: Spelling) -> String {
    let (sign, magnitude) = (sign(draw), up_to(draw, LARGEST));
    integer_of(draw, spelling, sign, &magnitude)
}

/// A number of an unsigned type whose largest one is `LARGEST`.
pub(crate) fn unsigned<const LARGEST: u64>(draw: &mut Draw, spelling: Spelling) -> String {
    let magnitude = up_to(draw, LARGEST);
    integer_of(draw, spelling, "", &magnitude)
}

/// Up to six digits before the point and up to four behind it. One in five that are sent ends in a zero too many.
pub(crate) fn decimal(draw: &mut Draw, spelling: Spelling) -> String {
    let (whole, places) = (draw.number(1, 6), draw.number(0, 4));
    let whole = if places > 0 && draw.chance(10) {
        String::from("0")
    } else {
        digits(draw, whole)
    };
    let sign = sign(draw);
    let another = spelling.differs(draw, 20);
    match (places, another) {
        (0, false) => format!("{sign}{whole}"),
        (0, true) => format!("{sign}{whole}.0"),
        (places, false) => format!("{sign}{whole}.{}", fraction(draw, places)),
        (places, true) => format!("{sign}{whole}.{}0", fraction(draw, places)),
    }
}

/// A finite number of 2 to 6 digits between 0.0001 and 99,999, as a program prints it.
///
/// The canonical text has an exponent, such as `1.25E2`. One in five that are sent has one too, and the others are
/// written as `125`. One in 100 is an infinity or NaN.
pub(crate) fn floating(draw: &mut Draw, spelling: Spelling) -> String {
    if spelling.differs(draw, 1) {
        return draw.pick(&["INF", "-INF", "NaN"]).to_owned();
    }
    let sign = sign(draw);
    let count = draw.number(1, 5);
    let (first, rest) = (draw.text(NOT_ZERO, 1), fraction(draw, count));
    let exponent = draw.number(0, 8);
    if !spelling.differs(draw, 80) {
        return match exponent.checked_sub(4) {
            Some(power) => format!("{sign}{first}.{rest}E{power}"),
            None => format!("{sign}{first}.{rest}E-{}", 4 - exponent),
        };
    }
    match exponent.checked_sub(4) {
        Some(0) => format!("{sign}{first}.{rest}"),
        Some(power) => {
            let whole = rest.chars().chain(['0'; 4]).zip(1..=power).map(|(digit, _)| digit).collect::<String>();
            match rest.strip_prefix(&whole).unwrap_or_default() {
                "" => format!("{sign}{first}{whole}"),
                places => format!("{sign}{first}{whole}.{places}"),
            }
        }
        None => format!("{sign}0.{}{first}{rest}", (exponent..3).map(|_| '0').collect::<String>()),
    }
}
