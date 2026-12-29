//! The tests of the evaluator, against the standard, the test suite of the W3C and the limits.

mod aggregates;
mod arithmetic;
mod budget;
mod casting;
mod clock;
mod comparison;
mod corpus;
mod durations;
mod functions;
mod grammar;
mod limits;
mod names;
mod numbers;
mod outcome;
mod programs;
mod qt3;
mod sequence_types;
mod sequences;
mod times;

use crate::{
    Context,
    Datatype,
    SimpleType,
    Value,
    definition::Limits,
    value::assessed::Assessed,
    xpath::{
        Expression,
        budget::Budget,
        casts,
        clock::Clock,
        dynamic_context::DynamicContext,
        failure::Failure,
        fault::Refusal,
        item::{AtomicType, Item},
        sequence::Sequence,
        static_context::StaticContext,
    },
};
use std::{
    format,
    string::{String, ToString},
    vec::Vec,
};

/// The namespaces of the expressions in the tests.
fn namespaces() -> Context<'static> {
    Context::new()
        .namespace("xs", "http://www.w3.org/2001/XMLSchema")
        .namespace("fn", "http://www.w3.org/2005/xpath-functions")
        .namespace("xsi", "http://www.w3.org/2001/XMLSchema-instance")
        .namespace("ex", "http://example.org/")
}

/// Parses an expression that can use the variable `value`.
fn read(expression: &str) -> Result<Expression, Refusal> {
    read_within(expression, &Limits::new())
}

/// Parses an expression that can use the variable `value`, with these limits.
fn read_within(expression: &str, limits: &Limits) -> Result<Expression, Refusal> {
    let context = StaticContext {
        namespaces: &namespaces(),
        variables: &["value"],
        base_uri: Some("http://www.example.org/base/"),
        limits,
    };
    Expression::new(expression, context)
}

/// Evaluates an expression and shows the result as a text. An item is shown as a call of the constructor function of its type,
/// except that an integer, a boolean and a string are shown as literals. A static error is shown with its position.
fn result_with(expression: &str, value: Sequence<'_>, limits: &Limits) -> String {
    result_in(expression, value, limits, &Context::new())
}

/// Evaluates an expression with the time zone and the time of a context. The result is shown as by [`result_with`].
fn result_in(expression: &str, value: Sequence<'_>, limits: &Limits, context: &Context<'_>) -> String {
    let compiled = match read_within(expression, limits) {
        Ok(compiled) => compiled,
        Err(Refusal::Fault(fault)) => return format!("{} at {}", fault.rule.code(), fault.position),
        Err(Refusal::Limit(limit)) => return format!("{limit:?}"),
    };
    let values = [value];
    let context = DynamicContext {
        variables: &values,
        limits,
        clock: &Clock::new(context),
    };
    match compiled.evaluate(context) {
        Ok(items) => format!("({})", items.iter().map(|item| shown(&item)).collect::<Vec<_>>().join(", ")),
        Err(Failure::Error(code)) => code.to_string(),
        Err(Failure::Raised(name)) => format!("{}#{}", name.namespace().unwrap_or_default(), name.local_part()),
        Err(Failure::Limit(limit)) => format!("{limit:?}"),
        Err(Failure::NoCurrentTime) => "NoCurrentTime".into(),
    }
}

/// Evaluates an expression in which `value` is the integer 7. The result is shown as by [`result_with`].
fn result(expression: &str) -> String {
    result_with(expression, Item::count(7).into(), &Limits::new())
}

/// A sequence of atomic values that all have this datatype.
fn values_of<'a>(values: &'a [Value], simple_type: &'a SimpleType) -> Sequence<'a> {
    Sequence::of_value(Assessed::new(values, simple_type, None))
}

/// Shows an item as a text.
fn shown(item: &Item<'_>) -> String {
    let text = casts::string_value(item, &mut Budget::new(&Limits::new())).unwrap().into_owned();
    match item.atomic_type() {
        AtomicType::BuiltIn(Datatype::Integer | Datatype::Boolean) => text,
        AtomicType::BuiltIn(Datatype::String) => format!("{text:?}"),
        AtomicType::BuiltIn(datatype) => format!("{datatype}({text})"),
        AtomicType::UntypedAtomic => format!("xs:untypedAtomic({text})"),
    }
}

/// Asserts the result of each expression.
fn assert_results(cases: &[(&str, &str)]) {
    for (expression, expected) in cases {
        assert_eq!(result(expression), *expected, "{expression}");
    }
}
