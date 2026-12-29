//! The equality of the durations that have a number of seconds, and the hash that goes with it.
//!
//! Both are written by hand. A derive has a branch behind each part, and a search meets pairs that differ in any of them.

use crate::temporal::duration::{DayTimeDuration, Duration, usual_form::Numbers};
use core::hash::{Hash, Hasher};

/// Whether all parts of two durations are equal, which are the sign, the months, the digits of the seconds and their point.
#[inline]
fn are_equal<V: Numbers>(one: &V, other: &V) -> bool {
    let (sign, months, seconds) = one.parts();
    let (other_sign, other_months, other_seconds) = other.parts();
    // Each term is zero where the two parts are equal, and one comparison asks about all of them.
    let small = (months ^ other_months) | u64::from(sign != other_sign) | u64::from(seconds.scale() ^ other_seconds.scale());
    u128::from(small) | (seconds.mantissa() ^ other_seconds.mantissa()) == 0
}

/// Writes the equality and the hash of each type.
macro_rules! equality {
    ($($type:ident)*) => {
        $(
            impl PartialEq for $type {
                #[inline]
                fn eq(&self, other: &$type) -> bool {
                    are_equal(&self.0, &other.0)
                }
            }

            impl Eq for $type {}

            /// Equal durations have the same fields, so the hash of the fields goes with the equality.
            impl Hash for $type {
                fn hash<H: Hasher>(&self, state: &mut H) {
                    self.0.hash(state);
                }
            }
        )*
    };
}

equality! { Duration DayTimeDuration }

#[cfg(test)]
mod tests;
