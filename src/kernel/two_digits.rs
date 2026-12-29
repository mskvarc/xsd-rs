//! Numbers of two digits in a word of eight characters, with other characters between them.
//!
//! The first character is in the lowest byte. Every function is a few instructions on one word of 64 bits, the same on each target.
#![expect(
    clippy::inline_always,
    reason = "the masks of a form are constants only where the function is a part of its caller, and a call costs as much as the work"
)]

/// The characters as a number whose lowest byte is the first one. There are at most eight, and zeros take the rest.
#[inline(always)]
pub(crate) fn word<const N: usize>(text: &[u8; N]) -> u64 {
    let mut eight = [0; 8];
    eight.iter_mut().zip(text).for_each(|(place, byte)| *place = *byte);
    u64::from_le_bytes(eight)
}

/// The numbers of two digits in a text of `form`, in which each `0` stands for any digit and every other byte for itself. `None`
/// when the text differs. A text of fewer than eight characters has zeros behind it, and so has its form.
///
/// The element `i` of the answer is the number that the digits at `i` and `i + 1` of the text write.
#[inline(always)]
pub(crate) fn numbers_of(text: u64, form: &[u8; 8]) -> Option<[u8; 8]> {
    // Each byte of a digit becomes its value, and each other byte becomes 0 when it is the one of the form.
    let digits = text ^ u64::from_le_bytes(*form);
    // The sum fills the high bit of every other byte, and the high half of every digit above 9. A zero behind the text counts as a
    // digit, because the masks are then the same for every byte of a text of digits.
    let is_digit = |byte| matches!(byte, b'0' | 0);
    let fill = u64::from_le_bytes(form.map(|byte| if is_digit(byte) { 0x06 } else { 0x7F }));
    let high = u64::from_le_bytes(form.map(|byte| if is_digit(byte) { 0xF0 } else { 0x80 }));
    if (digits | digits.wrapping_add(fill)) & high != 0 {
        return None;
    }
    Some((10 * digits + (digits >> 8)).to_le_bytes())
}

/// The characters of numbers below 100, each of which stands in one byte with a free one behind it.
///
/// `places` has 0x0F in each byte with a number and zeros in every other one. A character is given as the value of its digit.
#[inline(always)]
pub(crate) fn pairs(numbers: u64, places: u64) -> u64 {
    // 103/1024 is close enough to a tenth for a number below 100.
    let tens = ((numbers * 103) >> 10) & places;
    // The tens stay in their byte, and what is left of the number moves to the free one.
    (numbers << 8) - tens * (10 * 256 - 1)
}

#[cfg(test)]
mod tests {
    use crate::kernel::two_digits::pairs;

    #[test]
    fn a_number_below_100_becomes_two_digits_at_every_place() {
        for number in 0..100_u8 {
            let digits = [number / 10, number % 10];
            for place in 0..7 {
                for other in [0, 99] {
                    // Another number stands as close as it can.
                    let (mut numbers, mut places, mut expected) = ([0; 8], [0; 8], [0; 8]);
                    (numbers[place], places[place]) = (number, 0x0F);
                    expected[place..place + 2].copy_from_slice(&digits);
                    if place < 5 {
                        (numbers[place + 2], places[place + 2]) = (other, 0x0F);
                        expected[place + 2..place + 4].copy_from_slice(&[other / 10, other % 10]);
                    }
                    assert_eq!(pairs(u64::from_le_bytes(numbers), u64::from_le_bytes(places)).to_le_bytes(), expected);
                }
            }
        }
    }
}
