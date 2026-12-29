use crate::kernel::digits::{eight_digits, number_of, sixteen_digits};
use alloc::{format, string::String, vec::Vec};

/// The characters of a word as the values of their digits.
fn word(characters: [u8; 8]) -> u64 {
    u64::from_le_bytes(characters) ^ u64::from_le_bytes([b'0'; 8])
}

#[test]
fn eight_bytes_are_a_number_when_all_are_digits() {
    for place in 0..8 {
        for byte in 0..=u8::MAX {
            let mut characters = *b"12345678";
            characters[place] = byte;
            let text = characters.iter().copied().map(char::from).collect::<String>();
            assert_eq!(number_of(word(characters)), text.parse().ok().filter(|_| byte.is_ascii_digit()), "{text:?}");
        }
    }
    assert_eq!(number_of(word(*b"99999999")), Some(99_999_999));
    assert_eq!(number_of(u64::MAX), None);
}

#[test]
fn every_two_neighbours_join_at_every_place() {
    for part in 0..10_000 {
        for number in [part, 100 * part, 10_000 * part, 10_001 * part] {
            assert_eq!(number_of(eight_digits(number)).map(u64::from), Some(number));
        }
    }
}

/// Asserts that the digits of a number are those that the standard library writes.
fn assert_digits(number: u64) {
    let characters = |text: String| text.bytes().map(|digit| digit - b'0').collect::<Vec<_>>();
    if number < 100_000_000 {
        assert_eq!(eight_digits(number).to_le_bytes().as_slice(), characters(format!("{number:08}")), "{number}");
    }
    assert_eq!(sixteen_digits(number).to_le_bytes().as_slice(), characters(format!("{number:016}")), "{number}");
}

#[test]
fn every_part_of_a_number_is_divided_exactly() {
    for part in (0..10_000).step_by(if cfg!(miri) { 997 } else { 1 }) {
        for number in [part, 10_000 * part, 10_001 * part] {
            assert_digits(number);
            assert_digits(100_000_000 * number);
            assert_digits(100_000_001 * number);
        }
    }
}

#[test]
fn a_number_beside_a_power_of_ten_has_its_digits() {
    for power in (0..16).map(|exponent| 10_u64.pow(exponent)) {
        for number in [power - 1, power, power + 1, 10 * power - 1, 2 * power, 5 * power] {
            assert_digits(number);
        }
    }
}
