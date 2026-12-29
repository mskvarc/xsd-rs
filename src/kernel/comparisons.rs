//! A class of bytes as comparisons, for a CPU without a lookup and for a class that needs few of them.

use crate::kernel::byte_class::ByteClass;

/// A comparison of a byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Comparison {
    /// Whether it is this byte.
    Is(u8),
    /// Whether it is this byte or a larger one.
    From(u8),
    /// Whether it is this byte or a smaller one.
    UpTo(u8),
    /// Whether it is one of these two bytes or lies between them.
    Between(u8, u8),
    /// The same for the byte with the bit that tells small letters from capital ones, so the range stands for two.
    InEitherCase(u8, u8),
}

impl Comparison {
    /// Whether a byte lies in this range.
    pub(super) const fn of(first: u8, last: u8) -> Comparison {
        match (first, last) {
            (first, last) if first == last => Comparison::Is(first),
            (0, last) => Comparison::UpTo(last),
            (first, u8::MAX) => Comparison::From(first),
            (first, last) => Comparison::Between(first, last),
        }
    }
}

/// What the comparisons find.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Finds {
    /// The bytes of the class.
    Members,
    /// The bytes outside the class.
    Others,
}

/// The bit that tells a small letter from the capital one.
pub(super) const CASE: u8 = 0x20;

/// The most comparisons of a class.
const MOST: usize = 12;

/// The class `C` as comparisons, one of which holds for each byte that they find and none for any other.
#[derive(Clone, Copy, Debug)]
pub(super) struct Comparisons {
    /// The comparisons, and entries without a meaning behind them.
    list: [Comparison; MOST],
    /// The number of them.
    count: usize,
    /// What they find.
    pub(super) finds: Finds,
}

impl Comparisons {
    /// The comparisons for the class or for the bytes outside it, whichever takes fewer instructions.
    pub(super) const fn of<C: ByteClass>() -> Comparisons {
        let (members, others) = (Comparisons::of_members(C::RANGES), Comparisons::of_others(C::RANGES));
        if members.cost() < others.cost() { members } else { others }
    }

    /// The comparisons.
    #[inline]
    pub(super) const fn list(&self) -> &[Comparison] {
        self.list.as_slice().split_at(self.count).0
    }

    /// The number of instructions that they take with SSE2.
    pub(super) const fn cost(&self) -> usize {
        let (mut rest, mut cost) = (self.list.as_slice().split_at(self.count).0, 0);
        while let [first, others @ ..] = rest {
            cost += match (first, self.finds) {
                (Comparison::Is(_), _) => 3,
                // One signed comparison finds what is outside a range.
                (Comparison::From(_) | Comparison::UpTo(_), _) | (Comparison::Between(..), Finds::Members) => 4,
                (Comparison::InEitherCase(..), Finds::Members) | (Comparison::Between(..), Finds::Others) => 5,
                (Comparison::InEitherCase(..), Finds::Others) => 6,
            };
            rest = others;
        }
        cost
    }

    /// No comparison.
    const fn none(finds: Finds) -> Comparisons {
        Comparisons {
            list: [Comparison::Is(0); MOST],
            count: 0,
            finds,
        }
    }

    /// The comparisons that find the bytes of these ranges.
    const fn of_members(all: &[(u8, u8)]) -> Comparisons {
        let (mut comparisons, mut ranges) = (Comparisons::none(Finds::Members), all);
        while let [(first, last), others @ ..] = ranges {
            let (first, last) = (*first, *last);
            // Ranges never touch, so one that has a twin in the other case lies within 32 bytes, all of the same case.
            if !has_range(all, first ^ CASE, last ^ CASE) {
                comparisons.push(Comparison::of(first, last));
            } else if first & CASE == 0 {
                comparisons.push(Comparison::InEitherCase(first | CASE, last | CASE));
            }
            ranges = others;
        }
        comparisons
    }

    /// The comparisons that find the bytes between these ranges, before the first one and behind the last one.
    const fn of_others(mut ranges: &[(u8, u8)]) -> Comparisons {
        let (mut comparisons, mut next) = (Comparisons::none(Finds::Others), 0);
        while let [(first, last), others @ ..] = ranges {
            assert!(next < *first, "the ranges are in ascending order and never touch");
            comparisons.push(Comparison::of(next, *first - 1));
            if *last == u8::MAX {
                return comparisons;
            }
            next = *last + 1;
            ranges = others;
        }
        comparisons.push(Comparison::of(next, u8::MAX));
        comparisons
    }

    /// Adds a comparison.
    const fn push(&mut self, comparison: Comparison) {
        assert!(self.count < MOST, "the class needs too many comparisons");
        if let Some(entry) = self.list.as_mut_slice().split_at_mut(self.count).1.first_mut() {
            *entry = comparison;
        }
        self.count += 1;
    }
}

/// Whether this is one of the ranges.
const fn has_range(mut ranges: &[(u8, u8)], first: u8, last: u8) -> bool {
    while let [(next_first, next_last), others @ ..] = ranges {
        if *next_first == first && *next_last == last {
            return true;
        }
        ranges = others;
    }
    false
}
