//! Natural numbers of a fixed size, for arithmetic that rounds nothing.

use std::{cmp::Ordering, fmt::Write};

/// A number below 2^(64 × `LIMBS`). An operation whose result has more bits panics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Natural<const LIMBS: usize>([u64; LIMBS]);

impl<const LIMBS: usize> Natural<LIMBS> {
    /// The number 2^`exponent`.
    pub(crate) fn power_of_two(exponent: usize) -> Self {
        let mut limbs = [0; LIMBS];
        limbs[exponent / 64] = 1 << (exponent % 64);
        Self(limbs)
    }

    /// The product with a number of 64 bits.
    pub(crate) fn times(&self, factor: u64) -> Self {
        let mut carry = 0;
        let limbs = self.0.map(|limb| {
            let (low, high) = limb.carrying_mul(factor, carry);
            carry = high;
            low
        });
        assert_eq!(carry, 0, "the product has more than {LIMBS} limbs");
        Self(limbs)
    }

    /// The sum.
    pub(crate) fn plus(&self, other: &Self) -> Self {
        self.combined(other, u64::carrying_add)
    }

    /// The difference to a number that is not larger.
    pub(crate) fn minus(&self, other: &Self) -> Self {
        self.combined(other, u64::borrowing_sub)
    }

    /// The decimal digits, without a zero at the start.
    pub(crate) fn digits(&self) -> String {
        // The largest power of ten below 2^64, and the number of its zeros.
        const CHUNK: (u64, usize) = (10_u64.pow(19), 19);
        let (mut limbs, mut chunks) = (self.0, Vec::new());
        while limbs.iter().any(|limb| *limb != 0) {
            let mut rest = 0;
            for limb in limbs.iter_mut().rev() {
                let dividend = u128::from(rest) << 64 | u128::from(*limb);
                *limb = u64::try_from(dividend / u128::from(CHUNK.0)).unwrap();
                rest = u64::try_from(dividend % u128::from(CHUNK.0)).unwrap();
            }
            chunks.push(rest);
        }
        let mut digits = String::new();
        for chunk in chunks.iter().rev() {
            write!(digits, "{chunk:0width$}", width = CHUNK.1).unwrap();
        }
        digits.trim_start_matches('0').to_owned()
    }

    /// The limbs of `operation` on the limbs of both numbers and on what the limb before leaves.
    fn combined(&self, other: &Self, operation: impl Fn(u64, u64, bool) -> (u64, bool)) -> Self {
        let (mut limbs, mut rest) = (self.0, false);
        for (limb, other) in limbs.iter_mut().zip(&other.0) {
            (*limb, rest) = operation(*limb, *other, rest);
        }
        assert!(!rest, "the result is not a number of {LIMBS} limbs");
        Self(limbs)
    }
}

impl<const LIMBS: usize> Ord for Natural<LIMBS> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.iter().rev().cmp(other.0.iter().rev())
    }
}

impl<const LIMBS: usize> PartialOrd for Natural<LIMBS> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[test]
fn a_carry_goes_into_the_next_limb() {
    let power = Natural::<3>::power_of_two;
    let below = |exponent| power(exponent).minus(&power(0));
    assert_eq!(below(128), Natural([u64::MAX, u64::MAX, 0]));
    assert_eq!(below(128).plus(&power(0)), power(128));
    assert_eq!(power(63).plus(&power(63)), power(64));
    assert_eq!(power(127).times(2), power(128));
    // (2^128 − 1) × (2^64 − 1) is 2^192 − 2^128 − 2^64 + 1.
    assert_eq!(below(128).times(u64::MAX), Natural([1, u64::MAX, u64::MAX - 1]));
}

#[test]
fn a_number_has_its_decimal_digits() {
    let power = Natural::<3>::power_of_two;
    assert_eq!((power(0).digits(), power(64).digits()), ("1".to_owned(), "18446744073709551616".to_owned()));
    assert_eq!(power(128).digits(), "340282366920938463463374607431768211456");
    let power_of_ten = (0..40).fold(power(0), |power, _| power.times(10));
    assert_eq!(power_of_ten.digits(), format!("1{}", "0".repeat(40)));
}

#[test]
fn the_highest_limb_decides_the_order() {
    let (small, large) = (Natural::<2>([u64::MAX, 1]), Natural([0, 2]));
    assert_eq!(
        (small.cmp(&large), large.cmp(&small), small.cmp(&small)),
        (Ordering::Less, Ordering::Greater, Ordering::Equal)
    );
}

#[test]
#[should_panic(expected = "the product has more than 2 limbs")]
fn a_product_that_does_not_fit_is_noticed() {
    let _ = Natural::<2>::power_of_two(127).times(2);
}
