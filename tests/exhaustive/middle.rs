//! The middles between two neighbouring values of a floating-point type, written with all their digits.

use crate::natural::Natural;

/// The middles between the values `c` × 2^`e` and (`c` + 1) × 2^`e` for one `e`.
///
/// A middle is (2`c` + 1) × 2^(`e` − 1). Below 1 that is (2`c` + 1) × 5^(1 − `e`) in units of 10^(`e` − 1).
#[derive(Debug)]
pub(crate) struct Middles<const LIMBS: usize> {
    /// The power of two or of five by which the odd number is multiplied.
    factor: Natural<LIMBS>,
    /// The decimal exponent of the unit.
    exponent: i32,
}

impl<const LIMBS: usize> Middles<LIMBS> {
    /// The middles between the values whose binary exponent is `exponent`.
    pub(crate) fn new(exponent: i32) -> Self {
        let half = exponent - 1;
        let one = Natural::power_of_two(0);
        match usize::try_from(half) {
            Ok(half) => Self {
                factor: Natural::power_of_two(half),
                exponent: 0,
            },
            Err(_) => Self {
                factor: (0..half.unsigned_abs()).fold(one, |power, _| power.times(5)),
                exponent: half,
            },
        }
    }

    /// The literal of a number a little below the middle above the value with this significand, that of the middle, and that of
    /// a number a little above it.
    pub(crate) fn literals(&self, significand: u64) -> [String; 3] {
        let middle = self.factor.times(2 * significand + 1);
        let (digits, exponent) = (middle.digits(), self.exponent);
        let before = middle.minus(&Natural::power_of_two(0)).digits();
        [
            format!("{before}9E{}", exponent - 1),
            format!("{digits}E{exponent}"),
            format!("{digits}1E{}", exponent - 1),
        ]
    }
}

#[test]
fn a_middle_has_the_digits_that_a_calculation_by_hand_gives() {
    // The integers from 2^24 on that are floats are even, and the odd ones are the middles.
    assert_eq!(Middles::<6>::new(1).literals(8_388_608), ["167772169E-1", "16777217E0", "167772171E-1"]);
    // Between 1 and the next float lies 1 + 2^-24.
    let middle = "1000000059604644775390625";
    assert_eq!(Middles::<6>::new(-23).literals(8_388_608)[1], format!("{middle}E-24"));
    // Half of 2^-2.
    assert_eq!(Middles::<6>::new(-2).literals(0), ["1249E-4", "125E-3", "1251E-4"]);
}
