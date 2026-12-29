use crate::kernel::{
    short_text::{FOURTEEN_DIGITS_END, MOST_FRACTION_DIGITS, ShortText},
    tests::inputs::Random,
};
use alloc::{format, string::String};

/// The text that the standard library makes of the digits.
fn plain(is_negative: bool, unscaled: u64, scale: u8) -> String {
    let scale = usize::from(scale);
    let digits = format!("{unscaled:0>width$}", width = scale + 1);
    let (whole, fraction) = digits.split_at(digits.len() - scale);
    let (sign, point) = (if is_negative { "-" } else { "" }, if scale == 0 { "" } else { "." });
    format!("{sign}{whole}{point}{fraction}")
}

/// Asserts that a number has its text under every scale.
fn assert_text(unscaled: u64) {
    for is_negative in [false, true] {
        assert_eq!(ShortText::of_integer(is_negative, unscaled).as_str(), plain(is_negative, unscaled, 0));
        for scale in 1..=MOST_FRACTION_DIGITS {
            assert_eq!(
                ShortText::of_decimal(is_negative, unscaled, scale).as_str(),
                plain(is_negative, unscaled, scale)
            );
        }
    }
}

#[test]
fn a_number_of_any_length_has_its_text() {
    let mut random = Random(4);
    for power in (0..14).map(|exponent| 10_u64.pow(exponent)) {
        [power - 1, power, power + 1, 2 * power, 9 * power].into_iter().for_each(assert_text);
        for _ in 0..if cfg!(miri) { 1 } else { 2_000 } {
            assert_text(random.number_below(10 * power));
        }
    }
    assert_text(FOURTEEN_DIGITS_END - 1);
}
