use crate::kernel::{long_text::LongText, tests::inputs::Random};
use alloc::{format, string::String};

/// The text that the standard library makes of the digits.
fn plain(is_negative: bool, unscaled: u128, scale: usize) -> String {
    let digits = format!("{unscaled:0>width$}", width = scale + 1);
    let (whole, fraction) = digits.split_at(digits.len() - scale);
    let (sign, point) = (if is_negative { "-" } else { "" }, if scale == 0 { "" } else { "." });
    format!("{sign}{whole}{point}{fraction}")
}

/// Asserts that a number has its text under every scale.
fn assert_text(unscaled: u128) {
    for scale in 0..=38 {
        for is_negative in [false, true] {
            assert_eq!(LongText::new(is_negative, unscaled, scale).as_str(), plain(is_negative, unscaled, scale.into()));
        }
    }
}

#[test]
fn a_number_of_any_length_has_its_text() {
    let mut random = Random(5);
    for power in (0..39).step_by(if cfg!(miri) { 7 } else { 1 }).map(|exponent| 10_u128.pow(exponent)) {
        [power - 1, power, power + 1, 2 * power, 3 * power + power / 3]
            .into_iter()
            .for_each(assert_text);
        for _ in 0..if cfg!(miri) { 1 } else { 200 } {
            let number = (0..5).fold(0_u128, |number, _| number << 31 ^ random.below(1 << 31) as u128);
            assert_text(number % (3 * power));
        }
    }
    for number in [0, u64::MAX.into(), u128::from(u64::MAX) + 1, u128::MAX - 1, u128::MAX] {
        assert_text(number);
    }
}

#[test]
fn a_scale_without_room_is_cut() {
    for scale in 0..=u8::MAX {
        for number in [0, 7, u64::MAX.into(), u128::MAX] {
            let text = LongText::new(true, number, scale);
            assert_eq!(text.as_str(), plain(true, number, usize::from(scale).min(45)));
        }
    }
}
