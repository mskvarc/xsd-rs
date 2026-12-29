//! The decimals of any size.

use crate::scan::find;
use alloc::boxed::Box;
use core::cmp::Ordering;

/// The canonical representation of a number that does not fit a [`Small`](super::small::Small).
///
/// Each number has one canonical representation, so two equal numbers have equal texts.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct Large(Box<[u8]>);

impl Large {
    /// The value of the digits before the point, which start with no zero, and of those after it, which end in none.
    pub(super) fn from_digits(negative: bool, integer: &[u8], fraction: &[u8]) -> Large {
        debug_assert_ne!(integer.first(), Some(&b'0'), "the digits before the point start with a zero");
        debug_assert_ne!(fraction.last(), Some(&b'0'), "the digits after the point end in a zero");
        let sign: &[u8] = if negative { b"-" } else { b"" };
        let integer = if integer.is_empty() { b"0" } else { integer };
        let point: &[u8] = if fraction.is_empty() { b"" } else { b"." };
        Large([sign, integer, point, fraction].concat().into_boxed_slice())
    }

    /// The value with the other sign.
    #[cfg(feature = "assertions")]
    pub(super) fn negated(&self) -> Large {
        let sign: &[u8] = if self.is_negative() { b"" } else { b"-" };
        Large([sign, self.magnitude()].concat().into_boxed_slice())
    }

    /// Whether the value is below zero.
    pub(super) fn is_negative(&self) -> bool {
        self.0.starts_with(b"-")
    }

    /// The canonical representation.
    pub(super) fn signed(&self) -> &[u8] {
        &self.0
    }

    /// The canonical representation without the sign.
    pub(super) fn magnitude(&self) -> &[u8] {
        self.0.strip_prefix(b"-").unwrap_or(&self.0)
    }

    /// The number of digits after the point.
    pub(super) fn fraction_digits(&self) -> usize {
        let magnitude = self.magnitude();
        // The point itself is one character of the rest.
        (magnitude.len() - integer_digits(magnitude)).saturating_sub(1)
    }

    /// The number of digits, without the zero that stands alone before a point.
    pub(super) fn total_digits(&self) -> usize {
        let magnitude = self.magnitude();
        let integer = if magnitude.starts_with(b"0") { 0 } else { integer_digits(magnitude) };
        integer + self.fraction_digits()
    }
}

/// The number of digits before the point in a canonical representation without a sign.
fn integer_digits(magnitude: &[u8]) -> usize {
    find(magnitude, |byte| byte == b'.')
}

/// The order of two canonical representations without a sign.
pub(super) fn cmp_magnitudes(left: &[u8], right: &[u8]) -> Ordering {
    // With as many digits before the point the points stand below each other. The end of a text and a point come before
    // every digit, so the order of the bytes is that of the numbers.
    integer_digits(left).cmp(&integer_digits(right)).then_with(|| left.cmp(right))
}
