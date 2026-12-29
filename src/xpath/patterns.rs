//! A cache for the compiled regular expressions of an XPath expression.

use crate::{
    error::Limit,
    regular_expression::{dialect::Flags, fault::Refusal, search::Search},
};
use alloc::{string::String, sync::Arc, vec::Vec};

/// The limit for the size of the compiled form in the first attempt, in bytes.
const FIRST_SIZE: u64 = 16 << 10;

/// The factor by which the limit grows from one attempt to the next.
const GROWTH: u64 = 4;

/// The largest number of groups and character classes that may be open at once in a regular expression that is compiled
/// during the evaluation.
///
/// The compiler of the crate `regex` recurses for each of them, on top of the levels that the test, the lists and the unions
/// already have on the stack. In a build without optimization it takes at most 461 KiB for this number.
pub(super) const MAX_NESTING_WHILE_EVALUATED: usize = 12;

/// A cache of compiled regular expressions.
///
/// Compiling a regular expression takes far longer than a search with it. So the parser compiles the ones that string
/// literals give, and an evaluation keeps the others that it has compiled.
#[derive(Debug, Default)]
pub(super) struct Patterns {
    /// Each regular expression with its flags and its compiled form.
    compiled: Vec<(String, Flags, Arc<Search>)>,
    /// The sum of the sizes that were allowed for these compiled forms, in bytes.
    size: u64,
}

impl Patterns {
    /// The compiled form of a regular expression with these flags. `None` when the cache does not have it.
    pub(super) fn find(&self, pattern: &str, flags: Flags) -> Option<Arc<Search>> {
        let mut compiled = self.compiled.iter();
        let found = compiled.find(|(text, text_flags, _)| *text_flags == flags && text == pattern);
        found.map(|(_, _, search)| Arc::clone(search))
    }

    /// The number of regular expressions in the cache.
    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.compiled.len()
    }

    /// Adds a compiled regular expression. When all of them would take more than `limit` bytes together, the others are
    /// dropped.
    pub(super) fn add(&mut self, pattern: &str, flags: Flags, search: Search, limit: u64) -> Arc<Search> {
        self.size += search.size();
        if self.size > limit {
            self.compiled.clear();
            self.size = search.size();
        }
        let search = Arc::new(search);
        self.compiled.push((pattern.into(), flags, Arc::clone(&search)));
        search
    }

    /// Compiles a regular expression before anything is evaluated, unless all of them would take more than `limit` bytes
    /// together.
    ///
    /// A failure is not reported. The evaluation compiles again what is missing here, so a syntax error only matters when the
    /// call is evaluated.
    pub(super) fn prepare(&mut self, pattern: &str, letters: &str, limit: u64) {
        let Ok(flags) = letters.parse::<Flags>() else { return };
        let left = limit.saturating_sub(self.size);
        if left == 0 || self.find(pattern, flags).is_some() {
            return;
        }
        match compile(pattern, flags, left, usize::MAX, |_| Ok(())) {
            Ok(search) => {
                self.add(pattern, flags, search, limit);
            }
            // The limit counts as used up. Otherwise a long list of expressions that are too large would take a long time.
            Err(Refusal::Limit(Limit::PatternSize)) => self.size = limit,
            Err(Refusal::Limit(_) | Refusal::Fault { .. }) => {}
        }
    }
}

/// Compiles a regular expression whose compiled form may take `limit` bytes. At most `nesting` groups and character classes
/// may be open at once.
///
/// The work and the memory grow with the size that is allowed. So the first attempt allows a small size, and each further one
/// allows more. `charge` is called with the size before each attempt.
pub(super) fn compile(pattern: &str, flags: Flags, limit: u64, nesting: usize, mut charge: impl FnMut(u64) -> Result<(), Limit>) -> Result<Search, Refusal> {
    let mut size = FIRST_SIZE;
    loop {
        let allowed = size.min(limit);
        charge(allowed)?;
        match Search::new(pattern, flags, allowed, nesting) {
            Err(Refusal::Limit(Limit::PatternSize)) if allowed < limit => size = size.saturating_mul(GROWTH),
            outcome => return outcome,
        }
    }
}
