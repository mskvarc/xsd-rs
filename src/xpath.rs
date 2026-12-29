//! The XPath 2.0 of assertions. An assertion on a simple type sees atomic values and no nodes (XSD 1.1 Part 2 section
//! 4.3.13).
//!
//! The edition is XML Path Language (XPath) 2.0 (Second Edition). An [`Expression`] is parsed once, and all of its names are
//! resolved then. It is evaluated for each value within a budget. The parser accepts every kind of expression, those on nodes
//! included. No node exists, so evaluating one of these gives the empty sequence or an error.

use crate::{
    Value,
    definition::Limits,
    xpath::{
        dynamic_context::DynamicContext,
        evaluator::{Evaluation, effective_boolean_value},
        failure::Failure,
        fault::Refusal,
        patterns::Patterns,
        program::Program,
        sequence::Sequence,
        static_context::StaticContext,
        tree::Expr,
    },
};
use alloc::string::String;
use core::fmt;

mod budget;
mod casts;
pub(crate) mod clock;
pub(crate) mod dynamic_context;
pub(crate) mod error_code;
mod evaluator;
pub(crate) mod failure;
pub(crate) mod fault;
mod functions;
mod item;
mod lexer;
mod operators;
mod parser;
mod patterns;
mod program;
pub(crate) mod sequence;
mod sequence_type;
pub(crate) mod static_context;
mod tree;

/// The largest number of levels in the tree of an expression. Each expression that is an operand or an argument of another
/// one is a level, and parentheses add none.
///
/// The lists and the unions around an assertion are on the stack together with its test. So the levels of all three together
/// have this limit as well.
///
/// The evaluator recurses for each level and takes up to 2.3 KiB of the stack for it in a build without optimization, and a
/// list or a union takes up to 2.8 KiB. A function can compile a regular expression at the deepest level, which takes up to
/// 461 KiB more. The main thread of a program on Windows has 1 MiB, and all of this leaves more than a quarter to the caller.
pub(crate) const MAX_NESTING: usize = 64;

/// A parsed XPath expression whose names are resolved.
pub(crate) struct Expression {
    /// The tree of the expression.
    tree: Expr,
    /// The number of levels in the tree, at most [`MAX_NESTING`].
    height: usize,
    /// The regular expressions that string literals give, in their compiled form.
    patterns: Patterns,
    /// The base URI of the static context.
    base_uri: Option<String>,
    /// The same test in a shorter form, when it only calculates with integers.
    program: Option<Program>,
}

impl Expression {
    /// Parses an expression. The error is a syntax error, a name that the static context does not have, or an exceeded limit.
    pub(crate) fn new(text: &str, context: StaticContext<'_>) -> Result<Expression, Refusal> {
        parser::parse(text, context)
    }

    /// The number of levels that the evaluation can add to the stack, at most [`MAX_NESTING`].
    pub(crate) fn height(&self) -> usize {
        self.height
    }

    /// Whether the expression holds when `$value` has these items, for a test that only calculates with small integers. `None` leaves
    /// the answer to [`holds`](Expression::holds), which takes much longer and knows every error.
    pub(crate) fn holds_at_once(&self, items: &[Value], limits: &Limits) -> Option<bool> {
        self.program.as_ref()?.holds(items, limits)
    }

    /// Evaluates the expression and returns the effective boolean value of the result.
    pub(crate) fn holds(&self, context: DynamicContext<'_>) -> Result<bool, Failure> {
        effective_boolean_value(&self.evaluate(context)?)
    }

    /// Evaluates the expression.
    fn evaluate<'a>(&'a self, context: DynamicContext<'a>) -> Result<Sequence<'a>, Failure> {
        Evaluation::new(self, context).value()
    }
}

/// Leaves the tree out. The definition that holds an expression also holds its text.
impl fmt::Debug for Expression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Expression").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
