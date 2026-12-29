//! Eight digits in a word, from a text to their number and back.
//!
//! The first digit is in the lowest byte. Every function is a few instructions on one word of 64 bits, the same on each target.

/// The digit `0` in each of eight characters.
pub(super) const ZEROS: u64 = u64::from_le_bytes([b'0'; 8]);

/// The digit `0` in each of sixteen characters.
pub(super) const SIXTEEN_ZEROS: u128 = u128::from_le_bytes([b'0'; 16]);

/// The bytes of eight characters with the character `0` taken from each, which leaves the values of digits.
#[inline]
pub(super) const fn values(characters: [u8; 8]) -> u64 {
    u64::from_le_bytes(characters) ^ ZEROS
}

/// The high bit of each byte that is no digit, for bytes from which the character `0` was taken. A byte behind one that is not
/// ASCII can be marked as well.
#[inline]
pub(super) const fn others(word: u64) -> u64 {
    (word.wrapping_add(0x7676_7676_7676_7676) | word) & 0x8080_8080_8080_8080
}

/// The lowest byte of each half of a word.
const EVERY_OTHER_PAIR: u64 = 0x0000_00FF_0000_00FF;

/// The high half of each byte that is above 9, or of one behind it, which is not zero. It is zero for the values of digits alone.
#[inline]
pub(super) const fn high_halves(digits: u64) -> u64 {
    // Adding 6 fills the high half of a byte that is 10 or more, or the byte has a high half already.
    (digits | digits.wrapping_add(0x0606_0606_0606_0606)) & 0xF0F0_F0F0_F0F0_F0F0
}

/// The number that eight digits write, whose values are the bytes. `None` when one of them is above 9.
#[inline]
pub(crate) const fn number_of(digits: u64) -> Option<u32> {
    if high_halves(digits) != 0 {
        return None;
    }
    Some(joined(digits))
}

/// The number that eight digits write, whose values are the bytes. It has no meaning when one of them is above 9.
#[inline]
pub(super) const fn joined(digits: u64) -> u32 {
    // Neighbours join to four numbers below 100. Each of the two products has the sum of two of them in its high half, times
    // 10^6 and 100 for the first and the third, and times 10^4 and 1 for the others.
    let pairs = digits.wrapping_mul(10).wrapping_add(digits >> 8);
    let first_and_third = (pairs & EVERY_OTHER_PAIR).wrapping_mul((1_000_000 << 32) + 100);
    let second_and_fourth = ((pairs >> 16) & EVERY_OTHER_PAIR).wrapping_mul((10_000 << 32) + 1);
    let [_, _, _, _, high @ ..] = first_and_third.wrapping_add(second_and_fourth).to_le_bytes();
    u32::from_le_bytes(high)
}

/// The eight digits of a number below 10^8. A digit is given as its value.
///
/// Each step divides all parts of the number at once. A division by a constant is a multiplication by its reciprocal, and
/// the parts lie so far apart that no product reaches the next one.
#[inline]
pub(crate) const fn eight_digits(number: u64) -> u64 {
    debug_assert!(number < 100_000_000);
    let thousands = number / 10_000;
    // In place of a remainder, the number moves up by a part and the quotient takes its own multiple away again.
    let halves = (number << 32) - thousands * ((10_000 << 32) - 1);
    let hundreds = ((halves * 10_486) >> 20) & 0x0000_007F_0000_007F;
    let pairs = (halves << 16) - hundreds * ((100 << 16) - 1);
    let tens = ((pairs * 103) >> 10) & 0x000F_000F_000F_000F;
    (pairs << 8) - tens * ((10 << 8) - 1)
}

/// The sixteen digits of a number below 10^16. A digit is given as its value.
#[inline]
pub(super) const fn sixteen_digits(number: u64) -> u128 {
    debug_assert!(number < 10_000_000_000_000_000);
    if number < 100_000_000 {
        return (eight_digits(number) as u128) << 64;
    }
    eight_digits(number / 100_000_000) as u128 | (eight_digits(number % 100_000_000) as u128) << 64
}
