//! The arithmetic in 128 bits against the one in any size.

use crate::{
    numeric::Decimal,
    xpath::operators::{
        ArithmeticOperator,
        exact::{in_128_bits, in_any_size},
    },
};
use std::vec::Vec;

const OPERATORS: [ArithmeticOperator; 6] = [
    ArithmeticOperator::Add,
    ArithmeticOperator::Subtract,
    ArithmeticOperator::Multiply,
    ArithmeticOperator::Divide,
    ArithmeticOperator::IntegerDivide,
    ArithmeticOperator::Modulo,
];

/// The number `unscaled` / 10^`scale`, or its negative.
fn number(is_negative: bool, unscaled: u128, scale: u32) -> Decimal {
    Decimal::from_unscaled(is_negative, unscaled, scale).unwrap()
}

/// Asserts that both kinds of arithmetic have the same result for every operator. Returns whether the division fits 128 bits.
fn assert_agreement(left: &Decimal, right: &Decimal) -> bool {
    for operator in OPERATORS {
        if let Some(result) = in_128_bits(operator, left, right) {
            assert_eq!(Some(result), in_any_size(operator, left, right).unwrap(), "{operator:?} of {left} and {right}");
        }
    }
    let is_divided = in_128_bits(ArithmeticOperator::Divide, left, right).is_some();
    // The budget charges for the digits of such numbers, which only the arithmetic in any size does.
    assert!(!is_divided || left.total_digits().max(right.total_digits()) < 32, "{left} div {right}");
    is_divided
}

#[test]
fn border_numbers_have_the_same_results_in_128_bits_and_in_any_size() {
    let powers_of_ten = (0..39).map(|exponent| 10_u128.pow(exponent));
    let powers_of_two = (0..128).step_by(3).chain([63, 64, 65]).map(|exponent| 1_u128 << exponent);
    let powers_of_five = (0..55).step_by(3).chain([27, 28]).map(|exponent| 5_u128.pow(exponent));
    let around = |number: u128| [number.wrapping_sub(1), number, number.wrapping_add(1), number.wrapping_mul(3), number / 3];
    let mut integers = powers_of_ten.chain(powers_of_two).chain(powers_of_five).flat_map(around).collect::<Vec<_>>();
    integers.sort_unstable();
    integers.dedup();
    let mut divided = 0;
    for (index, left) in integers.iter().enumerate() {
        for (offset, right) in integers.iter().enumerate() {
            // Each pair has its own scales. Over all pairs, every combination of two scales occurs.
            let scales = [(0, 0), (index % 39, offset % 39), (offset % 5, index % 7)];
            for (left_scale, right_scale) in scales {
                let left = number(index % 2 == 0, *left, u32::try_from(left_scale).unwrap());
                let right = number(offset % 3 == 0, *right, u32::try_from(right_scale).unwrap());
                divided += usize::from(assert_agreement(&left, &right));
            }
        }
    }
    assert!(divided > 50_000, "{divided}");
}

#[test]
fn random_numbers_have_the_same_results_in_128_bits_and_in_any_size() {
    // A xorshift generator with a fixed seed.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut divided = 0;
    for _ in 0..100_000 {
        let [left, right] = [(); 2].map(|()| {
            let digits = u128::from(random()) << 64 | u128::from(random());
            let shape = random();
            // Short numbers and short fractions are as likely as long ones.
            let scale = if shape & 1 == 0 { shape >> 8 & 3 } else { (shape >> 8) % 39 };
            number(shape & 2 == 0, digits >> (shape >> 16 & 127), u32::try_from(scale).unwrap())
        });
        divided += usize::from(assert_agreement(&left, &right));
    }
    assert!(divided > 15_000, "{divided}");
}
