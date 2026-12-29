//! What reading and writing ask of `f32` and of `f64`.

use core::{
    fmt::{Display, UpperExp},
    num::FpCategory,
    ops::{Div, Mul, Neg},
    str::FromStr,
};

/// A floating-point type of IEEE 754.
pub(super) trait Binary:
    Copy + Display + Div<Output = Self> + FromStr + Mul<Output = Self> + Neg<Output = Self> + PartialOrd + UpperExp + 'static
{
    /// The powers of ten that are values of the type, from 10^0 on.
    const POWERS_OF_TEN: &'static [Self];

    /// The largest number of significant digits for which no two decimals read as the same value.
    const FEW_DIGITS: usize;

    /// The power of two from which on the values are the integers, up to the next power of two. The low bits of a value there
    /// count the integers.
    const INTEGERS: Self;

    /// Whether the result of one operation on two values is rounded once. The x87 rounds it to 64 bits first.
    const ROUNDS_ONCE: bool = !cfg!(all(target_arch = "x86", not(target_feature = "sse2")));

    /// The number of bits of the significand, with the highest one that a normal value does not hold.
    const SIGNIFICAND_BITS: u32;

    /// The normal value of 2^`exponent` times a number from 1 to 2, which `significand` is without its point. `None` for an
    /// exponent that no normal value has.
    ///
    /// The significand has [`SIGNIFICAND_BITS`](Binary::SIGNIFICAND_BITS) bits. It can also be the next power of two, which is
    /// what a number just below 2 is rounded to.
    fn normal(significand: u64, exponent: i32) -> Option<Self>;

    /// The value that is the integer. `None` above the first integers, of which every one is a value.
    fn from_integer(integer: u64) -> Option<Self>;

    /// The integer nearest to a value that is not negative. It is another number for a value above the integers of which
    /// every one is a value.
    fn nearest_integer(self) -> u64;

    /// The kind of the value.
    fn classify(self) -> FpCategory;

    /// Whether the value has the sign `-`, which a zero can have too.
    fn is_sign_negative(self) -> bool;

    /// The value without its sign.
    fn abs(self) -> Self;

    /// The integers `m` and `e` of the absolute value `m` * 2^`e`, when the next values on both sides are as far away as `e` says.
    ///
    /// `None` for a power of two, below which the values are closer, and for zero and every value that is not a number or not
    /// finite.
    fn regular_parts(self) -> Option<(u64, i32)>;

    /// The number `n` / 10^`p` that a value above zero is, as `n` and `p`, with the fewest places. `None` for an integer and
    /// for a value whose `n` does not fit.
    fn exact_decimal(self) -> Option<(u64, u32)>;

    /// Whether the value is a power of two whose canonical representation has one digit more than the shortest text that
    /// reads as the value.
    ///
    /// The value below a power of two is nearer to it than the one above. So the shortest text can lie above the power, while
    /// the nearest text of the same length lies below it and reads as another value. The Recommendation takes the nearest
    /// text of each length alone, and then needs another digit.
    fn needs_another_digit(self) -> bool;
}

/// Writes what the two types do alike, for each type, the type of its bits, its powers of ten, and the exponents of the powers
/// of two that need another digit, as the bits of a value hold them.
macro_rules! binary {
    ($($number:ident, $bits:ident, $powers:expr, $longer:expr;)*) => {
        $(
            impl Binary for $number {
                const POWERS_OF_TEN: &'static [$number] = &$powers;
                const FEW_DIGITS: usize = $number::DIGITS as usize;
                const INTEGERS: $number = 1.0 / $number::EPSILON;

                const SIGNIFICAND_BITS: u32 = $number::MANTISSA_DIGITS;

                #[inline]
                fn normal(significand: u64, exponent: i32) -> Option<$number> {
                    const NORMAL_EXPONENTS: $bits = $number::MAX_EXP.abs_diff($number::MIN_EXP) as $bits + 1;
                    let above_the_smallest = $bits::try_from(exponent - ($number::MIN_EXP - 1)).ok()?;
                    if above_the_smallest >= NORMAL_EXPONENTS {
                        return None;
                    }
                    // The highest bit of the significand adds one to the exponent, which is 1 for the smallest normal value.
                    let bits = (above_the_smallest << ($number::MANTISSA_DIGITS - 1)) + $bits::try_from(significand).ok()?;
                    Some($number::from_bits(bits))
                }

                #[inline]
                fn from_integer(integer: u64) -> Option<$number> {
                    const FIRST: $bits = 1 << ($number::MANTISSA_DIGITS - 1);
                    let integer = $bits::try_from(integer).ok()?;
                    let first = Self::INTEGERS.to_bits();
                    match integer.checked_sub(FIRST) {
                        None => Some($number::from_bits(first + integer) - Self::INTEGERS),
                        // From here to the next power of two the bits count the integers.
                        Some(rest) if rest <= FIRST => Some($number::from_bits(first + rest)),
                        Some(_) => None,
                    }
                }

                #[inline]
                fn nearest_integer(self) -> u64 {
                    ((self + Self::INTEGERS).to_bits() - Self::INTEGERS.to_bits()).into()
                }

                fn classify(self) -> FpCategory {
                    self.classify()
                }

                fn is_sign_negative(self) -> bool {
                    self.is_sign_negative()
                }

                fn abs(self) -> $number {
                    self.abs()
                }

                #[inline]
                fn regular_parts(self) -> Option<(u64, i32)> {
                    const FRACTION: u32 = $number::MANTISSA_DIGITS - 1;
                    // The exponent of a value whose bits hold the smallest exponent.
                    const SMALLEST: i32 = $number::MIN_EXP - $number::MANTISSA_DIGITS.cast_signed();
                    let bits = self.to_bits();
                    let fraction = bits % (1 << FRACTION);
                    let exponent = (bits >> FRACTION) % (1 << ($bits::BITS - 1 - FRACTION));
                    // A subnormal value has the exponent of the smallest normal ones and lacks their highest bit.
                    let (significand, exponent) = match exponent {
                        0 => (fraction, SMALLEST),
                        _ => (fraction + (1 << FRACTION), SMALLEST + i32::try_from(exponent).ok()? - 1),
                    };
                    let is_finite = exponent <= $number::MAX_EXP - $number::MANTISSA_DIGITS.cast_signed();
                    (fraction != 0 && is_finite).then_some((significand.into(), exponent))
                }

                fn exact_decimal(self) -> Option<(u64, u32)> {
                    const FRACTION: u32 = $number::MANTISSA_DIGITS - 1;
                    // One is this power of two in the unit of the last bit, plus the bias of the exponent.
                    const ONE: u32 = FRACTION + $number::MAX_EXP.unsigned_abs() - 1;
                    let bits = self.to_bits();
                    let significand = u64::from(bits % (1 << FRACTION) + (1 << FRACTION));
                    let twos = significand.trailing_zeros();
                    // The value is an odd number over 2^`places`. That has too many places in a subnormal value, and 5^27 is the
                    // last power of five that fits.
                    let places = ONE.checked_sub(u32::try_from(bits >> FRACTION).ok()? + twos)?;
                    let places = Some(places).filter(|places| (1..=27).contains(places))?;
                    let digits = (significand >> twos).checked_mul(5_u64.pow(places))?;
                    Some((digits, places))
                }

                fn needs_another_digit(self) -> bool {
                    const FRACTION: u32 = $number::MANTISSA_DIGITS - 1;
                    let bits = self.to_bits();
                    bits.trailing_zeros() >= FRACTION && $longer.contains(&(bits >> FRACTION))
                }
            }
        )*
    };
}

binary! {
    f32, u32, [1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10], [31, 214, 217];
    f64, u64, [
        1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
    ], [
        6, 16, 66, 102, 215, 232, 235, 245, 318, 328, 361, 371, 474, 514, 527, 534, 640, 657, 727, 883, 926, 946, 979, 1112, 1145,
        1155, 1195, 1205, 1298, 1328, 1368, 1401, 1421, 1428, 1504, 1557, 1567, 1577, 1597, 1617, 1733, 1826, 1886, 1919, 1999,
    ];
}
