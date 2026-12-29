//! `floatCanonicalMap` and `doubleCanonicalMap` of XSD 1.1 Part 2 section E.1, in exact arithmetic.
//!
//! The section takes the exact number and rounds it half up to fewer and fewer digits. The result is the shortest one that
//! `floatingPointRound` still takes back to the value. That is so when it lies between the middles to the two neighbours of
//! the value, or on one of the middles and the significand is even.

use crate::natural::Natural;
use std::fmt::Write;

/// The value space of a floating-point type, with the arguments of `floatingPointRound`, and how many digits it needs.
#[derive(Debug)]
pub(crate) struct Format {
    /// The number of bits of a significand, `cWidth`.
    pub(crate) width: u32,
    /// The smallest exponent, `eMin`.
    pub(crate) least_exponent: i32,
    /// The number of significant digits with which every value reads back.
    digits: u32,
}

/// The value space of `xs:float`.
pub(crate) const FLOAT: Format = Format {
    width: 24,
    least_exponent: -149,
    digits: 9,
};

/// The value space of `xs:double`.
pub(crate) const DOUBLE: Format = Format {
    width: 53,
    least_exponent: -1074,
    digits: 17,
};

/// The values with one binary exponent and one decimal exponent, as whole multiples of a common unit.
#[derive(Debug)]
pub(crate) struct Decade<const LIMBS: usize> {
    /// The value space.
    format: &'static Format,
    /// The binary exponent `e` of the values `c` × 2^`e`.
    exponent: i32,
    /// The decimal exponent of the last one of as many digits as the format needs.
    last_place: i32,
    /// 2^`e`.
    step: Natural<LIMBS>,
    /// Half of 2^`e`.
    half: Natural<LIMBS>,
    /// A quarter of 2^`e`, which is half of the distance to the value below a power of two.
    quarter: Natural<LIMBS>,
    /// One in the last place.
    place: Natural<LIMBS>,
    /// The end of the decade, the power of ten after `first`.
    end: Natural<LIMBS>,
    /// How often `place` goes into `step`, with 64 binary digits behind the point and without the rest.
    ratio: u128,
}

impl<const LIMBS: usize> Decade<LIMBS> {
    /// The decade that starts with 10^`first`, for the values with the binary exponent `exponent`.
    fn new(format: &'static Format, exponent: i32, first: i32) -> Self {
        let last_place = first + 1 - format.digits.cast_signed();
        // The unit is this power of two, times the power of five in the last place when that is below 1.
        let unit = exponent.min(last_place) - 2;
        let scaled = |fives: i32, twos: i32| {
            let power = Natural::power_of_two(usize::try_from(twos - unit).unwrap());
            let fives = u32::try_from(fives).unwrap_or(0);
            // 5^27 is the largest power of five below 2^64.
            let power = (0..fives / 27).fold(power, |power, _| power.times(5_u64.pow(27)));
            power.times(5_u64.pow(fives % 27))
        };
        let quarter = scaled(-last_place, exponent - 2);
        let place = scaled(last_place, last_place);
        let step = quarter.times(4);
        let mut rest = step;
        let mut ratio = 0;
        // One value has at most one digit more than the format needs, and so has the step.
        for bit in (0..=10_u64.pow(format.digits + 1).ilog2()).rev() {
            let multiple = place.times(1 << bit);
            if rest >= multiple {
                (rest, ratio) = (rest.minus(&multiple), ratio | 1 << bit);
            }
        }
        for _ in 0..64 {
            (rest, ratio) = (rest.times(2), ratio * 2);
            if rest >= place {
                (rest, ratio) = (rest.minus(&place), ratio + 1);
            }
        }
        Self {
            format,
            exponent,
            last_place,
            step,
            half: quarter.times(2),
            quarter,
            place,
            end: place.times(10_u64.pow(format.digits)),
            ratio,
        }
    }

    /// The decade of `significand` × 2^`exponent`.
    pub(crate) fn of(format: &'static Format, significand: u64, exponent: i32) -> Self {
        // The power of two is at most the value, and below ten times 10^`first`.
        let power = exponent + significand.ilog2().cast_signed();
        let first = (power * 30_103).div_euclid(100_000);
        let decade = Self::new(format, exponent, first);
        if decade.holds(significand) {
            decade
        } else {
            Self::new(format, exponent, first + 1)
        }
    }

    /// Whether the value with this significand is below the end of the decade.
    pub(crate) fn holds(&self, significand: u64) -> bool {
        self.step.times(significand) < self.end
    }

    /// How often one in the last place goes into the value, and what is left.
    fn divided(&self, value: &Natural<LIMBS>, significand: u64) -> (u64, Natural<LIMBS>) {
        // The ratio is too small by less than 2^-64, so the quotient is too small by 1 at most.
        let quotient = u64::try_from((u128::from(significand) * self.ratio) >> 64).unwrap();
        let rest = value.minus(&self.place.times(quotient));
        let (quotient, rest) = if rest < self.place {
            (quotient, rest)
        } else {
            (quotient + 1, rest.minus(&self.place))
        };
        assert!(rest < self.place, "the quotient of {significand} is wrong");
        (quotient, rest)
    }

    /// Writes the canonical representation of a value of the decade in place of `text`.
    pub(crate) fn write(&self, significand: u64, text: &mut String) {
        let digits = self.digits(significand);
        text.clear();
        write!(text, "{digits}").unwrap();
        let exponent = self.last_place + i32::try_from(text.len()).unwrap() - 1;
        text.truncate(text.trim_end_matches('0').len());
        if text.len() == 1 {
            text.push('0');
        }
        text.insert(1, '.');
        write!(text, "E{exponent}").unwrap();
    }

    /// The digits of the canonical representation, with zeros up to the last place.
    fn digits(&self, significand: u64) -> u64 {
        let value = self.step.times(significand);
        let is_power_of_two = significand == 1 << (self.format.width - 1) && self.exponent > self.format.least_exponent;
        let low = value.minus(if is_power_of_two { &self.quarter } else { &self.half });
        let high = value.plus(&self.half);
        let is_even = significand.is_multiple_of(2);
        let (quotient, rest) = self.divided(&value, significand);
        for dropped in (0..=self.format.digits).rev() {
            let one = 10_u64.pow(dropped);
            let rounded = if dropped == 0 {
                quotient + u64::from(rest.times(2) >= self.place)
            } else {
                (quotient + one / 2) / one * one
            };
            let decimal = self.place.times(rounded);
            if low < decimal && decimal < high || is_even && (decimal == low || decimal == high) {
                return rounded;
            }
        }
        panic!("{significand} × 2^{} needs more than {} digits", self.exponent, self.format.digits);
    }
}

/// The canonical representation of `significand` × 2^`exponent`.
fn text<const LIMBS: usize>(format: &'static Format, significand: u64, exponent: i32) -> String {
    let mut text = String::new();
    Decade::<LIMBS>::of(format, significand, exponent).write(significand, &mut text);
    text
}

#[test]
fn values_have_the_texts_that_a_calculation_by_hand_gives() {
    let double = |significand, exponent| text::<13>(&DOUBLE, significand, exponent);
    let float = |significand, exponent| text::<3>(&FLOAT, significand, exponent);
    // 2^-1074 is 4.94...E-324, and 5E-324 lies below 1.5 times that.
    assert_eq!(double(1, -1074), "5.0E-324");
    // The largest value is 1.797693134862315708...E308, and 1.797693134862316E308 reads as infinity.
    assert_eq!(double((1 << 53) - 1, 971), "1.7976931348623157E308");
    // 1 has one digit, and 100 loses its zeros.
    assert_eq!((double(1 << 52, -52), double(100 << 46, -46)), ("1.0E0".to_owned(), "1.0E2".to_owned()));
    // 2^-24 is 5.9604644775390625E-8, in the middle between two numbers of 16 digits, and goes up.
    assert_eq!(double(1 << 52, -76), "5.960464477539063E-8");
    // 2^-44 is 5.684341886080801486968994140625E-14, and the value below it is 6.3E-30 away. The nearest number of 16 digits
    // is 4.9E-30 below it, which is nearer to that other value.
    assert_eq!(double(1 << 52, -96), "5.6843418860808015E-14");
    // 2^-149 is 1.40...E-45. 2097152.25 is in the middle between two numbers of 8 digits.
    assert_eq!((float(1, -149), float(8_388_609, -2)), ("1.0E-45".to_owned(), "2.0971523E6".to_owned()));
    // 2^87 is 154742504910672534362390528, and the value below it is 9.2E18 away. The nearest number of 8 digits is 4.9E18
    // below it.
    assert_eq!(float(1 << 23, 64), "1.54742505E26");
}
