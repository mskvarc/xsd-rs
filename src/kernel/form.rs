//! Texts of a fixed form that write numbers of two digits, such as a date and a time of day.

use crate::kernel::target;

/// A form of sixteen characters. Each of them is a digit or one certain character, and two digits write a number in a range.
///
/// All four arrays have an element for each character.
pub(crate) struct Form {
    /// The characters, with a `0` for each digit.
    pub(crate) characters: [u8; 16],
    /// The largest number that the character can write, 9 for a digit and 0 for every other character.
    pub(crate) most: [u8; 16],
    /// The least number that can start at the character, 0 where none starts.
    pub(crate) least: [u8; 16],
    /// The largest number that can start at the character, less the least one. It is 255 where none starts.
    pub(crate) range: [u8; 16],
}

/// The answer has an element for each character in two halves. Where a number starts, the element is that number less the least
/// one of the form. Every other element has no meaning.
pub(crate) type Numbers = [[u8; 8]; 2];

/// The numbers of two digits in a text of `form`. `None` when the text differs from the form or a number is out of its range.
#[inline]
pub(crate) fn numbers(text: &[u8; 16], form: &Form) -> Option<Numbers> {
    target::form::numbers(text, form)
}

/// The numbers of two digits in the two halves of a text of `form`, as [`numbers`] has them for a text in one piece.
#[inline]
pub(crate) fn numbers_of_halves(first: [u8; 8], second: [u8; 8], form: &Form) -> Option<Numbers> {
    target::form::numbers_of_halves(first, second, form)
}

/// The numbers of two digits in a text of eight characters, which `form` has in its first half. Its second half is of zeros, but
/// for `range`, which is 255.
#[inline]
pub(crate) fn numbers_of_eight(text: [u8; 8], form: &Form) -> Option<[u8; 8]> {
    target::form::numbers_of_eight(text, form)
}
