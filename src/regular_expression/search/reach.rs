//! How far a search with the crate `regex` reads past the end of the match that it returns.
//!
//! # The problem
//!
//! `fn:replace` and `fn:tokenize` run a series of searches through a text. Each search starts where the last match ended. So
//! whatever a search has read past the end of its match is read again by the next one.
//!
//! The crate `regex` runs all threads of an expression side by side. They have priorities, in the order in which a
//! backtracking matcher would try them. When a thread matches, only the threads of a lower priority are dropped. A thread of
//! a higher priority can still match, and then its match wins. So the search reads on until all of these have matched or
//! died.
//!
//! Take the expression `a.*b|a` and the text `aaaa`. In the first search the thread of the second branch matches the first
//! `a`. The thread of the first branch has a higher priority. It waits in `.*` for a `b` and reads the text to its end. No
//! `b` comes, so the match is the first `a`, and the search has read four characters to find it. The second search starts at
//! the second `a` and reads three characters, and the third search reads two. The time for the whole series grows with the
//! square of the length of the text.
//!
//! So the caller pays for each search by how far it can read past its match, and [`Reach`] is a bound for that. It would be
//! safe to charge the rest of the text every time. But then ordinary expressions such as `\s*,\s*` would use up the budget on
//! texts that take almost no time to search. This module finds the expressions whose series of searches takes linear time.
//!
//! # Harmless threads
//!
//! A thread outside every unbounded loop dies soon. It reads at most as many bytes as the longest match has, and this number
//! is the bound. A thread in an unbounded loop can live up to the end of the text. It is harmless in three cases.
//!
//! - Nothing has to follow the loop, as in `a.*`. The thread matches after each character, so everything that it reads
//!   belongs to the match.
//! - Every match goes through the loop and through what follows it, as in `a.*b`. Suppose that a thread of the first search
//!   still waits in `.*` when the second match reaches its `b`. This thread would take the same `b`, and the first match
//!   would have been longer. So the thread has died before, and the first search has not read past the end of the second
//!   match. Each byte is read about twice.
//! - The loop is delimited, as both loops in `"[^"]*"|'[^']*'` are. A match of one branch can overtake a thread that waits in
//!   the other one. But no two searches read the same byte in the same loop, as [`WaitingLoops`] explains.
//!
//! In every other case the reach is the rest of the text. Either a match can bypass the loop, as in `a.*b|a`, `a(.*b)?` and
//! `(a.*b)+`. Or an iteration of the loop has several characters, as in `(ab)*c`. A thread can then be in the middle of an
//! iteration while a later match is at the start of one, so the thread does not find what that match finds.
//!
//! # The analysis
//!
//! The parts of the expression are read from the last one to the first. So everything that follows a loop is known when the
//! loop is reached. A [`Fragment`] sums up what has been read, and it grows by one part, group or branch at a time.

use crate::regular_expression::{
    parts::{Part, Quantifier},
    search::{
        reach::waiting_loops::{WaitingLoops, is_delimiter},
        split_last_unit,
    },
};
use alloc::vec::Vec;
use core::mem;

mod waiting_loops;

/// The most bytes that one character takes in UTF-8.
const MAX_CHARACTER_BYTES: u64 = 4;

/// A bound for the bytes that a search reads past the end of its match. It holds for a series of searches, each of which
/// starts where the last match ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reach {
    /// The search reads at most this many bytes past its match.
    ///
    /// Two kinds of bytes are not counted, because all searches through a text together read them only a few times. The first
    /// kind lies before the end of the next match. The second kind is read in a delimited loop.
    Bytes(usize),
    /// The search can read everything up to the end of the text. This happens with `a.*b|a` when no `b` follows.
    RestOfText,
}

/// What the analysis knows about a fragment of the expression, which is one part, one group or several of them in a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fragment<'p> {
    /// The largest number of bytes that a match of the fragment has. An unbounded loop counts with the iterations that it
    /// must have, and with at least one.
    max_bytes: u64,
    /// The number of characters in every match of the fragment. `None` when it differs from match to match.
    fixed_length: Option<u64>,
    /// Whether the fragment matches the empty text at every position. An anchor does not, because it only matches at some
    /// positions.
    is_nullable: bool,
    /// Whether every match of the fragment is a single character.
    is_single_character: bool,
    /// The character, set or class that the fragment consists of, either once or in an unbounded loop. `None` for every other
    /// fragment.
    class: Option<&'p [Part]>,
    /// The unbounded loops after which the match of the fragment can end at once.
    trailing_loops: TrailingLoops,
    /// The unbounded loops after which something else in the fragment has to match.
    waiting_loops: WaitingLoops<'p>,
}

/// The unbounded loops after which the match of a fragment can end at once, by what an iteration matches. A later variant is
/// harder to bound than an earlier one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum TrailingLoops {
    /// There is no such loop.
    None,
    /// An iteration of each of the loops is a single character. So all threads in a loop are in the same state.
    SingleCharacter,
    /// An iteration of at least one of the loops is something else. So two threads in it can be at different places of an
    /// iteration.
    Group,
}

/// A group whose closing parenthesis has been read and whose opening one has not. The whole expression counts as one too.
struct OpenGroup<'p> {
    /// The current branch from its end up to the part that was read last.
    branch: Fragment<'p>,
    /// All branches after the current one, combined. `None` when the current branch is the last one of the group.
    later_branches: Option<Fragment<'p>>,
}

impl Reach {
    /// The reach of the searches with an expression that has no back-reference.
    pub(super) fn of(parts: &[Part]) -> Reach {
        let bound = max_bytes_past_match(parts);
        bound.map_or(Reach::RestOfText, |bytes| Reach::Bytes(usize::try_from(bytes).unwrap_or(usize::MAX)))
    }
}

/// Analyses a whole expression and returns the number for [`Reach::Bytes`]. `None` stands for [`Reach::RestOfText`].
fn max_bytes_past_match(parts: &[Part]) -> Option<u64> {
    let mut group = OpenGroup::EMPTY;
    let mut enclosing_groups = Vec::new();
    // A quantifier is read before the atom that it repeats. That of a group has to wait for the start of the group.
    let mut quantifier = None;
    let mut group_quantifiers = Vec::new();
    let mut rest = parts;
    while let Some((part, unit, before)) = split_last_unit(rest) {
        rest = before;
        let atom = match part {
            Part::Quantifier(found) => {
                quantifier = Some(found);
                continue;
            }
            Part::EndGroup => {
                enclosing_groups.push(mem::replace(&mut group, OpenGroup::EMPTY));
                group_quantifiers.push(quantifier.take());
                continue;
            }
            Part::Alternation => {
                group.later_branches = Some(group.combined()?);
                group.branch = Fragment::EMPTY;
                continue;
            }
            Part::StartGroup(_) => {
                let atom = mem::replace(&mut group, enclosing_groups.pop()?).combined()?;
                quantifier = group_quantifiers.pop()?;
                atom
            }
            Part::Character(character) => Fragment::character(character.len_utf8() as u64, unit),
            Part::Set(_) | Part::StartClass(_) | Part::Range(_, _) | Part::EndCharacterGroup | Part::Subtraction | Part::EndClass => {
                Fragment::character(MAX_CHARACTER_BYTES, unit)
            }
            Part::StartOfText | Part::EndOfText | Part::StartOfLine | Part::EndOfLine | Part::BackReference(_, _) => Fragment::ANCHOR,
        };
        let piece = quantifier.take().map_or(Some(atom), |quantifier| atom.repeated(quantifier))?;
        group.branch = piece.then(group.branch)?;
    }
    group.combined().map(|whole| whole.max_bytes)
}

impl<'p> OpenGroup<'p> {
    /// A group of which only the closing parenthesis has been read.
    const EMPTY: OpenGroup<'p> = OpenGroup {
        branch: Fragment::EMPTY,
        later_branches: None,
    };

    /// The alternation of all branches read so far, as one fragment. `None` when a thread in one branch can live up to the
    /// end of the text while matches take another branch.
    fn combined(&self) -> Option<Fragment<'p>> {
        let Some(later) = self.later_branches else { return Some(self.branch) };
        Some(Fragment {
            max_bytes: self.branch.max_bytes.max(later.max_bytes),
            fixed_length: self.branch.fixed_length.filter(|length| later.fixed_length == Some(*length)),
            is_nullable: self.branch.is_nullable || later.is_nullable,
            is_single_character: self.branch.is_single_character && later.is_single_character,
            class: None,
            trailing_loops: self.branch.trailing_loops.max(later.trailing_loops),
            waiting_loops: WaitingLoops::bypassed(self.branch.waiting_loops.delimited()? + later.waiting_loops.delimited()?)?,
        })
    }
}

impl<'p> Fragment<'p> {
    /// The empty fragment, which matches the empty text everywhere.
    const EMPTY: Fragment<'p> = Fragment {
        max_bytes: 0,
        fixed_length: Some(0),
        is_nullable: true,
        is_single_character: false,
        class: None,
        trailing_loops: TrailingLoops::None,
        waiting_loops: WaitingLoops::None,
    };

    /// An anchor, which matches the empty text only at some positions.
    const ANCHOR: Fragment<'p> = Fragment {
        is_nullable: false,
        ..Fragment::EMPTY
    };

    /// A character, a set or a class outside a loop. Each character that it matches has at most `max_bytes` bytes.
    fn character(max_bytes: u64, class: &'p [Part]) -> Fragment<'p> {
        Fragment {
            max_bytes,
            fixed_length: Some(1),
            is_nullable: false,
            is_single_character: true,
            class: Some(class),
            ..Fragment::EMPTY
        }
    }

    /// This fragment with another one after it. `None` when a thread in one of its loops can live up to the end of the text
    /// while later matches are found.
    fn then(self, next: Fragment<'p>) -> Option<Fragment<'p>> {
        if self == Fragment::EMPTY {
            return Some(next);
        }
        if next == Fragment::EMPTY {
            return Some(self);
        }
        // The loops at the end of this fragment wait for the next one, unless that one can match the empty text.
        let has_to_wait = !next.is_nullable && self.trailing_loops != TrailingLoops::None;
        if has_to_wait && self.trailing_loops == TrailingLoops::Group {
            return None;
        }
        Some(Fragment {
            max_bytes: self.max_bytes.saturating_add(next.max_bytes),
            fixed_length: self.fixed_length.zip(next.fixed_length).and_then(|(own, others)| own.checked_add(others)),
            is_nullable: self.is_nullable && next.is_nullable,
            is_single_character: false,
            class: None,
            trailing_loops: if has_to_wait {
                next.trailing_loops
            } else {
                self.trailing_loops.max(next.trailing_loops)
            },
            waiting_loops: if has_to_wait {
                self.loops_waiting_for(next)?
            } else {
                self.loops_in_front_of(next.waiting_loops)?
            },
        })
    }

    /// The waiting loops of this fragment and the next one together, when the trailing loops of this fragment start to wait
    /// for the next one. `None` when a match can bypass one of these loops and still has to go through another one.
    fn loops_waiting_for(self, next: Fragment<'p>) -> Option<WaitingLoops<'p>> {
        match (self.class, self.waiting_loops, next.waiting_loops) {
            (Some(class), WaitingLoops::None, WaitingLoops::None) => Some(WaitingLoops::AtStart(class)),
            (_, WaitingLoops::Bypassed(_), _) | (_, _, WaitingLoops::Bypassed(_)) => None,
            (_, _, _) => Some(WaitingLoops::Mandatory),
        }
    }

    /// The waiting loops of this fragment and those after it together, when no loop starts to wait between the two. `None`
    /// when a match can bypass one of these loops and the loop is not delimited any more, or another one is mandatory.
    fn loops_in_front_of(self, next: WaitingLoops<'p>) -> Option<WaitingLoops<'p>> {
        let is_delimiter_of = |repeated| {
            self.class
                .is_some_and(|class| self.trailing_loops == TrailingLoops::None && is_delimiter(class, repeated))
        };
        match (self.waiting_loops, next) {
            (own, WaitingLoops::None) => Some(own),
            (WaitingLoops::None, WaitingLoops::AtStart(repeated)) if is_delimiter_of(repeated) => Some(WaitingLoops::Delimited),
            (WaitingLoops::None, WaitingLoops::Delimited | WaitingLoops::Bypassed(_)) if self.fixed_length.is_some() => Some(next),
            (WaitingLoops::Bypassed(_), _) | (_, WaitingLoops::Bypassed(_)) => None,
            (_, _) => Some(WaitingLoops::Mandatory),
        }
    }

    /// This fragment with a quantifier. `None` when a thread in one iteration can live up to the end of the text while
    /// matches have another number of iterations.
    fn repeated(self, quantifier: Quantifier) -> Option<Fragment<'p>> {
        match (quantifier.minimum, quantifier.maximum) {
            (_, Some(0)) => return Some(Fragment::EMPTY),
            (1, Some(1)) => return Some(self),
            (_, _) => {}
        }
        let is_exact = quantifier.maximum == Some(quantifier.minimum);
        let waiting_loops = if quantifier.maximum == Some(1) {
            // A match without the only iteration bypasses the loops in it, as if it took another branch.
            WaitingLoops::bypassed(self.waiting_loops.delimited()?)?
        } else if self.waiting_loops != WaitingLoops::None && !is_exact {
            return None;
        } else if quantifier.minimum > 1 {
            // The mandatory iterations are copies of the fragment in a row. Two of them show whether a trailing loop of one
            // copy has to wait for the next copy.
            self.then(self)?.waiting_loops
        } else {
            self.waiting_loops
        };
        let count = quantifier.maximum.unwrap_or(quantifier.minimum.max(1));
        Some(Fragment {
            max_bytes: self.max_bytes.saturating_mul(u64::from(count)),
            fixed_length: self.fixed_length.filter(|_| is_exact).and_then(|length| length.checked_mul(u64::from(count))),
            is_nullable: self.is_nullable || quantifier.minimum == 0,
            is_single_character: false,
            class: self.class.filter(|_| self.is_single_character && quantifier.maximum.is_none()),
            trailing_loops: match (quantifier.maximum, self.is_single_character) {
                (Some(_), _) => self.trailing_loops,
                (None, true) => TrailingLoops::SingleCharacter,
                (None, false) => TrailingLoops::Group,
            },
            waiting_loops,
        })
    }
}

#[cfg(test)]
mod tests;
