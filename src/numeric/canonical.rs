//! Which numerals are the canonical representation of an exact number (XSD 1.1 Part 2 section E.1).

use crate::{
    kernel::{
        number::whole::{self, Whole},
        number_form::{self, DecimalForm},
    },
    scan::numeral::{self, DecimalNumeral, IntegerNumeral, Sign, U64_DIGITS},
};

/// The integer of up to 19 digits of which `literal` is the canonical representation.
#[inline]
pub(super) fn canonical_integer(literal: &str) -> Option<Whole> {
    let is_canonical = match literal.as_bytes() {
        [b'-', first, ..] => *first != b'0',
        [b'0', others @ ..] => others.is_empty(),
        [first, ..] => *first != b'+',
        [] => false,
    };
    whole::integer(literal.as_bytes()).filter(|_| is_canonical)
}

/// Whether `literal` is the canonical representation of an integer.
#[inline]
pub(super) fn is_canonical_integer(literal: &str) -> bool {
    canonical_integer(literal).is_some() || is_canonical_long(literal)
}

/// Whether `literal` is the canonical representation of an integer of more digits than a word has.
#[inline(never)]
fn is_canonical_long(literal: &str) -> bool {
    literal.len() > U64_DIGITS && numeral::integer(literal).is_ok_and(|numeral| numeral.is_canonical(literal))
}

/// Whether `literal` is the canonical representation of a decimal number.
#[inline]
pub(super) fn is_canonical_decimal(literal: &str) -> bool {
    let Some(form) = number_form::decimal_form(literal.as_bytes()) else {
        return numeral::decimal(literal).is_ok_and(|numeral| numeral.is_canonical(literal));
    };
    match (literal.strip_prefix('-').unwrap_or(literal).as_bytes(), form) {
        // Zero has no sign.
        ([b'0'], DecimalForm::Whole) => literal.len() == 1,
        ([b'1'..=b'9', ..], DecimalForm::Whole) => true,
        // The point is there for a digit behind it, and the last one is not zero.
        ([b'0', b'.', .., last] | [b'1'..=b'9', .., last], DecimalForm::Pointed) => matches!(last, b'1'..=b'9'),
        (_, DecimalForm::Whole | DecimalForm::Pointed) => false,
    }
}

impl IntegerNumeral<'_> {
    /// Whether `literal`, which the numeral is read from, is the canonical representation of an integer.
    #[inline]
    fn is_canonical(&self, literal: &str) -> bool {
        match (self.sign, self.digits) {
            (Sign::Plus, [b'0', _, ..]) | (Sign::Minus, [b'0', ..]) => false,
            // The literal is longer with a `+`.
            (Sign::Plus, digits) => digits.len() == literal.len(),
            (Sign::Minus, _) => true,
        }
    }
}

impl DecimalNumeral<'_> {
    /// Whether `literal`, which the numeral is read from, is the canonical representation of a decimal number.
    #[inline]
    fn is_canonical(&self, literal: &str) -> bool {
        let sign = usize::from(self.sign == Sign::Minus);
        match (self.integer, self.fraction) {
            ([] | [b'0', _, ..], _) | (_, [.., b'0']) => false,
            // Zero has no sign. The literal is longer with a `+` or with a point behind the digits.
            ([b'0'], []) => literal.len() == 1,
            (integer, []) => literal.len() == sign + integer.len(),
            (integer, fraction) => literal.len() == sign + integer.len() + 1 + fraction.len(),
        }
    }
}
