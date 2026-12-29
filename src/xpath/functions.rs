//! The functions of XQuery 1.0 and XPath 2.0 Functions and Operators.
//!
//! Each file below this one holds the functions of a few sections, with a table of its own. The evaluator converts the
//! arguments of a call to the types of the parameters first, so a function never sees another type.

use crate::{
    Datatype,
    xpath::{
        evaluator::{Evaluation, Outcome},
        sequence::Sequence,
        sequence_type::{ItemType, SequenceType},
    },
};
use alloc::vec::Vec;
use core::fmt;

mod accessors;
mod aggregates;
mod booleans;
mod collation;
mod context;
mod dates;
mod distinct;
mod durations;
mod errors;
pub(super) mod matching;
mod names;
mod nodes;
mod numbers;
mod positions;
mod sequences;
mod strings;
mod substrings;
mod uris;

/// The namespace of the functions. A function name without a prefix is in this namespace as well.
pub(super) const NAMESPACE: &str = "http://www.w3.org/2005/xpath-functions";

/// `item()*`.
const ITEMS: SequenceType = SequenceType::any(ItemType::Any);

/// `node()?`.
const OPTIONAL_NODE: SequenceType = SequenceType::optional(ItemType::Node);

/// `xs:string`.
const STRING: SequenceType = SequenceType::one(ItemType::of(Datatype::String));

/// `xs:string?`.
const OPTIONAL_STRING: SequenceType = SequenceType::optional(ItemType::of(Datatype::String));

/// `xs:string*`.
const STRINGS: SequenceType = SequenceType::any(ItemType::of(Datatype::String));

/// `xs:double`.
const DOUBLE: SequenceType = SequenceType::one(ItemType::of(Datatype::Double));

/// `xs:QName?`.
const OPTIONAL_NAME: SequenceType = SequenceType::optional(ItemType::of(Datatype::QName));

/// `xs:anyAtomicType?`.
const OPTIONAL_VALUE: SequenceType = SequenceType::optional(ItemType::ANY_ATOMIC);

/// `xs:anyAtomicType*`.
const VALUES: SequenceType = SequenceType::any(ItemType::ANY_ATOMIC);

/// The tables of all functions, one for each file.
pub(super) static TABLES: [&[Function]; 15] = [
    accessors::FUNCTIONS,
    aggregates::FUNCTIONS,
    booleans::FUNCTIONS,
    context::FUNCTIONS,
    dates::FUNCTIONS,
    durations::FUNCTIONS,
    errors::FUNCTIONS,
    matching::FUNCTIONS,
    names::FUNCTIONS,
    nodes::FUNCTIONS,
    numbers::FUNCTIONS,
    sequences::FUNCTIONS,
    strings::FUNCTIONS,
    substrings::FUNCTIONS,
    uris::FUNCTIONS,
];

/// One signature of a function. A function with optional arguments has one for each number of arguments.
pub(super) struct Function {
    /// The local part of the name.
    pub(super) name: &'static str,
    /// The types of the parameters with the code that computes the result.
    pub(super) body: Body,
    /// The arguments with a regular expression and its flags. `None` for a function without a regular expression.
    pub(super) pattern: Option<PatternArguments>,
}

/// The positions of a regular expression and of its flags among the arguments of a call, counted from 0.
#[derive(Clone, Copy)]
pub(super) struct PatternArguments {
    /// The position of the regular expression.
    pub(super) pattern: usize,
    /// The position of the flags, or `None` for a signature without flags.
    pub(super) flags: Option<usize>,
}

/// The code of a function with the types of its parameters, by their number.
pub(super) enum Body {
    /// The function has no parameter.
    Zero(ZeroArguments),
    /// The function has one parameter.
    One([SequenceType; 1], OneArgument),
    /// The function has two parameters.
    Two([SequenceType; 2], TwoArguments),
    /// The function has three parameters.
    Three([SequenceType; 3], ThreeArguments),
    /// The function has four parameters.
    Four([SequenceType; 4], FourArguments),
    /// The function takes at least as many arguments as it has parameters. Every additional argument has the type of the last
    /// parameter.
    Variadic(&'static [SequenceType], VariadicArguments),
}

/// The code of a function without arguments.
pub(super) type ZeroArguments = for<'a> fn(&mut Evaluation<'a>) -> Outcome<'a>;
/// The code of a function of one argument.
pub(super) type OneArgument = for<'a> fn(&mut Evaluation<'a>, Sequence<'a>) -> Outcome<'a>;
/// The code of a function of two arguments.
pub(super) type TwoArguments = for<'a> fn(&mut Evaluation<'a>, Sequence<'a>, Sequence<'a>) -> Outcome<'a>;
/// The code of a function of three arguments.
pub(super) type ThreeArguments = for<'a> fn(&mut Evaluation<'a>, Sequence<'a>, Sequence<'a>, Sequence<'a>) -> Outcome<'a>;
/// The code of a function of four arguments.
pub(super) type FourArguments = for<'a> fn(&mut Evaluation<'a>, Sequence<'a>, Sequence<'a>, Sequence<'a>, Sequence<'a>) -> Outcome<'a>;
/// The code of a function of any number of arguments.
pub(super) type VariadicArguments = for<'a> fn(&mut Evaluation<'a>, Vec<Sequence<'a>>) -> Outcome<'a>;

/// The entry for a function without parameters.
const fn zero(name: &'static str, body: ZeroArguments) -> Function {
    Function::new(name, Body::Zero(body))
}

/// The entry for a function of one parameter.
const fn one(name: &'static str, parameters: [SequenceType; 1], body: OneArgument) -> Function {
    Function::new(name, Body::One(parameters, body))
}

/// The entry for a function of two parameters.
const fn two(name: &'static str, parameters: [SequenceType; 2], body: TwoArguments) -> Function {
    Function::new(name, Body::Two(parameters, body))
}

/// The entry for a function of three parameters.
const fn three(name: &'static str, parameters: [SequenceType; 3], body: ThreeArguments) -> Function {
    Function::new(name, Body::Three(parameters, body))
}

/// The entry for a function of four parameters.
const fn four(name: &'static str, parameters: [SequenceType; 4], body: FourArguments) -> Function {
    Function::new(name, Body::Four(parameters, body))
}

/// The entry for a function that takes these parameters and any number of additional arguments of the last type.
const fn variadic(name: &'static str, parameters: &'static [SequenceType], body: VariadicArguments) -> Function {
    Function::new(name, Body::Variadic(parameters, body))
}

impl Function {
    /// An entry without a regular expression among its arguments.
    const fn new(name: &'static str, body: Body) -> Function {
        Function { name, body, pattern: None }
    }

    /// The same entry with a regular expression at one position of the arguments and its flags at another one. The parser
    /// compiles the regular expression when a string literal gives it.
    const fn with_pattern(self, pattern: usize, flags: Option<usize>) -> Function {
        Function {
            pattern: Some(PatternArguments { pattern, flags }),
            ..self
        }
    }

    /// The types of the parameters.
    pub(super) fn parameters(&self) -> &[SequenceType] {
        match &self.body {
            Body::Zero(_) => &[],
            Body::One(parameters, _) => parameters,
            Body::Two(parameters, _) => parameters,
            Body::Three(parameters, _) => parameters,
            Body::Four(parameters, _) => parameters,
            Body::Variadic(parameters, _) => parameters,
        }
    }

    /// The type of the parameter for the argument at this position, counted from 0.
    pub(super) fn parameter(&self, index: usize) -> Option<SequenceType> {
        let parameters = self.parameters();
        parameters.get(index).or(parameters.last()).copied()
    }
}

impl fmt::Debug for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}#{}", self.name, self.parameters().len())
    }
}

/// The function with this name that takes this number of arguments.
pub(super) fn find(name: &str, arguments: usize) -> Option<&'static Function> {
    let mut functions = TABLES.iter().copied().flatten();
    functions.find(|function| {
        let parameters = function.parameters().len();
        function.name == name
            && match function.body {
                Body::Variadic(..) => arguments >= parameters,
                Body::Zero(_) | Body::One(..) | Body::Two(..) | Body::Three(..) | Body::Four(..) => arguments == parameters,
            }
    })
}
