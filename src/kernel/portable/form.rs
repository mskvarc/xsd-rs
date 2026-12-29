//! Texts of a fixed form, one character after the other.

use crate::kernel::form::{Form, Numbers};

/// The portable form of [`numbers`](crate::kernel::form::numbers).
#[inline]
pub(in crate::kernel) fn numbers(text: &[u8; 16], form: &Form) -> Option<Numbers> {
    let mut digits = *text;
    digits.iter_mut().zip(&form.characters).for_each(|(digit, character)| *digit ^= character);
    let mut numbers = digits;
    // Behind the last character nothing starts.
    let units = digits.iter().skip(1).chain(&[0]);
    numbers
        .iter_mut()
        .zip(units)
        .zip(&form.least)
        .for_each(|((number, unit), least)| *number = number.wrapping_mul(10).wrapping_add(*unit).wrapping_sub(*least));
    let is_in_form = digits.iter().zip(&form.most).all(|(digit, most)| digit <= most);
    let is_in_range = numbers.iter().zip(&form.range).all(|(number, range)| number <= range);
    let (halves, _) = numbers.as_chunks::<8>();
    if is_in_form && is_in_range { halves.first_chunk().copied() } else { None }
}

/// The portable form of [`numbers_of_halves`](crate::kernel::form::numbers_of_halves).
#[inline]
pub(in crate::kernel) fn numbers_of_halves(first: [u8; 8], second: [u8; 8], form: &Form) -> Option<Numbers> {
    let mut text = [0; 16];
    text.iter_mut()
        .zip(first.into_iter().chain(second))
        .for_each(|(place, character)| *place = character);
    numbers(&text, form)
}

/// The portable form of [`numbers_of_eight`](crate::kernel::form::numbers_of_eight).
#[inline]
pub(in crate::kernel) fn numbers_of_eight(text: [u8; 8], form: &Form) -> Option<[u8; 8]> {
    numbers_of_halves(text, [0; 8], form).map(|[numbers, _]| numbers)
}
