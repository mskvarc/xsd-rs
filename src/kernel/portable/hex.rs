//! Hexadecimal digits, one octet at a time.

use crate::kernel::hex::encode_octets;
use core::mem::MaybeUninit;

/// Writes the octet of each pair of digits, and says whether all characters are digits.
///
/// Every octet is written when they are. `octets` has half the length of `text`.
pub(in crate::kernel) fn decode(text: &[u8], octets: &mut [MaybeUninit<u8>]) -> bool {
    let (pairs, _) = text.as_chunks::<2>();
    let mut are_digits = pairs.len() == octets.len();
    for ([first, second], octet) in pairs.iter().zip(octets) {
        let (first, second) = (value(*first), value(*second));
        are_digits &= first < 16 && second < 16;
        octet.write(first << 4 | second & 15);
    }
    are_digits
}

/// The value of a digit, or a number above 15.
const fn value(digit: u8) -> u8 {
    match digit {
        b'0'..=b'9' => digit - b'0',
        b'A'..=b'F' => digit - b'A' + 10,
        b'a'..=b'f' => digit - b'a' + 10,
        _ => u8::MAX,
    }
}

/// The octets of 32 digits at each of two places. `None` when a character is no digit.
pub(in crate::kernel) fn decode_two_pairs(first: &[u8; 32], second: &[u8; 32]) -> Option<[[u8; 16]; 2]> {
    Some([octets_at(first)?, octets_at(second)?])
}

/// The same for 16 digits at each place.
pub(in crate::kernel) fn decode_two(first: &[u8; 16], second: &[u8; 16]) -> Option<[[u8; 8]; 2]> {
    Some([octets_at(first)?, octets_at(second)?])
}

/// The same for eight digits at each place.
pub(in crate::kernel) fn decode_two_halves(first: [u8; 8], second: [u8; 8]) -> Option<[[u8; 4]; 2]> {
    Some([octets_at(&first)?, octets_at(&second)?])
}

/// The octets of twice as many digits. `None` when a character is none.
fn octets_at<const LENGTH: usize>(text: &[u8]) -> Option<[u8; LENGTH]> {
    let mut octets = [0; LENGTH];
    for (digits, octet) in text.as_chunks::<2>().0.iter().zip(&mut octets) {
        *octet = octet_of(*digits)?;
    }
    Some(octets)
}

/// The octet of two digits.
fn octet_of([first, second]: [u8; 2]) -> Option<u8> {
    let (first, second) = (value(first), value(second));
    (first < 16 && second < 16).then_some(first << 4 | second)
}

/// Writes the two digits of each octet to the start of `text`, which has twice the length of `octets` or more. What stands
/// behind the digits may change too.
pub(in crate::kernel) fn encode(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    encode_octets(octets, text);
}
