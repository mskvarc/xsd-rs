//! One call on one input.

use crate::{failure::Failure, instrument::Load, literals::COUNT};
use std::{fmt::Display, hint::black_box, time::Instant};

/// A call that is measured on the literals of one input.
pub(crate) struct Row {
    /// The call.
    pub(crate) operation: &'static str,
    /// The input. Two calls on the same literals have the same one.
    pub(crate) input: String,
    /// Makes the input, checks that the call accepts all of it, and makes the call this many times on each literal.
    run: Box<dyn Fn(u64) -> Result<Load, Failure>>,
}

/// Makes the call on every item, and lets the compiler assume nothing about the item and the result.
#[inline(never)]
fn pass<P, R>(items: &[P], call: &impl Fn(&P) -> R) {
    for item in items {
        black_box(call(black_box(item)));
    }
}

impl Row {
    /// The row for `call` on the items that `make` makes, [`COUNT`] of them. Making them is no part of the cost.
    pub(crate) fn new<P, R, E: Display>(
        operation: &'static str,
        input: impl Into<String>,
        make: impl Fn() -> Vec<P> + 'static,
        call: impl Fn(&P) -> Result<R, E> + 'static,
    ) -> Row {
        let run = move |passes| {
            let items = make();
            if let Some(error) = items.iter().find_map(|item| call(item).err()) {
                return Err(Failure::Refused(error.to_string()));
            }
            let start = Instant::now();
            for _ in 0..passes {
                pass(&items, &call);
            }
            Ok(Load {
                items: items.len(),
                time: start.elapsed(),
            })
        };
        Row {
            operation,
            input: input.into(),
            run: Box::new(run),
        }
    }

    /// The row of a loop that does nothing. Its cost is taken from that of every other row.
    pub(crate) fn empty() -> Row {
        Row::new("empty", "loop", || (0..COUNT).collect(), |_| Ok::<(), Failure>(()))
    }

    /// Makes the call `passes` times on each literal.
    pub(crate) fn run(&self, passes: u64) -> Result<Load, Failure> {
        (self.run)(passes)
    }

    /// Whether the words that a user typed pick this row. No word picks all of them.
    pub(crate) fn is_picked(&self, words: &[String]) -> bool {
        words.is_empty() || words.iter().any(|word| self.input.contains(word) || self.operation.contains(word))
    }
}
