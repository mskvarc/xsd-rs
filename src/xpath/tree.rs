//! The tree of an expression, in which every name is resolved.
//!
//! No node can exist, so no axis step ever has a value, and nothing after the first step of a path is ever evaluated. The
//! parser checks these parts and leaves them out of the tree.

use crate::xpath::{
    error_code::ErrorCode,
    functions::Function,
    item::{AtomicType, Item},
    operators::{ArithmeticOperator, Relation},
    sequence_type::SequenceType,
};
use alloc::{boxed::Box, vec::Vec};

/// An `Expr` (production 2), or an expression inside one.
#[derive(Debug)]
pub(super) enum Expr {
    /// A literal, or a string literal that is cast to `xs:QName`.
    Constant(Box<Item<'static>>),
    /// A cast that raises this error whenever it is evaluated.
    Raise(ErrorCode),
    /// A `VarRef` (production 44).
    Variable(Variable),
    /// The `.` of a `ContextItemExpr` (production 47).
    ContextItem,
    /// Any `AxisStep` (production 28), and any path that starts with a slash.
    Step,
    /// The first step of a `RelativePathExpr` (production 26) that has several.
    Path(Box<Expr>),
    /// A `FilterExpr` (production 38) with at least one predicate.
    Filter(Box<Filter>),
    /// The operands of the comma. `()` has none.
    Sequence(Vec<Expr>),
    /// The two operands of `to`.
    Range(Box<Operands>),
    /// Arithmetic operators of the same precedence with their operands.
    Arithmetic(Box<Calculation>),
    /// An operand after one or more signs, which come to this one.
    Signed(Sign, Box<Expr>),
    /// The operands of `union`, `|`, `intersect` or `except`. All of them have to be nodes.
    CombinedNodes(Vec<Expr>),
    /// A value comparison, such as `eq`.
    ValueComparison(Relation, Box<Operands>),
    /// A general comparison, such as `=`.
    GeneralComparison(Relation, Box<Operands>),
    /// A node comparison, which is `is`, `<<` or `>>`. Its operands have to be nodes.
    NodeComparison(Box<Operands>),
    /// The operands of `and`.
    And(Vec<Expr>),
    /// The operands of `or`.
    Or(Vec<Expr>),
    /// An `IfExpr` (production 7).
    If(Box<Conditional>),
    /// A `ForExpr` (production 4).
    For(Box<Loop>),
    /// A `QuantifiedExpr` (production 6).
    Quantified(Quantifier, Box<Loop>),
    /// `instance of`.
    InstanceOf(Box<Expr>, SequenceType),
    /// `treat as`.
    TreatAs(Box<Expr>, SequenceType),
    /// `castable as`.
    CastableAs(Box<Expr>, SingleType),
    /// `cast as`, or a constructor function, which means the same.
    CastAs(Box<Expr>, SingleType),
    /// A `FunctionCall` (production 48) with its arguments.
    Call(&'static Function, Vec<Expr>),
}

impl Expr {
    /// `()`. It also takes the place of an expression with an unknown name, which gives no tree in the end.
    pub(super) const EMPTY: Expr = Expr::Sequence(Vec::new());
}

/// The variable that a name refers to.
#[derive(Clone, Copy, Debug)]
pub(super) enum Variable {
    /// A variable of the context, by its index there. `$value` is one.
    Outside(usize),
    /// A variable that `for`, `some` or `every` binds, by the number of variables that are bound around it.
    Inside(usize),
}

/// The two operands of an operator.
#[derive(Debug)]
pub(super) struct Operands {
    /// The operand in front of the operator.
    pub(super) left: Expr,
    /// The operand after the operator.
    pub(super) right: Expr,
}

/// An expression with predicates.
#[derive(Debug)]
pub(super) struct Filter {
    /// The expression whose items are selected.
    pub(super) base: Expr,
    /// The predicates. Each one filters the items that the ones before it have selected.
    pub(super) predicates: Vec<Expr>,
}

/// Arithmetic operators of the same precedence, which are applied from left to right. The whole list is a single level of the
/// tree, however long it is.
#[derive(Debug)]
pub(super) struct Calculation {
    /// The first operand.
    pub(super) first: Expr,
    /// Each operator with the operand after it.
    pub(super) rest: Vec<(ArithmeticOperator, Expr)>,
}

/// The sign that all signs in front of an operand come to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sign {
    /// The operand has to be a number and keeps its value.
    Plus,
    /// The operand is negated.
    Minus,
}

/// A conditional expression. An `if` right after an `else` is another branch, so a chain of them is a single level of the
/// tree.
#[derive(Debug)]
pub(super) struct Conditional {
    /// The tests with their results, in the order of the text.
    pub(super) branches: Vec<Branch>,
    /// The expression after the last `else`.
    pub(super) otherwise: Expr,
}

/// One test of a conditional expression with its result.
#[derive(Debug)]
pub(super) struct Branch {
    /// The expression after `if`.
    pub(super) test: Expr,
    /// The expression after `then`.
    pub(super) result: Expr,
}

/// The variables of a `for`, `some` or `every` with their body. A later variable is a loop inside the earlier ones.
#[derive(Debug)]
pub(super) struct Loop {
    /// The sequence that each variable is bound to.
    pub(super) sources: Vec<Expr>,
    /// The expression after `return` or `satisfies`.
    pub(super) body: Expr,
}

/// How often the test of a quantified expression has to be true.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Quantifier {
    /// `some`. The test has to be true at least once.
    Some,
    /// `every`. The test must never be false.
    Every,
}

/// A `SingleType` (production 49).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SingleType {
    /// The type to cast to.
    pub(super) atomic_type: AtomicType,
    /// The result for the empty sequence.
    pub(super) empty: OnEmpty,
}

/// The result of a cast of the empty sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OnEmpty {
    /// The result is the empty sequence. The `?` after the type says so.
    Keep,
    /// The result is a type error.
    Refuse,
}
