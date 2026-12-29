use crate::kernel::{
    form::{Form, Numbers, numbers, numbers_of_eight, numbers_of_halves},
    portable,
    tests::inputs::Inputs,
};

/// A form with digits and other characters, numbers next to each other, and a number that ends the text.
const FORM: Form = Form {
    characters: *b"0-00-00T00:00.00",
    most: [9, 0, 9, 9, 0, 9, 9, 0, 9, 9, 0, 9, 9, 0, 9, 9],
    least: [0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0],
    range: [255, 255, 11, 255, 255, 30, 255, 255, 23, 255, 255, 49, 255, 255, 99, 255],
};

/// The first half of a form whose second half is empty.
const EIGHT: Form = Form {
    characters: *b"00:00:00\0\0\0\0\0\0\0\0",
    most: [9, 9, 0, 9, 9, 0, 9, 9, 0, 0, 0, 0, 0, 0, 0, 0],
    least: [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    range: [23, 255, 255, 58, 255, 255, 59, 255, 255, 255, 255, 255, 255, 255, 255, 255],
};

/// A text of [`FORM`].
const TEXT: [u8; 16] = *b"4-10-27T19:59.08";

/// The numbers of an answer to [`FORM`], which are the elements with a meaning.
fn meaning(answer: Option<Numbers>) -> Option<[u8; 5]> {
    answer.map(|[first, second]| [first[2], first[5], second[0], second[3], second[6]])
}

/// The numbers of an answer to [`EIGHT`].
fn meaning_of_eight(answer: Option<[u8; 8]>) -> Option<[u8; 3]> {
    answer.map(|numbers| [numbers[0], numbers[3], numbers[6]])
}

/// The numbers of a text of [`FORM`] that a kernel takes in one piece.
fn whole(text: &[u8], kernel: impl Fn(&[u8; 16], &Form) -> Option<Numbers>) -> Option<[u8; 5]> {
    meaning(kernel(text.first_chunk()?, &FORM))
}

/// The numbers of a text of [`FORM`] that a kernel takes in halves.
fn halves(text: &[u8], kernel: impl Fn([u8; 8], [u8; 8], &Form) -> Option<Numbers>) -> Option<[u8; 5]> {
    meaning(kernel(*text.first_chunk()?, *text.last_chunk()?, &FORM))
}

/// The numbers of a text of [`EIGHT`].
fn eight(text: &[u8], kernel: impl Fn([u8; 8], &Form) -> Option<[u8; 8]>) -> Option<[u8; 3]> {
    meaning_of_eight(kernel(*text.first_chunk()?, &EIGHT))
}

/// Compares the kernels with their portable forms for one text of sixteen bytes.
fn compare(text: &[u8]) {
    assert_eq!(whole(text, numbers), whole(text, portable::form::numbers), "{:?}", text.escape_ascii());
    assert_eq!(whole(text, numbers), halves(text, numbers_of_halves), "{:?}", text.escape_ascii());
    let time = [&text[8..13], b":07"].concat();
    assert_eq!(
        eight(&time, numbers_of_eight),
        eight(&time, portable::form::numbers_of_eight),
        "{:?}",
        time.escape_ascii()
    );
}

#[test]
fn a_text_of_any_bytes_has_the_numbers_of_the_portable_form() {
    // One text goes to all three kernels, because most of the time goes into making it.
    Inputs::of_bytes(|byte| byte.is_ascii_digit()).compare(
        |text| {
            (
                whole(text, portable::form::numbers),
                halves(text, portable::form::numbers_of_halves),
                eight(text, portable::form::numbers_of_eight),
            )
        },
        |text| (whole(text, numbers), halves(text, numbers_of_halves), eight(text, numbers_of_eight)),
    );
}

#[test]
fn a_text_near_the_form_has_the_numbers_of_the_portable_form() {
    // A slow build leaves most of the pairs out. The step is prime, so that every byte has its turn at every place.
    let step = if cfg!(debug_assertions) { 47 } else { 1 };
    for first in 0..TEXT.len() {
        for second in first..TEXT.len() {
            for bytes in (0..=u16::MAX).step_by(step) {
                let mut text = TEXT;
                [text[first], text[second]] = bytes.to_le_bytes();
                compare(&text);
            }
        }
    }
}

#[test]
fn a_number_is_counted_from_the_least_one() {
    assert_eq!(whole(&TEXT, numbers), Some([9, 26, 19, 49, 8]));
    assert_eq!(whole(b"0-01-01T00:10.00", numbers), Some([0, 0, 0, 0, 0]));
    assert_eq!(whole(b"9-12-31T23:59.99", numbers), Some([11, 30, 23, 49, 99]));
    for text in [
        b"0-00-01T00:10.00",
        b"0-13-01T00:10.00",
        b"0-01-32T00:10.00",
        b"0-01-01T24:10.00",
        b"0-01-01T00:09.00",
        b"0-01-01T00:60.00",
        b"0/01-01T00:10.00",
        b"0-01-01t00:10.00",
        b"0-01-01T00:10.0:",
        b"/-01-01T00:10.00",
        b"0-*5-01T00:10.00",
    ] {
        assert_eq!(whole(text, numbers), None, "{:?}", text.escape_ascii());
    }
    assert_eq!(eight(b"23:59:59", numbers_of_eight), Some([23, 58, 59]));
    assert_eq!(eight(b"23:00:59", numbers_of_eight), None);
}
