//! The evaluator, which computes the value of an expression within a budget (XPath 2.0 sections 2.2.3.2 and 3).

use crate::{
    Value,
    error::Limit,
    xpath::{
        Expression,
        budget::Budget,
        casts,
        dynamic_context::DynamicContext,
        error_code::ErrorCode,
        failure::Failure,
        item::{AtomicType, Item},
        operators::{
            self,
            ArithmeticOperator,
            numeric::{self, Number},
        },
        patterns::Patterns,
        sequence::{IntegerRange, Sequence},
        sequence_type::{ItemType, Occurrence},
        tree::{Calculation, Conditional, Expr, Operands, Sign, Variable},
    },
};
use alloc::vec::Vec;
use core::cmp::Ordering;

mod call;
mod comparison;
mod filter;
mod repetition;
mod type_expression;

/// The context item of an axis step is not a node.
const NO_CONTEXT_NODE: ErrorCode = ErrorCode::new(*b"XPTY0020");
/// A step in front of the last one returns an atomic value.
const NO_NODE_IN_PATH: ErrorCode = ErrorCode::new(*b"XPTY0019");
/// A sequence has no effective boolean value (XQuery 1.0 and XPath 2.0 Functions and Operators appendix C).
const NO_BOOLEAN_VALUE: ErrorCode = ErrorCode::new(*b"FORG0006");

/// The result of evaluating an expression.
pub(super) type Outcome<'a> = Result<Sequence<'a>, Failure>;

/// The state of one evaluation (XPath 2.0 section 2.1.2).
#[derive(Debug)]
pub(super) struct Evaluation<'a> {
    /// The expression that is evaluated.
    pub(super) expression: &'a Expression,
    /// The input of the evaluation.
    pub(super) context: DynamicContext<'a>,
    /// The items that `for`, `some` and `every` have bound, from the outermost to the innermost.
    bound: Vec<Item<'a>>,
    /// The focus of each predicate that is being evaluated, from the outermost to the innermost.
    foci: Vec<Focus<'a>>,
    /// The work that the evaluation may still do.
    budget: Budget,
    /// The regular expressions that the evaluation has compiled.
    pub(super) patterns: Patterns,
}

/// The focus of a predicate, which is the context item with its position (section 2.1.2).
#[derive(Clone, Debug)]
struct Focus<'a> {
    /// The context item.
    item: Item<'a>,
    /// The context position, counted from 1.
    position: u128,
    /// The context size.
    size: u128,
    /// Whether the predicate has used the item or its position. If not, its value is the same for every item. The size does
    /// not matter for this, because all items have the same one.
    is_used: bool,
}

impl<'a> Evaluation<'a> {
    /// An evaluation that has not started yet.
    pub(super) fn new(expression: &'a Expression, context: DynamicContext<'a>) -> Evaluation<'a> {
        Evaluation {
            expression,
            context,
            bound: Vec::new(),
            foci: Vec::new(),
            budget: Budget::new(context.limits),
            patterns: Patterns::default(),
        }
    }

    /// Evaluates the whole expression.
    pub(super) fn value(&mut self) -> Outcome<'a> {
        self.evaluate(&self.expression.tree)
    }

    /// The work that the evaluation may still do.
    pub(super) fn budget(&mut self) -> &mut Budget {
        &mut self.budget
    }

    /// The current focus. The error is that no predicate is being evaluated.
    fn focus(&self) -> Result<&Focus<'a>, Failure> {
        self.foci.last().ok_or(ErrorCode::NO_CONTEXT.into())
    }

    /// The current focus, for a use of the item or its position.
    fn focus_on_item(&mut self) -> Result<&Focus<'a>, Failure> {
        let focus = self.foci.last_mut().ok_or(ErrorCode::NO_CONTEXT)?;
        focus.is_used = true;
        Ok(focus)
    }

    /// The context item.
    pub(super) fn context_item(&mut self) -> Result<Item<'a>, Failure> {
        self.focus_on_item().map(|focus| focus.item.clone())
    }

    /// The context position, counted from 1.
    pub(super) fn context_position(&mut self) -> Result<u128, Failure> {
        self.focus_on_item().map(|focus| focus.position)
    }

    /// The context size.
    pub(super) fn context_size(&self) -> Result<u128, Failure> {
        self.focus().map(|focus| focus.size)
    }

    /// The value of the expression `.`.
    fn context_item_alone(&mut self) -> Outcome<'a> {
        self.context_item().map(Sequence::from)
    }

    /// Evaluates an expression and pays one step for it.
    ///
    /// The method recurses for the operands of the expression, and the parser has limited the depth. Every function between
    /// two levels keeps its stack frame as small as it can. In a build without optimization `?` keeps three copies of the
    /// value on the frame. `and_then` moves the value into another frame, which is gone before the next level.
    fn evaluate(&mut self, expr: &'a Expr) -> Outcome<'a> {
        match self.budget.step() {
            Ok(()) => self.value_of(expr),
            Err(limit) => Err(limit.into()),
        }
    }

    /// Evaluates an expression after its step has been paid. Every level has a frame of this method on the stack, so each
    /// kind of expression has a method of its own and this one keeps no values.
    fn value_of(&mut self, expr: &'a Expr) -> Outcome<'a> {
        match expr {
            Expr::Constant(item) => literal(Ok(item)),
            Expr::Raise(code) => literal(Err(*code)),
            Expr::Variable(variable) => self.variable(*variable),
            Expr::ContextItem => self.context_item_alone(),
            Expr::Step => self.step(),
            Expr::Path(first) => self.path(first),
            Expr::Filter(filter) => self.filter(filter),
            Expr::Sequence(operands) => self.sequence(operands),
            Expr::Range(operands) => self.range(operands),
            Expr::Arithmetic(calculation) => self.arithmetic(calculation),
            Expr::Signed(sign, operand) => self.signed(*sign, operand),
            Expr::CombinedNodes(operands) => self.combined_nodes(operands),
            Expr::ValueComparison(relation, operands) => self.value_comparison(*relation, operands),
            Expr::GeneralComparison(relation, operands) => self.general_comparison(*relation, operands),
            Expr::NodeComparison(operands) => self.node_comparison(operands),
            Expr::And(operands) => self.logical(operands, false),
            Expr::Or(operands) => self.logical(operands, true),
            Expr::If(conditional) => self.conditional(conditional),
            Expr::For(repeated) => self.for_expression(repeated),
            Expr::Quantified(quantifier, repeated) => self.quantified(*quantifier, repeated),
            Expr::InstanceOf(operand, expected) => self.instance_of(operand, *expected),
            Expr::TreatAs(operand, expected) => self.treat_as(operand, *expected),
            Expr::CastableAs(operand, target) => self.castable_as(operand, *target),
            Expr::CastAs(operand, target) => self.cast_as(operand, *target),
            Expr::Call(function, arguments) => self.call(function, arguments),
        }
    }

    /// The value of a variable.
    fn variable(&self, variable: Variable) -> Outcome<'a> {
        // The parser has resolved every variable, so none is missing here. This is the error for a variable without a value.
        match variable {
            Variable::Outside(index) => self.context.variables.get(index).map(Sequence::reborrow),
            Variable::Inside(index) => self.bound.get(index).cloned().map(Sequence::from),
        }
        .ok_or(ErrorCode::NO_CONTEXT.into())
    }

    /// The error of an axis step, and of a path that starts with a slash. Both need a node as the context item.
    fn step(&self) -> Outcome<'a> {
        self.focus()?;
        Err(NO_CONTEXT_NODE.into())
    }

    /// Evaluates a path of several steps. The steps after the first one have no node to start from, so only an empty first
    /// step has a value.
    fn path(&mut self, first: &'a Expr) -> Outcome<'a> {
        if self.evaluate(first)?.is_empty() {
            Ok(Sequence::EMPTY)
        } else {
            Err(NO_NODE_IN_PATH.into())
        }
    }

    /// Evaluates the comma, which joins the items of all operands (section 3.3.1).
    fn sequence(&mut self, operands: &'a [Expr]) -> Outcome<'a> {
        let mut result = Sequence::EMPTY;
        for operand in operands {
            let items = self.evaluate(operand)?;
            self.append(&mut result, items)?;
        }
        Ok(result)
    }

    /// Adds items to a sequence, and pays for the memory that they take there.
    fn append(&mut self, sequence: &mut Sequence<'a>, items: Sequence<'a>) -> Result<(), Failure> {
        // An empty sequence is replaced by the new one, which costs nothing. A range only needs memory for its items once
        // other items join them.
        if !sequence.is_empty() {
            self.budget.allocate_items(sequence.unallocated_items().saturating_add(items.len()))?;
        }
        sequence.append(items);
        Ok(())
    }

    /// Evaluates `to` (section 3.3.1).
    fn range(&mut self, operands: &'a Operands) -> Outcome<'a> {
        let first = self.bound_of_range(&operands.left)?;
        let last = self.bound_of_range(&operands.right)?;
        self.integers(first, last)
    }

    /// The integers from `first` to `last`. The result is empty when one of them is missing, or when `first` is greater than
    /// `last`.
    fn integers(&mut self, first: Option<Item<'a>>, last: Option<Item<'a>>) -> Outcome<'a> {
        let (Some(first), Some(last)) = (first, last) else {
            return Ok(Sequence::EMPTY);
        };
        let (start, end) = (Number::of(&first).ok_or(ErrorCode::TYPE)?, Number::of(&last).ok_or(ErrorCode::TYPE)?);
        let in_128_bits = start.as_integer().zip(end.as_integer());
        if let Some(range) = in_128_bits.and_then(|(first, last)| IntegerRange::new(first, last)) {
            return Ok(Sequence::Range(range));
        }
        match numeric::order(start, end, &mut self.budget)? {
            Some(Ordering::Less) => Err(Limit::AssertionDigits.into()),
            Some(Ordering::Equal) => Ok(first.with_type(AtomicType::INTEGER).into()),
            Some(Ordering::Greater) | None => Ok(Sequence::EMPTY),
        }
    }

    /// Evaluates an operand of `to`, and converts it like an argument of the type `xs:integer?`.
    fn bound_of_range(&mut self, operand: &'a Expr) -> Result<Option<Item<'a>>, Failure> {
        self.evaluate(operand).and_then(|value| self.as_bound_of_range(value))
    }

    /// The value of an operand of `to` as at most one integer.
    fn as_bound_of_range(&mut self, value: Sequence<'a>) -> Result<Option<Item<'a>>, Failure> {
        self.converted(value, ItemType::Atomic(AtomicType::INTEGER), Occurrence::ZeroOrOne)?
            .at_most_one()
    }

    /// Evaluates arithmetic operators from left to right (section 3.4).
    fn arithmetic(&mut self, calculation: &'a Calculation) -> Outcome<'a> {
        let Some(mut result) = self.arithmetic_operand(&calculation.first)? else {
            return Ok(Sequence::EMPTY);
        };
        for (operator, operand) in &calculation.rest {
            let Some(operand) = self.arithmetic_operand(operand)? else {
                return Ok(Sequence::EMPTY);
            };
            result = self.calculate(*operator, &result, &operand)?;
        }
        Ok(result.into())
    }

    /// Applies an arithmetic operator to two values.
    pub(super) fn calculate(&mut self, operator: ArithmeticOperator, left: &Item<'_>, right: &Item<'_>) -> Result<Item<'a>, Failure> {
        operators::arithmetic(operator, left, right, self.context.clock.implicit_timezone, &mut self.budget)
    }

    /// Evaluates an operand of an arithmetic operator. `None` stands for the empty sequence.
    fn arithmetic_operand(&mut self, operand: &'a Expr) -> Result<Option<Item<'a>>, Failure> {
        self.evaluate(operand).and_then(|value| self.as_arithmetic_operand(value))
    }

    /// The value of an operand as at most one item. An `xs:untypedAtomic` is cast to `xs:double` (section 3.4).
    fn as_arithmetic_operand(&mut self, value: Sequence<'a>) -> Result<Option<Item<'a>>, Failure> {
        match value.at_most_one()? {
            Some(item) if item.atomic_type() == AtomicType::UntypedAtomic => casts::cast(item, AtomicType::DOUBLE, &mut self.budget).map(Some),
            item => Ok(item),
        }
    }

    /// Evaluates an operand after a sign.
    fn signed(&mut self, sign: Sign, operand: &'a Expr) -> Outcome<'a> {
        self.arithmetic_operand(operand).and_then(|operand| self.with_sign(sign, operand))
    }

    /// The number of an operand with this sign in front of it. The empty sequence stays empty.
    fn with_sign(&mut self, sign: Sign, operand: Option<Item<'a>>) -> Outcome<'a> {
        let Some(operand) = operand else {
            return Ok(Sequence::EMPTY);
        };
        let number = Number::of(&operand).ok_or(ErrorCode::TYPE)?;
        numeric::signed(sign, number, &mut self.budget).map(Sequence::from)
    }

    /// Evaluates `union`, `intersect` and `except` (section 3.3.3). No node exists, so every operand has to be empty.
    fn combined_nodes(&mut self, operands: &'a [Expr]) -> Outcome<'a> {
        for operand in operands {
            if !self.evaluate(operand)?.is_empty() {
                return Err(ErrorCode::TYPE.into());
            }
        }
        Ok(Sequence::EMPTY)
    }

    /// Evaluates `and` or `or` (section 3.6). The result is `decisive` as soon as one operand is, which is false for `and`
    /// and true for `or`.
    fn logical(&mut self, operands: &'a [Expr], decisive: bool) -> Outcome<'a> {
        for operand in operands {
            if self.truth(operand)? == decisive {
                return Ok(decisive.into());
            }
        }
        Ok((!decisive).into())
    }

    /// Evaluates an expression and returns its effective boolean value.
    pub(super) fn truth(&mut self, expr: &'a Expr) -> Result<bool, Failure> {
        self.evaluate(expr).and_then(|value| effective_boolean_value(&value))
    }

    /// Evaluates the branch that the tests of a conditional expression choose (section 3.8).
    fn conditional(&mut self, conditional: &'a Conditional) -> Outcome<'a> {
        for branch in &conditional.branches {
            if self.truth(&branch.test)? {
                return self.evaluate(&branch.result);
            }
        }
        self.evaluate(&conditional.otherwise)
    }
}

/// The value of a literal, or the error of a string literal that cannot be cast to `xs:QName`.
fn literal<'a>(literal: Result<&'a Item<'static>, ErrorCode>) -> Outcome<'a> {
    let item = literal?;
    Ok(item.reborrow().into())
}

/// The effective boolean value of a sequence (section 2.4.3).
pub(super) fn effective_boolean_value(sequence: &Sequence<'_>) -> Result<bool, Failure> {
    // Nearly every condition is a single item, so this path avoids the iterator.
    if let Sequence::AtMostOne(Some(item)) = sequence {
        return truth_of_item(item);
    }
    let mut items = sequence.iter();
    let Some(first) = items.next() else { return Ok(false) };
    if items.next().is_some() {
        return Err(NO_BOOLEAN_VALUE.into());
    }
    truth_of_item(&first)
}

/// The effective boolean value of a single item.
fn truth_of_item(item: &Item<'_>) -> Result<bool, Failure> {
    if let Value::Boolean(truth) = item.value() {
        return Ok(*truth);
    }
    let of_text = item.as_text().map(|text| !text.is_empty());
    let of_number = || Number::of(item).map(|number| !number.is_zero_or_nan());
    of_text.or_else(of_number).ok_or(NO_BOOLEAN_VALUE.into())
}
