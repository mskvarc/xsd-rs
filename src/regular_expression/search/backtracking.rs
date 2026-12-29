//! A backtracking matcher for expressions with a back-reference, which no automaton can match.
//!
//! An expression is assembled into a small program, and a loop runs the program. The backtrack stack is on the heap, so
//! neither a deeply nested expression nor a long text can overflow the stack of the thread. Each instruction and each
//! character that is looked at costs one step, which is paid before the work is done. The step also pays for the memory of
//! the entry that it can add to the backtrack stack.

use crate::{
    error::Limit,
    regular_expression::{
        parts::Part,
        search::{
            Captures,
            backtracking::{assembler::assemble, matcher::Matcher, program::Program},
        },
    },
};

mod anchor;
mod assembler;
mod class;
mod matcher;
mod program;

/// A compiled expression with a back-reference.
#[derive(Debug)]
pub(super) struct Backtracker {
    /// The program that the matcher runs.
    program: Program,
}

impl Backtracker {
    /// Assembles the parts of an expression into a program that takes at most `size` bytes.
    pub(super) fn new(parts: &[Part], size: u64) -> Result<Backtracker, Limit> {
        let program = assemble(parts, size)?;
        Ok(Backtracker { program })
    }

    /// The first match that starts at the offset `from` or later, with its capture groups. The error is that the steps run
    /// out.
    pub(super) fn find(&self, text: &str, from: usize, steps: &mut u64) -> Result<Option<Captures>, Limit> {
        let mut matcher = Matcher::new(&self.program, text, steps)?;
        let last_start = if self.program.is_anchored() { 0 } else { text.len() };
        for start in (from..=last_start).filter(|start| text.is_char_boundary(*start)) {
            if let Some(captures) = matcher.match_at(start)? {
                return Ok(Some(captures));
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests;
