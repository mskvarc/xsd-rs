//! Numbers of up to nineteen digits, read from words of eight characters that overlap.

use core::hint::select_unpredictable;

pub(crate) mod scaled;
pub(crate) mod scientific;
pub(crate) mod whole;
pub(super) mod word;

/// Whether a text starts with a `-`, and the characters behind its sign, which are all of a text without one.
#[inline]
pub(super) fn split_sign(text: &[u8]) -> (bool, &[u8]) {
    let Some((first, rest)) = text.split_first() else {
        return (false, text);
    };
    let is_negative = *first == b'-';
    // The numbers of a column have their signs in any order, so no branch asks for one.
    (is_negative, select_unpredictable(is_negative || *first == b'+', rest, text))
}

/// 10^0 to 10^19, the powers of ten below 2^64.
pub(crate) const POWERS_OF_TEN: [u64; 20] = {
    let mut powers = [1; 20];
    let mut rest = powers.as_mut_slice();
    let mut power = 1_u64;
    while let [first, others @ ..] = rest {
        *first = power;
        power = power.wrapping_mul(10);
        rest = others;
    }
    powers
};
