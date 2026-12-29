use crate::numeric::float::power_of_ten::{COARSE, LARGEST, PowerOfTen, STEP};
use alloc::vec::Vec;
use core::cmp::Ordering;

/// A number of any size, in words of 32 bits with the lowest one first and none that is zero at the end.
struct Long(Vec<u32>);

impl Long {
    /// `number` * 10^`exponent`.
    fn new(number: u128, exponent: u32) -> Long {
        let mut long = Long(
            (0..4)
                .map(|word| u32::try_from(number >> (32 * word) & u128::from(u32::MAX)).unwrap())
                .collect(),
        );
        for _ in 0..exponent {
            long.multiply_by_ten();
        }
        while long.0.last() == Some(&0) {
            long.0.pop();
        }
        long
    }

    fn multiply_by_ten(&mut self) {
        let mut carry = 0;
        for word in &mut self.0 {
            let product = 10 * u64::from(*word) + carry;
            *word = u32::try_from(product & u64::from(u32::MAX)).unwrap();
            carry = product >> 32;
        }
        self.0.push(u32::try_from(carry).unwrap());
    }

    /// The number of bits up to the highest one that is set.
    fn bits(&self) -> u32 {
        32 * u32::try_from(self.0.len()).unwrap() - self.0.last().map_or(0, |word| word.leading_zeros())
    }

    /// The highest 128 bits.
    fn highest(&self) -> u128 {
        let bit = |index: u32| self.0[index as usize / 32] >> (index % 32) & 1;
        let end = self.bits();
        (0..128).fold(0, |number, place| number << 1 | u128::from(if place < end { bit(end - 1 - place) } else { 0 }))
    }

    /// How the number compares with 2^`exponent`.
    fn cmp_power_of_two(&self, exponent: u32) -> Ordering {
        let is_power = self.0.iter().map(|word| word.count_ones()).sum::<u32>() == 1;
        self.bits()
            .cmp(&(exponent + 1))
            .then(if is_power { Ordering::Equal } else { Ordering::Greater })
    }
}

/// Asserts that 10^`exponent` / 2^(`binary` - 127) is at least `significand` and less than `error` above it.
fn assert_close(significand: u128, exponent: i32, binary: i32, error: u128) {
    if exponent >= 0 {
        let power = Long::new(1, exponent.unsigned_abs());
        assert_eq!(power.bits(), binary.unsigned_abs() + 1, "10^{exponent}");
        let highest = power.highest();
        assert!(significand <= highest && highest - significand < error, "10^{exponent}");
    } else {
        // The same with both sides multiplied by the power of ten that is above one.
        let one = (127 - binary).unsigned_abs();
        let times = |number: u128| Long::new(number, exponent.unsigned_abs());
        assert!(times(significand).cmp_power_of_two(one).is_le(), "10^{exponent}");
        assert!(times(significand + error).cmp_power_of_two(one).is_gt(), "10^{exponent}");
    }
}

#[test]
fn every_power_lies_less_than_the_error_above_its_significand() {
    for exponent in -LARGEST..=LARGEST {
        let power = PowerOfTen::of(exponent).unwrap();
        let significand = u128::from(power.high) << 64 | u128::from(power.low);
        assert_eq!(significand >> 127, 1, "10^{exponent}");
        assert_close(significand, exponent, power.exponent, PowerOfTen::ERROR.into());
    }
    assert_eq!((PowerOfTen::of(LARGEST + 1), PowerOfTen::of(-LARGEST - 1)), (None, None));
}

#[test]
fn every_27th_power_is_rounded_down() {
    for (index, significand) in COARSE.into_iter().enumerate() {
        let exponent = i32::try_from(index * STEP).unwrap() - 351;
        // The logarithm of 10 for the base 2 is a little above 217,705 / 2^16.
        let binary = ((i64::from(exponent) * 14_267_572_527) >> 32).try_into().unwrap();
        assert_close(significand, exponent, binary, 1);
    }
}
