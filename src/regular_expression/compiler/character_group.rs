//! The character group of a class, collected first and then written in the syntax of the crate `regex`.

use crate::regular_expression::parts::{Members, Set, Sign};
use alloc::{collections::BTreeSet, vec::Vec};
use core::{fmt, iter};

/// A character group, with every repeated member dropped.
///
/// The crate `regex` merges each set of a class into the union of all sets before it, which takes time in proportion to that
/// union. So a repeated category is dropped here, and the ranges are sorted and merged. The time then grows with the number
/// of members and not with its square.
#[derive(Debug)]
pub(super) struct CharacterGroup {
    /// Whether the group has its members or all other characters.
    sign: Sign,
    /// The members given as ranges of a first and a last character, in any order. They can overlap.
    ranges: Vec<(char, char)>,
    /// The general categories whose characters are members.
    categories: BTreeSet<&'static str>,
    /// Lists of general categories, one for each escape such as `\w` or `\P{L}`. The characters outside all categories of a
    /// list are members.
    complements: BTreeSet<&'static [&'static str]>,
}

impl CharacterGroup {
    /// An empty group with this sign.
    pub(super) fn new(sign: Sign) -> CharacterGroup {
        CharacterGroup {
            sign,
            ranges: Vec::new(),
            categories: BTreeSet::new(),
            complements: BTreeSet::new(),
        }
    }

    /// Adds the characters from `first` to `last`.
    pub(super) fn add_range(&mut self, first: char, last: char) {
        self.ranges.push((first, last));
    }

    /// Adds the characters of a set, which is an escape or the wildcard.
    pub(super) fn add_set(&mut self, set: Set) {
        match (set.members, set.sign) {
            (Members::Ranges(ranges), Sign::Positive) => self.ranges.extend_from_slice(ranges),
            (Members::Ranges(ranges), Sign::Negative) => self.ranges.extend(complement(&merged(ranges.to_vec()))),
            (Members::Categories(categories), Sign::Positive) => self.categories.extend(categories),
            (Members::Categories(categories), Sign::Negative) => {
                self.complements.insert(categories);
            }
        }
    }

    /// Writes the group as one set in brackets.
    pub(super) fn write(self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.sign {
            Sign::Positive => self.write_members(f),
            Sign::Negative => write_complement(f, |f| self.write_members(f)),
        }
    }

    /// Writes the members as one set in brackets, without regard to the sign of the group.
    fn write_members(self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.ranges.is_empty() && self.categories.is_empty() && self.complements.is_empty() {
            // The crate `regex` refuses empty brackets, so the empty set is written as the complement of everything.
            return f.write_str(r"[^\x{0}-\x{10ffff}]");
        }
        f.write_str("[")?;
        for (first, last) in merged(self.ranges) {
            write_character(first, f)?;
            if first < last {
                f.write_str("-")?;
                write_character(last, f)?;
            }
        }
        write_categories(self.categories, f)?;
        for categories in self.complements {
            write_complement(f, |f| {
                f.write_str("[")?;
                write_categories(categories.iter().copied(), f)?;
                f.write_str("]")
            })?;
        }
        f.write_str("]")
    }
}

/// Writes a character so that it stands for itself. Everything but letters and digits of ASCII is written as a code point.
pub(super) fn write_character(character: char, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    if character.is_ascii_alphanumeric() {
        fmt::Display::fmt(&character, f)
    } else {
        write!(f, r"\x{{{:x}}}", u32::from(character))
    }
}

/// Writes each general category as an escape such as `\p{Lu}`. The caller writes the brackets around them.
fn write_categories(categories: impl IntoIterator<Item = &'static str>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    categories.into_iter().try_for_each(|category| write!(f, r"\p{{{category}}}"))
}

/// Writes the complement of the set that `write_set` writes, as the difference between all characters and that set.
///
/// `[^...]` would be shorter, but the crate `regex-syntax` 0.8.12 gets it wrong when one range ends at U+D7FF and another one
/// starts at U+E000. Between the two are only surrogates, which are not characters. The negated class then contains both
/// U+D7FF and U+E000.
fn write_complement(f: &mut fmt::Formatter<'_>, write_set: impl FnOnce(&mut fmt::Formatter<'_>) -> fmt::Result) -> fmt::Result {
    f.write_str(r"[\x{0}-\x{10ffff}--")?;
    write_set(f)?;
    f.write_str("]")
}

/// Sorts ranges and merges those that overlap.
fn merged(mut ranges: Vec<(char, char)>) -> Vec<(char, char)> {
    ranges.sort_unstable();
    ranges.dedup_by(|(first, last), (_, previous_last)| {
        let overlaps = first <= previous_last;
        if overlaps {
            *previous_last = (*previous_last).max(*last);
        }
        overlaps
    });
    ranges
}

/// The gaps between sorted ranges that do not overlap, including those before the first range and after the last one.
fn complement(ranges: &[(char, char)]) -> impl Iterator<Item = (char, char)> {
    let after = ranges.iter().map(|(_, last)| (*last..=char::MAX).nth(1));
    let before = ranges.iter().map(|(first, _)| ('\0'..*first).next_back());
    let gaps = iter::once(Some('\0')).chain(after).zip(before.chain([Some(char::MAX)]));
    gaps.filter_map(|(first, last)| first.zip(last)).filter(|(first, last)| first <= last)
}
