//! The regular expressions of XSD 1.1 Part 2 appendix G and of XPath.
//!
//! One parser reads both languages, because XPath adds little to the language of XSD. It turns an expression into a flat list
//! of parts and reports the position of every syntax error. A compiler writes the parts in the syntax of the crate `regex`,
//! which does the matching. For a short expression and a short text of ASCII, a small automaton of this crate answers first.
//! The expression as written is never handed to the crate `regex`, because the same characters mean different things there.
//! Only XPath has back-references, which `regex` does not support. An expression with one runs on a backtracking matcher of
//! this crate.
//!
//! The Unicode blocks come from a table of this crate, which has version 16.0.0. The general categories come from the tables
//! of the crate `regex`. The two versions agree today, and a later release of `regex` can bring a newer one.

use crate::regular_expression::{
    compiler::Compiled,
    dialect::{Dialect, UnknownBlocks},
    fault::Refusal,
    parser::MAX_NESTING,
    parts::{Part, Parts},
};
use alloc::{string::String, sync::Arc, vec::Vec};

mod ascii_automaton;
mod blocks;
mod case_variant;
mod compiler;
pub(crate) mod dialect;
pub(crate) mod fault;
mod parser;
mod parts;
#[cfg(feature = "assertions")]
pub(crate) mod search;

/// A compiled regular expression of XSD. A clone shares the compiled form and allocates nothing.
#[derive(Clone, Debug)]
pub(crate) struct RegularExpression {
    /// The compiled form behind a shared pointer. A clone of a `Regex` itself would start with an empty cache and fill it
    /// again at its first match.
    compiled: Arc<Compiled>,
}

impl RegularExpression {
    /// Compiles an expression that matches whatever one of `branches` matches. Also returns the names of the blocks in it
    /// that this crate does not know.
    ///
    /// Each branch has to be a complete expression, so a branch cannot close a group that another one opens. A syntax error
    /// names its branch and its position there.
    ///
    /// The compiled form takes at most `size` bytes. The peak of the memory while it is compiled is a few times as large.
    pub(crate) fn new<'e>(
        branches: impl IntoIterator<Item = &'e str>,
        unknown_blocks: UnknownBlocks,
        size: u64,
    ) -> Result<(RegularExpression, Vec<String>), Refusal> {
        let mut parts = Parts::new(size, MAX_NESTING);
        for (index, branch) in branches.into_iter().enumerate() {
            if index > 0 {
                parts.push(Part::Alternation);
            }
            let read = parser::parse(branch, Dialect::Xsd, unknown_blocks, &mut parts);
            read.map_err(|fault| Refusal::Fault { branch: index, fault })?;
        }
        let size = parts.compiled_size();
        let (parts, unknown_blocks) = parts.finish()?;
        let compiled = Arc::new(compiler::compile(parts, size)?);
        Ok((RegularExpression { compiled }, unknown_blocks))
    }

    /// Whether the expression matches the whole text.
    pub(crate) fn matches(&self, text: &str) -> bool {
        self.compiled.matches(text)
    }
}

#[cfg(test)]
pub(crate) mod tests;
