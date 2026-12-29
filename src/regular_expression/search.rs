//! The regular expressions of XPath, which are unanchored and find matches inside a text (XQuery 1.0 and XPath 2.0 Functions
//! and Operators section 7.6).

use crate::{
    error::Limit,
    regular_expression::{
        compiler::Translation,
        dialect::{Flags, UnknownBlocks},
        fault::Refusal,
        parser::{self, MAX_NESTING},
        parts::{GroupKind, Part, Parts},
        search::{backtracking::Backtracker, reach::Reach},
    },
};
use alloc::{borrow::Cow, string::ToString, vec::Vec};
use core::ops::Range;
use regex::bytes::{Regex, RegexBuilder};

mod backtracking;
pub(crate) mod reach;

/// The byte to append to a text that ends with a line feed before an expression with line anchors is searched for in it. It
/// never occurs in UTF-8.
const END_SENTINEL: u8 = 0xFF;

/// A compiled regular expression of XPath.
#[derive(Debug)]
pub(crate) struct Search {
    /// The engine that finds the matches.
    engine: Engine,
    /// The number of capture groups. The whole match is not among them.
    groups: usize,
    /// The size that the caller allowed for the compiled form, in bytes.
    size: u64,
}

/// The engine that runs an expression. The back-references decide which one it is.
#[derive(Debug)]
enum Engine {
    /// The crate `regex`, for an expression without a back-reference. One search takes time linear in the length of the text.
    Automaton {
        /// The compiled form.
        regex: Regex,
        /// Whether the expression has an anchor that matches at the start or the end of a line.
        has_line_anchors: bool,
        /// How far a search reads past the end of the match that it returns.
        reach: Reach,
    },
    /// The backtracking matcher of this crate, for an expression with a back-reference. It pays for each of its steps.
    Backtracking(Backtracker),
}

/// A text prepared for a search.
pub(crate) struct Haystack<'t> {
    /// The text itself, which the backtracking matcher reads.
    text: &'t str,
    /// The bytes that the crate `regex` reads. They are the text, with [`END_SENTINEL`] after it when the search needs that.
    bytes: Cow<'t, [u8]>,
}

/// The byte ranges of a match and of its capture groups. The range at index 0 is the whole match, and a group that did not
/// take part in the match has `None`.
pub(crate) type Captures = Vec<Option<Range<usize>>>;

impl Search {
    /// Compiles an expression whose compiled form may take `size` bytes. At most `nesting` groups and character classes may
    /// be open at once.
    pub(crate) fn new(expression: &str, flags: Flags, size: u64, nesting: usize) -> Result<Search, Refusal> {
        let mut parts = Parts::new(size, nesting.min(MAX_NESTING));
        let read = parser::parse(expression, flags.into(), UnknownBlocks::MatchEverything, &mut parts);
        read.map_err(|fault| Refusal::Fault { branch: 0, fault })?;
        let compiled_size = parts.compiled_size();
        let (parts, _unknown_blocks) = parts.finish()?;
        let has = |is_wanted: fn(&Part) -> bool| parts.iter().any(is_wanted);
        let groups = parts.iter().filter(|part| **part == Part::StartGroup(GroupKind::Capturing)).count();
        let engine = if has(|part| matches!(part, Part::BackReference(_, _))) {
            Engine::Backtracking(Backtracker::new(&parts, compiled_size)?)
        } else {
            Engine::Automaton {
                has_line_anchors: has(|part| matches!(part, Part::StartOfLine | Part::EndOfLine)),
                reach: Reach::of(&parts),
                regex: compile(parts, compiled_size)?,
            }
        };
        Ok(Search { engine, groups, size })
    }

    /// The number of capture groups in the expression.
    pub(crate) fn groups(&self) -> usize {
        self.groups
    }

    /// The size that the caller allowed for the compiled form, in bytes. The time for each byte of a text grows with it.
    pub(crate) fn size(&self) -> u64 {
        self.size
    }

    /// How far a search can read past the end of the match that it returns without paying for it. The backtracking matcher
    /// pays for everything that it reads, so its reach is 0.
    pub(crate) fn reach(&self) -> Reach {
        match &self.engine {
            Engine::Automaton { reach, .. } => *reach,
            Engine::Backtracking(_) => Reach::Bytes(0),
        }
    }

    /// Whether [`haystack`](Search::haystack) has to copy this text, because the search needs a byte after its end.
    pub(crate) fn copies(&self, text: &str) -> bool {
        match &self.engine {
            Engine::Automaton { has_line_anchors, .. } => *has_line_anchors && text.ends_with('\n'),
            Engine::Backtracking(_) => false,
        }
    }

    /// Prepares a text for searches with this expression.
    pub(crate) fn haystack<'t>(&self, text: &'t str) -> Haystack<'t> {
        let bytes = if self.copies(text) {
            let mut bytes = Vec::with_capacity(text.len() + 1);
            bytes.extend_from_slice(text.as_bytes());
            bytes.push(END_SENTINEL);
            Cow::Owned(bytes)
        } else {
            Cow::Borrowed(text.as_bytes())
        };
        Haystack { text, bytes }
    }

    /// Whether the expression matches anywhere in the text. The backtracking matcher takes its steps from `steps`, and the
    /// error is that too few of them are left.
    pub(crate) fn is_match(&self, haystack: &Haystack<'_>, steps: &mut u64) -> Result<bool, Limit> {
        match &self.engine {
            Engine::Automaton { regex, .. } => Ok(regex.is_match(&haystack.bytes)),
            Engine::Backtracking(backtracker) => Ok(backtracker.find(haystack.text, 0, steps)?.is_some()),
        }
    }

    /// The byte range of the first match that starts at the offset `from` or later. The backtracking matcher takes its steps
    /// from `steps`, and the error is that too few of them are left.
    pub(crate) fn find(&self, haystack: &Haystack<'_>, from: usize, steps: &mut u64) -> Result<Option<Range<usize>>, Limit> {
        match &self.engine {
            Engine::Automaton { regex, .. } => Ok(regex.find_at(&haystack.bytes, from).map(|found| found.range())),
            Engine::Backtracking(backtracker) => {
                let captures = backtracker.find(haystack.text, from, steps)?;
                Ok(captures.and_then(|captures| captures.into_iter().next().flatten()))
            }
        }
    }

    /// The first match that starts at the offset `from` or later, with its capture groups. The backtracking matcher takes its
    /// steps from `steps`, and the error is that too few of them are left.
    pub(crate) fn captures(&self, haystack: &Haystack<'_>, from: usize, steps: &mut u64) -> Result<Option<Captures>, Limit> {
        match &self.engine {
            Engine::Automaton { regex, .. } => {
                let captures = regex.captures_at(&haystack.bytes, from);
                Ok(captures.map(|captures| captures.iter().map(|group| group.map(|group| group.range())).collect()))
            }
            Engine::Backtracking(backtracker) => backtracker.find(haystack.text, from, steps),
        }
    }
}

/// Compiles an unanchored expression without back-references, which is searched for in the bytes of a text. The compiled form
/// takes at most `size` bytes.
fn compile(parts: Vec<Part>, size: u64) -> Result<Regex, Limit> {
    let pattern = Translation::new(&parts).to_string();
    drop(parts);
    let mut builder = RegexBuilder::new(&pattern);
    builder.size_limit(usize::try_from(size).unwrap_or(usize::MAX));
    builder.nest_limit(u32::MAX);
    builder.build().map_err(|_| Limit::PatternSize)
}

/// Splits the last unit off a list of parts, for a caller that walks through the list backwards.
///
/// A unit is a whole character class expression, or any other single part. Returns the last part of the unit, all parts of
/// the unit and the parts in front of it. Returns `None` for an empty list.
pub(super) fn split_last_unit(parts: &[Part]) -> Option<(Part, &[Part], &[Part])> {
    let mut open_classes = 0_usize;
    let start = parts.iter().rposition(|part| {
        if *part == Part::EndClass {
            open_classes += 1;
        } else if matches!(part, Part::StartClass(_)) {
            open_classes = open_classes.saturating_sub(1);
        }
        open_classes == 0
    });
    let (before, unit) = parts.split_at_checked(start?)?;
    Some((*parts.last()?, unit, before))
}

#[cfg(test)]
mod tests;
