//! Valid literals as senders write them.
//!
//! The module of a family has one function for each kind of literal in it. All of them are a [`Generator`], or take a
//! length besides.

pub(crate) mod binary;
pub(crate) mod date_time;
pub(crate) mod duration;
pub(crate) mod name;
pub(crate) mod number;
pub(crate) mod text;

use crate::draw::Draw;

/// The number of literals in every input.
pub(crate) const COUNT: u64 = 2_000;

/// Which spelling of its value a literal is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Spelling {
    /// Mostly the canonical one, and sometimes another.
    AsSent,
    /// The canonical one.
    Canonical,
}

impl Spelling {
    /// Whether the next literal has another spelling than the canonical one, as `percent` of 100 that are sent have.
    pub(crate) fn differs(self, draw: &mut Draw, percent: u64) -> bool {
        self == Spelling::AsSent && draw.chance(percent)
    }
}

/// Makes one literal.
pub(crate) type Generator = fn(&mut Draw, Spelling) -> String;

/// The literals of the input with this name.
///
/// They live until the process ends, so that a result which borrows from a literal has a type of its own.
pub(crate) fn literals(input: &str, mut literal: impl FnMut(&mut Draw) -> String) -> Vec<&'static str> {
    let mut draw = Draw::of(input);
    (0..COUNT).map(|_| &*literal(&mut draw).leak()).collect()
}
