use crate::kernel::{scientific_text::Scientific, tests::inputs::Random};
use alloc::{format, string::String};

/// The text that the standard library makes of the digits.
fn plain(is_negative: bool, digits: u64, last_digit: u64, exponent: i32) -> String {
    let sign = if is_negative { "-" } else { "" };
    let digits = format!("{digits}{last_digit}");
    let (first, others) = digits.split_at(1);
    let power = exponent + i32::try_from(others.len()).unwrap() - 1;
    let others = match others.trim_end_matches('0') {
        "" => "0",
        others => others,
    };
    format!("{sign}{first}.{others}E{power}")
}

/// Asserts that a number has its text, with an exponent of each length and either sign.
fn assert_text(digits: u64, last_digit: u64, exponent: i32) {
    for is_negative in [false, true] {
        let number = Scientific {
            is_negative,
            digits,
            last_digit,
            exponent,
        };
        let expected = plain(is_negative, digits, last_digit, exponent);
        assert_eq!(number.text().as_str(), expected);
        let mut appended = String::from("|");
        number.append_to(&mut appended);
        assert_eq!(appended, format!("|{expected}"));
    }
}

#[test]
fn a_number_of_any_length_has_its_text() {
    let mut random = Random(6);
    for count in 1..=16 {
        for _ in 0..if cfg!(miri) { 2 } else { 3_000 } {
            let (low, high) = (10_u64.pow(count - 1), 10_u64.pow(count));
            let digits = (low + random.number_below(high - low)) * 10_u64.pow(16 - count);
            let digits = if random.below(2) == 0 { digits } else { digits / 10 };
            let exponent = i32::try_from(random.below(650)).unwrap() - 340;
            assert_text(digits, 0, exponent);
            assert_text(digits, random.number_below(10), exponent);
            assert_text(digits, 0, exponent % 12);
        }
    }
}

#[test]
fn every_exponent_of_three_digits_has_its_text() {
    for exponent in (-999..=984).step_by(if cfg!(miri) { 7 } else { 1 }) {
        assert_text(1_234_567_890_123_456, 7, exponent);
        assert_text(5_000_000_000_000_000, 0, exponent);
    }
}
