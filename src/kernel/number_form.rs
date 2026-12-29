//! Whether a text has the form of a number, without the number.

use crate::kernel::{
    byte_class::ByteClass,
    class_marks::{MOST, class_marks},
    class_run::{class_run, is_run},
    digits::{ZEROS, high_halves, others, values},
    number::{
        scientific::exponent,
        split_sign,
        word::{POINT, is_point, last_in_word, last_other},
    },
    padding::padded,
};

/// The digits.
pub(crate) struct Digit;

impl ByteClass for Digit {
    const RANGES: &'static [(u8, u8)] = &[(b'0', b'9')];
}

/// The number of digits at the start of a text.
#[inline]
pub(crate) fn digit_run(text: &[u8]) -> usize {
    if text.len() > 16 {
        return class_run::<Digit>(text);
    }
    // The zero bytes behind the text are no digits.
    let run = |characters: u64| (others(characters ^ ZEROS).trailing_zeros() / 8) as usize;
    let (first, second) = padded(text);
    match run(first) {
        8 => 8 + run(second),
        length => length,
    }
}

/// Whether a text surely is one digit or more with an optional sign. `false` says nothing about it.
#[inline]
pub(crate) fn is_integer(text: &[u8]) -> bool {
    are_digits(split_sign(text).1)
}

/// Whether a text surely is one to `most` digits with an optional sign. `false` says nothing about it.
#[inline]
pub(crate) fn is_integer_up_to(text: &[u8], most: usize) -> bool {
    let (_, digits) = split_sign(text);
    digits.len() <= most && are_digits(digits)
}

/// Whether a text surely is one digit or more. `false` says nothing about it.
#[inline]
fn are_digits(digits: &[u8]) -> bool {
    if let (Some(first), Some(last)) = (digits.first_chunk::<8>(), digits.last_chunk::<8>()) {
        if digits.len() > 16 {
            return is_run::<Digit>(digits);
        }
        let (first, last) = (values(*first), values(*last));
        return high_halves(first) | high_halves(last) == 0;
    }
    if let (Some(first), Some(last)) = (digits.first_chunk::<4>(), digits.last_chunk::<4>()) {
        // Both halves have the same characters where they overlap.
        let [first, last] = [*first, *last].map(|half| u64::from(u32::from_le_bytes(half)));
        return high_halves((first | last << 32) ^ ZEROS) == 0;
    }
    // Of one to three characters the first, the middle and the last one are all of them.
    let (Some(first), Some(middle), Some(last)) = (digits.first(), digits.get(digits.len() / 2), digits.last()) else {
        return false;
    };
    let value = |character: &u8| u32::from(*character).wrapping_sub(b'0'.into());
    value(first).max(value(middle)).max(value(last)) <= 9
}

/// How a decimal number is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecimalForm {
    /// Digits alone.
    Whole,
    /// Digits with a point before, between or behind them.
    Pointed,
}

/// The form of a text that is digits with an optional sign and at most one point. `None` says nothing about it.
#[inline]
pub(crate) fn decimal_form(text: &[u8]) -> Option<DecimalForm> {
    form::<false>(text)
}

/// Whether a text surely has a form as [`decimal_form`] gives it. `false` says nothing about it.
#[inline]
pub(crate) fn is_decimal(text: &[u8]) -> bool {
    form::<false>(text).is_some()
}

/// Whether a text surely is a decimal number as for [`is_decimal`], alone or with an `E` or an `e` and digits behind it, which
/// can have a sign. `false` says nothing about it.
#[inline]
pub(crate) fn is_scientific(text: &[u8]) -> bool {
    form::<true>(text).is_some()
}

/// The form of a decimal number, which has an exponent behind it only if there can be one.
#[inline]
fn form<const HAS_EXPONENT: bool>(text: &[u8]) -> Option<DecimalForm> {
    let (_, unsigned) = split_sign(text);
    if unsigned.len() <= 8 {
        return form_of_word::<HAS_EXPONENT>(unsigned);
    }
    match marks_of(unsigned) {
        Some(marks) => marked_form::<HAS_EXPONENT>(unsigned, marks),
        None => long_form::<HAS_EXPONENT>(unsigned),
    }
}

/// The same for a text of up to eight characters without a sign.
#[inline]
fn form_of_word<const HAS_EXPONENT: bool>(text: &[u8]) -> Option<DecimalForm> {
    let mut word = last_in_word(text);
    let mut marks = others(word);
    let mut length = text.len();
    if HAS_EXPONENT && marks != 0 && last_other(word, marks) != POINT {
        let characters = exponent(word, marks)?.characters;
        length = length.checked_sub(characters as usize)?;
        word = word.checked_shl(8 * characters)?;
        marks <<= 8 * characters;
    }
    if marks == 0 {
        return (length > 0).then_some(DecimalForm::Whole);
    }
    (is_point(word, marks) && length > 1).then_some(DecimalForm::Pointed)
}

/// A bit for each character of a text that is no digit, the first one lowest. The bits behind the text are set. `None` for a text
/// of more than 64 characters.
#[inline]
fn marks_of(text: &[u8]) -> Option<u64> {
    let marks = |text: &[u8]| Some(u64::from(class_marks::<Digit>(text)?) | u64::MAX << 32);
    let Some((_, behind)) = text.split_at_checked(MOST) else {
        return marks(text);
    };
    if behind.len() > MOST {
        return None;
    }
    // The two halves have the same marks where they overlap.
    Some(marks(text.first_chunk::<MOST>()?)? & (marks(text.last_chunk::<MOST>()?)? << behind.len() | ((1 << behind.len()) - 1)))
}

/// The same for a text of up to 64 characters without a sign, with its marks.
#[inline]
fn marked_form<const HAS_EXPONENT: bool>(text: &[u8], mut marks: u64) -> Option<DecimalForm> {
    let next = |marks: u64| marks.trailing_zeros() as usize;
    let without_next = |marks: u64| marks & marks.wrapping_sub(1);
    let mut end = next(marks);
    let mut count = end;
    let mut form = DecimalForm::Whole;
    if text.get(end) == Some(&b'.') {
        form = DecimalForm::Pointed;
        marks = without_next(marks);
        end = next(marks);
        count = end - 1;
    }
    if count == 0 {
        return None;
    }
    if end >= text.len() {
        return Some(form);
    }
    if !HAS_EXPONENT || !matches!(text.get(end), Some(b'E' | b'e')) {
        return None;
    }
    marks = without_next(marks);
    let mut start = end + 1;
    if matches!(text.get(start), Some(b'-' | b'+')) {
        marks = without_next(marks);
        start += 1;
    }
    (next(marks) >= text.len() && start < text.len()).then_some(form)
}

/// The same for a text of any length without a sign.
#[inline(never)]
fn long_form<const HAS_EXPONENT: bool>(text: &[u8]) -> Option<DecimalForm> {
    let run_end = |start: usize| text.get(start..).map_or(start, |rest| start + digit_run(rest));
    let mut end = run_end(0);
    let mut count = end;
    let mut form = DecimalForm::Whole;
    if text.get(end) == Some(&b'.') {
        form = DecimalForm::Pointed;
        end = run_end(end + 1);
        count = end - 1;
    }
    if count == 0 {
        return None;
    }
    if HAS_EXPONENT && matches!(text.get(end), Some(b'E' | b'e')) {
        let start = end + 1 + usize::from(matches!(text.get(end + 1), Some(b'-' | b'+')));
        end = run_end(start);
        return (end == text.len() && end > start).then_some(form);
    }
    (end == text.len()).then_some(form)
}
