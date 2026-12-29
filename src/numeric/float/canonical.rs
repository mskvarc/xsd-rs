//! The canonical representation of a value (`floatCanonicalMap` and `doubleCanonicalMap` of XSD 1.1 Part 2 section E.1).

use crate::{
    canonical_text::{AsciiText, write_number},
    kernel::scientific_text::Scientific,
    numeric::float::{
        binary::Binary,
        shortest::{Shortest, shortest},
    },
};
use core::{
    fmt::{self, Write},
    num::FpCategory,
};

/// Whether a text is surely the canonical representation of a value of a floating-point type with so many decimal `digits` and
/// with this largest power of ten.
///
/// No two decimals of so few digits read as one value while the value is neither subnormal nor infinite, so the digits of the
/// text are those of the canonical representation. The answer is `false` for more digits and beside the ends of the range,
/// where only the value tells.
#[inline]
pub(super) fn is_canonical(text: &str, digits: u32, largest_power: i32) -> bool {
    let unsigned = text.strip_prefix('-').unwrap_or(text).as_bytes();
    let [whole @ b'0'..=b'9', b'.', behind_point @ ..] = unsigned else {
        return matches!(text, "INF" | "-INF" | "NaN");
    };
    let digits = digits as usize;
    let length = behind_point.iter().take(digits).take_while(|byte| byte.is_ascii_digit()).count();
    let Some((fraction, [b'E', exponent @ ..])) = behind_point.split_at_checked(length) else {
        return false;
    };
    let (has_sign, power) = match exponent {
        [b'-', power @ ..] => (true, power),
        power => (false, power),
    };
    let power = match power {
        [b'0'] if !has_sign => 0,
        // Three digits are enough for every power of ten.
        [b'1'..=b'9', others @ ..] if others.len() < 3 && others.iter().all(u8::is_ascii_digit) => {
            power.iter().fold(0, |number, digit| 10 * number + u32::from(digit - b'0'))
        }
        [..] => return false,
    };
    let has_canonical_digits = match (whole, fraction) {
        // Zero alone starts with a zero.
        (b'0', fraction) => fraction == b"0" && power == 0,
        (_, [_]) => true,
        (_, []) => false,
        (_, [.., last]) => *last != b'0' && fraction.len() < digits,
    };
    has_canonical_digits && power < largest_power.unsigned_abs()
}

/// The most characters of a value without its sign, which are 17 digits, a point, an `E` and an exponent such as `-324`.
const LONGEST: usize = 23;

/// Writes the canonical representation. A width and a fill apply, as for the numbers of Rust.
#[inline]
pub(super) fn write<F: Binary>(number: F, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match scientific(number) {
        Some(digits) => write_number(f, digits.text().as_str()),
        None => write_any(number, f),
    }
}

/// The shortest digits of a value that one product finds. `None` says nothing about the value.
#[inline]
pub(super) fn scientific<F: Binary>(number: F) -> Option<Scientific> {
    let (significand, exponent) = number.regular_parts()?;
    let Shortest { digits, last_digit, exponent } = shortest(significand, exponent)?;
    Some(Scientific {
        is_negative: number.is_sign_negative(),
        digits,
        last_digit,
        exponent,
    })
}

/// Writes the canonical representation of a value of any kind.
#[inline(never)]
fn write_any<F: Binary>(number: F, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let is_plus = !number.is_sign_negative();
    match number.classify() {
        // Rust writes the same text, and never a sign.
        FpCategory::Nan => fmt::Display::fmt(&number, f),
        FpCategory::Infinite => f.pad_integral(is_plus, "", "INF"),
        FpCategory::Zero => f.pad_integral(is_plus, "", "0.0E0"),
        FpCategory::Subnormal | FpCategory::Normal => {
            let magnitude = number.abs();
            let text = match ScaledDigits::of(magnitude) {
                Some(decimal) => Text::of_digits(&decimal)?,
                None => Text::of(magnitude)?,
            };
            f.pad_integral(is_plus, "", text.as_str()?)
        }
    }
}

/// The number `digits` / 10^`places`, which is above zero and has at most as many digits as the text of a value.
struct ScaledDigits {
    /// The digits as one number, which can end in zeros.
    digits: u64,
    /// The number of digits after the point.
    places: u32,
}

impl ScaledDigits {
    /// The decimal that reads as the value, for a value that is neither large nor small.
    ///
    /// It has at most [`FEW_DIGITS`](Binary::FEW_DIGITS), and two such decimals never read as the same value. So this one is
    /// the shortest text of the value, and of all texts of its length it is the nearest to the value.
    fn of<F: Binary>(magnitude: F) -> Option<ScaledDigits> {
        let digits_before_the_point = F::POWERS_OF_TEN.partition_point(|power| *power <= magnitude);
        let places = F::FEW_DIGITS.checked_sub(digits_before_the_point)?;
        let power = F::POWERS_OF_TEN.get(places).copied()?;
        let digits = (magnitude * power).nearest_integer();
        // A quotient of two values is rounded as the text would be.
        let is_the_value = F::ROUNDS_ONCE && F::from_integer(digits)? / power == magnitude;
        let places = u32::try_from(places).ok().filter(|_| is_the_value)?;
        Some(ScaledDigits { digits, places })
    }

    /// A value rounded up to one digit less than it has, for one that then lies in the middle between two numbers. With it
    /// comes the number of digits that are left. `None` for every other value.
    fn above_the_middle<F: Binary>(magnitude: F) -> Option<(ScaledDigits, u32)> {
        // The digits are an odd multiple of 5, so they end in a 5.
        let (digits, places) = magnitude.exact_decimal()?;
        // Nothing is left of 0.5, whose only digit is the 5.
        let left = digits.checked_ilog10().filter(|left| *left > 0)?;
        let above = ScaledDigits {
            digits: digits / 10 + 1,
            places: places - 1,
        };
        Some((above, left))
    }
}

/// The canonical representation of a value above zero, for which there is always room.
type Text = AsciiText<LONGEST>;

impl Text {
    /// The text of a decimal.
    fn of_digits(decimal: &ScaledDigits) -> Result<Text, fmt::Error> {
        let (mut digits, mut zeros) = (decimal.digits, 0);
        for (power, count) in [(100_000_000, 8), (10_000, 4), (100, 2), (10, 1)] {
            if digits.is_multiple_of(power) {
                digits /= power;
                zeros += count;
            }
        }
        let after_the_first = digits.checked_ilog10().ok_or(fmt::Error)?;
        let mut text = Text {
            length: 2 + after_the_first.max(1) as usize,
            ..Text::EMPTY
        };
        let [first, point, others @ ..] = &mut text.characters;
        for place in others.iter_mut().take(after_the_first as usize).rev() {
            *place = b'0' + (digits % 10) as u8;
            digits /= 10;
        }
        (*first, *point) = (b'0' + (digits % 10) as u8, b'.');
        let power_of_the_first = after_the_first + zeros;
        text.push(b"E");
        if power_of_the_first < decimal.places {
            text.push(b"-");
        }
        // The decimal has at most 26 places and at most 17 digits.
        let exponent = power_of_the_first.abs_diff(decimal.places);
        if exponent >= 10 {
            text.push(&[b'0' + (exponent / 10 % 10) as u8]);
        }
        text.push(&[b'0' + (exponent % 10) as u8]);
        Ok(text)
    }

    /// The text of any value above zero.
    fn of<F: Binary>(magnitude: F) -> Result<Text, fmt::Error> {
        Text::of_shortest(Text::written(format_args!("{magnitude:E}"))?, magnitude)
    }

    /// The text of a value above zero, for which `text` is the shortest one that Rust writes.
    fn of_shortest<F: Binary>(mut text: Text, magnitude: F) -> Result<Text, fmt::Error> {
        if magnitude.needs_another_digit() {
            // `1.5E3` has three characters before its exponent and one digit behind its point, which become two.
            let places = text.as_str()?.find('E').ok_or(fmt::Error)?.saturating_sub(1);
            text = Text::written(format_args!("{magnitude:.places$E}"))?;
        } else if let Some((above, digits)) = ScaledDigits::above_the_middle(magnitude)
            // The `E` stands behind the digits and the point.
            && text.characters.get(digits as usize + 1) == Some(&b'E')
        {
            // The Recommendation rounds a middle up, and Rust does not promise which of the two numbers it writes.
            return Text::of_digits(&above);
        }
        // Rust writes no point behind a digit that stands alone.
        if let [digit, b'E', ..] = text.characters {
            let exponent = text.as_str()?.trim_start_matches(char::from(digit));
            text = Text::written(format_args!("{}.0{exponent}", char::from(digit)))?;
        }
        Ok(text)
    }

    /// The text that the arguments write.
    fn written(arguments: fmt::Arguments<'_>) -> Result<Text, fmt::Error> {
        let mut text = Text::EMPTY;
        text.write_fmt(arguments)?;
        Ok(text)
    }
}

#[cfg(test)]
mod tests {
    use crate::numeric::float::{
        binary::Binary,
        canonical::{ScaledDigits, Text},
    };

    /// The digits, the places and the number of the digits that are left when a middle is rounded up.
    fn above<F: Binary>(magnitude: F) -> Option<(u64, u32, u32)> {
        ScaledDigits::above_the_middle(magnitude).map(|(above, digits)| (above.digits, above.places, digits))
    }

    #[test]
    fn a_value_that_ends_in_a_5_is_rounded_up_by_the_crate() {
        // 2^-24 is 5.9604644775390625E-8.
        assert_eq!(above(2_f64.powi(-24)), Some((5_960_464_477_539_063, 23, 16)));
        // The next ones are 1125899906842624.25 and 2097152.25.
        assert_eq!(above(4_503_599_627_370_497.0 / 4.0), Some((11_258_999_068_426_243, 1, 17)));
        assert_eq!(above(8_388_609.0_f32 / 4.0), Some((20_971_523, 1, 8)));
        assert_eq!((above(0.5_f64), above(0.5_f32)), (None, None));
        // The digits of 2^-28 do not fit 64 bits, and an integer has none after its point.
        assert_eq!((above(2_f64.powi(-28)), above(1.0), above(3e30)), (None, None, None));
        assert_eq!((above(f64::from_bits(1)), above(f32::from_bits(1))), (None, None));
    }

    #[test]
    fn a_middle_goes_up_whichever_text_the_standard_library_writes() {
        assert_goes_up(2_f64.powi(-24), ["5.960464477539062E-8", "5.960464477539063E-8"]);
        assert_goes_up(4_503_599_627_370_497.0 / 4.0, ["1.1258999068426242E15", "1.1258999068426243E15"]);
        assert_goes_up(8_388_609.0_f32 / 4.0, ["2.0971522E6", "2.0971523E6"]);
    }

    /// Asserts that a value has the second text, whichever of the two is given as its shortest one.
    fn assert_goes_up<F: Binary>(magnitude: F, texts: [&str; 2]) {
        for shortest in texts {
            let text = Text::of_shortest(Text::written(format_args!("{shortest}")).unwrap(), magnitude).unwrap();
            assert_eq!(text.as_str(), Ok(texts[1]), "from {shortest}");
        }
    }

    /// Most of these values are written without the standard library, except where an operation is rounded twice.
    #[test]
    fn the_text_of_the_standard_library_becomes_that_of_the_exact_digits() {
        for eighths in 1..80_000_u32 {
            let exact = ScaledDigits {
                digits: u64::from(eighths) * 125,
                places: 3,
            };
            let expected = Text::of_digits(&exact).unwrap();
            assert_eq!(Text::of(f64::from(eighths) / 8.0).unwrap().as_str(), expected.as_str());
            assert_eq!(Text::of(f32::from_integer(eighths.into()).unwrap() / 8.0).unwrap().as_str(), expected.as_str());
        }
    }
}
