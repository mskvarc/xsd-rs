use crate::kernel::{
    number::{
        scaled::{Scaled, decimal},
        scientific::{Number, scientific},
        whole::{Whole, integer},
    },
    number_form::{DecimalForm, decimal_form, digit_run, is_decimal, is_integer, is_scientific},
    tests::inputs::{Inputs, Random},
};
use alloc::vec::Vec;

/// What a text writes, as the plain reader finds it.
#[derive(Debug, PartialEq, Eq)]
struct Plain {
    is_negative: bool,
    digits: u64,
    exponent: i32,
}

impl From<Number> for Plain {
    fn from(number: Number) -> Plain {
        Plain {
            is_negative: number.is_negative(),
            digits: number.digits,
            exponent: number.exponent(),
        }
    }
}

impl From<Scaled> for Plain {
    fn from(number: Scaled) -> Plain {
        Plain {
            is_negative: number.is_negative(),
            digits: number.digits,
            exponent: -i32::from(number.places()),
        }
    }
}

impl From<Whole> for Plain {
    fn from(number: Whole) -> Plain {
        Plain {
            is_negative: number.is_negative,
            digits: number.digits,
            exponent: 0,
        }
    }
}

/// Splits a sign from a text.
fn split_sign(text: &[u8]) -> (bool, &[u8]) {
    match text {
        [b'-', digits @ ..] => (true, digits),
        [b'+', digits @ ..] | digits => (false, digits),
    }
}

/// Reads an integer one character after the other.
fn plain_integer(text: &[u8]) -> Option<Plain> {
    let (is_negative, digits) = split_sign(text);
    ((1..=19).contains(&digits.len()) && digits.iter().all(u8::is_ascii_digit)).then(|| Plain {
        is_negative,
        digits: digits.iter().fold(0, |number, digit| 10 * number + u64::from(digit - b'0')),
        exponent: 0,
    })
}

/// Reads a decimal number one character after the other.
fn plain_decimal(text: &[u8]) -> Option<Plain> {
    let Some(point) = text.iter().position(|character| *character == b'.') else {
        return plain_integer(text);
    };
    let (whole, mut fraction) = (&text[..point], &text[point + 1..]);
    // The digits are counted before the zeros at the end go.
    plain_integer(&[whole, fraction].concat()).filter(|_| fraction.iter().all(u8::is_ascii_digit))?;
    while let [others @ .., b'0'] = fraction {
        fraction = others;
    }
    let digits = [whole, fraction].concat();
    let number = plain_integer(&digits).unwrap_or(Plain {
        is_negative: split_sign(text).0,
        digits: 0,
        exponent: 0,
    });
    Some(Plain {
        exponent: -i32::try_from(fraction.len()).unwrap(),
        ..number
    })
}

/// Reads a decimal number and its exponent one character after the other.
fn plain_scientific(text: &[u8]) -> Option<Plain> {
    let Some(letter) = text.iter().position(|character| matches!(character, b'E' | b'e')) else {
        return plain_decimal(text);
    };
    let exponent = plain_integer(&text[letter + 1..]).filter(|_| (1..=6).contains(&split_sign(&text[letter + 1..]).1.len()))?;
    let magnitude = i32::try_from(exponent.digits).unwrap();
    let number = plain_decimal(&text[..letter])?;
    Some(Plain {
        exponent: number.exponent + if exponent.is_negative { -magnitude } else { magnitude },
        ..number
    })
}

/// The number of digits at the start of a text, and what follows them.
fn split_digits(text: &[u8]) -> (usize, &[u8]) {
    let count = text.iter().take_while(|character| character.is_ascii_digit()).count();
    (count, &text[count..])
}

/// Whether a text is a number of any length, with a point and an exponent only where they are allowed.
fn plain_form(text: &[u8], has_point: bool, has_exponent: bool) -> bool {
    let (mut count, mut rest) = split_digits(split_sign(text).1);
    if let [b'.', fraction @ ..] = rest
        && has_point
    {
        let (places, others) = split_digits(fraction);
        (count, rest) = (count + places, others);
    }
    if let [b'E' | b'e', exponent @ ..] = rest
        && has_exponent
    {
        let (digits, others) = split_digits(split_sign(exponent).1);
        return count > 0 && digits > 0 && others.is_empty();
    }
    count > 0 && rest.is_empty()
}

/// The form of a decimal number, by its characters.
fn plain_decimal_form(text: &[u8]) -> Option<DecimalForm> {
    let form = if text.contains(&b'.') { DecimalForm::Pointed } else { DecimalForm::Whole };
    plain_form(text, true, false).then_some(form)
}

/// The same number without zeros at the end of its digits, wherever the point is.
fn without_zeros(mut number: Plain) -> Plain {
    if number.digits == 0 {
        number.exponent = 0;
    }
    while number.digits != 0 && number.digits.is_multiple_of(10) {
        number.digits /= 10;
        number.exponent += 1;
    }
    number
}

/// Asserts that the kernels read the text as the plain readers do.
fn assert_read(text: &[u8]) {
    assert_eq!(is_integer(text), plain_form(text, false, false), "{}", text.escape_ascii());
    assert_eq!(is_decimal(text), plain_form(text, true, false), "{}", text.escape_ascii());
    assert_eq!(decimal_form(text), plain_decimal_form(text), "{}", text.escape_ascii());
    assert_eq!(digit_run(text), split_digits(text).0, "{}", text.escape_ascii());
    assert_eq!(is_scientific(text), plain_form(text, true, true), "{}", text.escape_ascii());
    assert_eq!(integer(text).map(Plain::from), plain_integer(text), "{}", text.escape_ascii());
    assert_eq!(decimal(text).map(Plain::from), plain_decimal(text), "{}", text.escape_ascii());
    // This one can keep zeros behind a point.
    let read = scientific(text).map(Plain::from).map(without_zeros);
    assert_eq!(read, plain_scientific(text).map(without_zeros), "{}", text.escape_ascii());
}

#[test]
fn a_text_of_any_bytes_is_read_as_one_character_after_the_other() {
    let inputs = Inputs::of_bytes(|byte| byte.is_ascii_digit());
    inputs.compare(plain_integer, |text| integer(text).map(Plain::from));
    inputs.compare(plain_decimal, |text| decimal(text).map(Plain::from));
    inputs.compare(
        |text| plain_scientific(text).map(without_zeros),
        |text| scientific(text).map(Plain::from).map(without_zeros),
    );
    inputs.compare(|text| plain_form(text, false, false), is_integer);
    inputs.compare(|text| plain_form(text, true, false), is_decimal);
    inputs.compare(|text| plain_form(text, true, true), is_scientific);
    inputs.compare(plain_decimal_form, decimal_form);
    inputs.compare(|text| split_digits(text).0, digit_run);
}

#[test]
fn nineteen_digits_are_read_and_twenty_are_not() {
    let read = |text: &str| decimal(text.as_bytes()).map(|number| (number.digits, number.places()));
    assert_eq!(read("999999999.9999999999"), Some((9_999_999_999_999_999_999, 10)));
    assert_eq!(read(".0000000000000000001"), Some((1, 19)));
    assert_eq!(read("1000000000000000000."), Some((1_000_000_000_000_000_000, 0)));
    assert_eq!(read("1.000000000000000000"), Some((1, 0)));
    assert_eq!(read("1.0000000000000000000"), None);
    assert_eq!(read("00000000000000000000"), None);
    assert_eq!(integer(b"-9999999999999999999").map(|number| number.digits), Some(9_999_999_999_999_999_999));
}

#[test]
fn every_text_of_a_few_special_characters_is_read() {
    let mut texts = [Vec::new()].to_vec();
    for _ in 0..if cfg!(miri) { 3 } else { 6 } {
        texts = texts
            .iter()
            .flat_map(|text| b"-+.09/:Ee".map(|character| [text.as_slice(), &[character]].concat()))
            .collect();
        for text in &texts {
            assert_read(text);
        }
    }
}

#[test]
fn a_number_with_one_wrong_character_is_refused_at_every_place() {
    let mut random = Random(3);
    let digits = |random: &mut Random, count: usize| (0..count).map(|_| b"0123456789000999"[random.below(16)]).collect::<Vec<_>>();
    for _ in 0..if cfg!(miri) { 200 } else { 400_000 } {
        let mut text = Vec::from(["", "-", "+"][random.below(3)]);
        let count = [40, 21, 9, 4][random.below(4)];
        let whole = random.below(count);
        text.extend(digits(&mut random, whole));
        if random.below(4) > 0 {
            let count = [21, 9, 6][random.below(3)];
            let fraction = random.below(count);
            text.push(b'.');
            text.extend(digits(&mut random, fraction));
        }
        if random.below(3) == 0 {
            text.extend_from_slice(["E", "e", "E-", "E+", "e-"][random.below(5)].as_bytes());
            let count = [2, 4, 9][random.below(3)];
            let exponent = random.below(count);
            text.extend(digits(&mut random, exponent));
        }
        assert_read(&text);
        if !text.is_empty() {
            let place = random.below(text.len());
            text[place] = u8::try_from(random.below(256)).unwrap();
            assert_read(&text);
        }
    }
}
