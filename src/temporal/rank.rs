//! Whole numbers in the order of the dates and times, and in that of the durations.
//!
//! Two values that lie far enough apart have the order of their ranks. So a comparison with a limit is one of whole numbers for
//! nearly every value.

use crate::temporal::timeline::Place;

/// The rank of a value. A value never comes before one of a lower rank, as far as the two have an order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rank {
    /// Twice the seconds, and one more where there is a fraction. So an even rank belongs to one value of a kind alone.
    pub(crate) number: i64,
    /// The kind of the value. It is 0 or 1, for a date or time without an offset or with one, and for a duration without months or
    /// with some.
    pub(crate) kind: usize,
}

/// A value with which others are compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Limit {
    /// Its rank.
    pub(crate) rank: i64,
    /// The distance of the ranks beyond which their order is that of the values, for a value of each kind. It is 0 where two
    /// values with one even rank are equal.
    pub(crate) distances: [i64; 2],
}

/// The distance of a date or time without an offset and one with an offset, which is 14 hours.
const WIDEST_OFFSET: i64 = 2 * 14 * 3600;

impl Place {
    /// The rank of the place.
    #[inline]
    pub(crate) fn rank(&self) -> Rank {
        let (seconds, nanosecond) = self.instant();
        Rank {
            number: 2 * seconds + i64::from(nanosecond > 0),
            kind: usize::from(self.has_offset()),
        }
    }

    /// The place as a limit.
    pub(crate) fn limit(&self) -> Limit {
        let Rank { number, kind } = self.rank();
        Limit {
            rank: number,
            distances: if kind == 0 { [0, WIDEST_OFFSET] } else { [WIDEST_OFFSET, 0] },
        }
    }
}
