//! The evaluation of function calls (XPath 2.0 section 3.1.5).

use crate::xpath::{
    casts,
    error_code::ErrorCode,
    evaluator::{Evaluation, Outcome},
    failure::Failure,
    functions::{Body, FourArguments, Function, OneArgument, ThreeArguments, TwoArguments, VariadicArguments},
    item::{AtomicType, Item},
    sequence::Sequence,
    sequence_type::{ItemType, Occurrence, SequenceType},
    tree::Expr,
};
use alloc::vec::Vec;

impl<'a> Evaluation<'a> {
    /// Evaluates the arguments of a function and calls it.
    pub(super) fn call(&mut self, function: &'static Function, arguments: &'a [Expr]) -> Outcome<'a> {
        match function.body {
            Body::Zero(body) => body(self),
            Body::One(_, body) => self.call_with_one(body, function, arguments),
            Body::Two(_, body) => self.call_with_two(body, function, arguments),
            Body::Three(_, body) => self.call_with_three(body, function, arguments),
            Body::Four(_, body) => self.call_with_four(body, function, arguments),
            Body::Variadic(_, body) => self.call_variadic(body, function, arguments),
        }
    }

    /// Calls a function of one argument.
    fn call_with_one(&mut self, body: OneArgument, function: &Function, arguments: &'a [Expr]) -> Outcome<'a> {
        self.argument(function, arguments, 0).and_then(|argument| body(self, argument))
    }

    /// Calls a function of two arguments.
    ///
    /// An argument can contain another call, so this frame can be on the stack once for each level of an expression. It is
    /// kept small, and the call with the evaluated arguments has a frame of its own.
    fn call_with_two(&mut self, body: TwoArguments, function: &Function, arguments: &'a [Expr]) -> Outcome<'a> {
        match self.argument(function, arguments, 0) {
            Ok(first) => {
                let second = self.argument(function, arguments, 1);
                body_of_two(self, body, first, second)
            }
            Err(failure) => Err(failure),
        }
    }

    /// Calls a function of three arguments. While they are evaluated, their values are on the heap and not in this frame.
    fn call_with_three(&mut self, body: ThreeArguments, function: &Function, arguments: &'a [Expr]) -> Outcome<'a> {
        let values = self.arguments(function, arguments)?;
        body_of_three(self, body, values)
    }

    /// Calls a function of four arguments. While they are evaluated, their values are on the heap and not in this frame.
    fn call_with_four(&mut self, body: FourArguments, function: &Function, arguments: &'a [Expr]) -> Outcome<'a> {
        let values = self.arguments(function, arguments)?;
        body_of_four(self, body, values)
    }

    /// Calls a function of any number of arguments.
    fn call_variadic(&mut self, body: VariadicArguments, function: &Function, arguments: &'a [Expr]) -> Outcome<'a> {
        let values = self.arguments(function, arguments)?;
        body(self, values)
    }

    /// Evaluates all arguments, and converts each one to the type of its parameter.
    fn arguments(&mut self, function: &Function, arguments: &'a [Expr]) -> Result<Vec<Sequence<'a>>, Failure> {
        let mut values = Vec::with_capacity(arguments.len());
        for index in 0..arguments.len() {
            self.argument(function, arguments, index).map(|value| values.push(value))?;
        }
        Ok(values)
    }

    /// Evaluates the argument at this position, and converts it to the type of its parameter.
    fn argument(&mut self, function: &Function, arguments: &'a [Expr], index: usize) -> Outcome<'a> {
        let value = arguments.get(index).map_or(Ok(Sequence::EMPTY), |argument| self.evaluate(argument));
        value.and_then(|value| self.converted_to(value, function.parameter(index)))
    }

    /// The value of an argument after its conversion to the type of its parameter.
    fn converted_to(&mut self, value: Sequence<'a>, parameter: Option<SequenceType>) -> Outcome<'a> {
        match parameter {
            Some(SequenceType::Items(expected, occurrence)) => self.converted(value, expected, occurrence),
            // Every argument has a parameter, because the parser has looked up the function by the number of arguments. No
            // parameter has the type `empty-sequence()`.
            Some(SequenceType::Empty) | None => Ok(value),
        }
    }

    /// Applies the function conversion rules to a value (section 3.1.5).
    pub(in crate::xpath) fn converted(&mut self, value: Sequence<'a>, expected: ItemType, occurrence: Occurrence) -> Outcome<'a> {
        if !occurrence.allows(value.len()) {
            return Err(ErrorCode::TYPE.into());
        }
        if expected.is_any() || self.is_of_type(&value, SequenceType::Items(expected, Occurrence::ZeroOrMore))? {
            return Ok(value);
        }
        self.budget.allocate_items(value.len())?;
        let mut converted = Sequence::EMPTY;
        for item in value {
            converted.push(self.converted_item(item, expected)?);
        }
        Ok(converted)
    }

    /// Applies the function conversion rules to one item (section 3.1.5).
    fn converted_item(&mut self, item: Item<'a>, expected: ItemType) -> Result<Item<'a>, Failure> {
        if expected.matches(&item) {
            return Ok(item);
        }
        let target = match expected {
            ItemType::Atomic(expected) if item.atomic_type() == AtomicType::UntypedAtomic || item.atomic_type().is_promoted_to(expected) => expected,
            ItemType::Numeric if item.atomic_type() == AtomicType::UntypedAtomic => AtomicType::DOUBLE,
            ItemType::Atomic(_) | ItemType::Numeric | ItemType::Any | ItemType::Node => return Err(ErrorCode::TYPE.into()),
        };
        casts::cast(item, target, &mut self.budget)
    }
}

/// Calls the code of a function of two arguments with their values.
fn body_of_two<'a>(evaluation: &mut Evaluation<'a>, body: TwoArguments, first: Sequence<'a>, second: Outcome<'a>) -> Outcome<'a> {
    second.and_then(|second| body(evaluation, first, second))
}

/// Calls the code of a function of three arguments with their values.
fn body_of_three<'a>(evaluation: &mut Evaluation<'a>, body: ThreeArguments, values: Vec<Sequence<'a>>) -> Outcome<'a> {
    let mut values = values.into_iter();
    // The parser has looked up the function by the number of arguments, so none is missing.
    let mut next = || values.next().unwrap_or(Sequence::EMPTY);
    let (first, second, third) = (next(), next(), next());
    body(evaluation, first, second, third)
}

/// Calls the code of a function of four arguments with their values.
fn body_of_four<'a>(evaluation: &mut Evaluation<'a>, body: FourArguments, values: Vec<Sequence<'a>>) -> Outcome<'a> {
    let mut values = values.into_iter();
    // The parser has looked up the function by the number of arguments, so none is missing.
    let mut next = || values.next().unwrap_or(Sequence::EMPTY);
    let (first, second, third, fourth) = (next(), next(), next(), next());
    body(evaluation, first, second, third, fourth)
}
