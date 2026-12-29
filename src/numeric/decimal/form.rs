//! The two forms of a decimal, of which each value has one.

use crate::{
    canonical_text::write_number,
    kernel::short_text::ShortText,
    numeric::decimal::{
        large::{Large, cmp_magnitudes},
        small::Small,
    },
};
use core::{cmp::Ordering, fmt, str};

/// How a value is held.
///
/// A value that fits the small form never has the large one, so equal values have equal fields.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) enum Form {
    /// A value of at most 2^128 − 1 without its point, with at most 38 digits after the point.
    Small(Small),
    /// Any other value.
    Large(Large),
}

impl Form {
    /// The order of the absolute values.
    pub(super) fn cmp_magnitude(&self, other: &Form) -> Ordering {
        match (self, other) {
            (Form::Small(left), Form::Small(right)) => left.cmp_magnitude(right),
            (Form::Small(left), Form::Large(right)) => cmp_magnitudes(left.magnitude().as_str().as_bytes(), right.magnitude()),
            (Form::Large(left), Form::Small(right)) => cmp_magnitudes(left.magnitude(), right.magnitude().as_str().as_bytes()),
            (Form::Large(left), Form::Large(right)) => cmp_magnitudes(left.magnitude(), right.magnitude()),
        }
    }

    /// The canonical representation of a number of few digits.
    #[inline]
    pub(super) fn short_text(&self) -> Option<ShortText> {
        match self {
            Form::Small(small) => small.short_text(),
            Form::Large(_) => None,
        }
    }

    /// Writes the canonical representation of a number of many digits.
    fn write_long(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Form::Small(small) => write_number(f, small.text().as_str()),
            Form::Large(large) => write_number(f, str::from_utf8(large.signed()).map_err(|_| fmt::Error)?),
        }
    }
}

/// Writes the canonical representation. A width and a fill apply, as for the numbers of Rust.
impl fmt::Display for Form {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.short_text() {
            Some(text) => write_number(f, text.as_str()),
            None => self.write_long(f),
        }
    }
}
