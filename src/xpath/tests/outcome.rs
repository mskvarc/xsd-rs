//! The outcome of an expression from a test suite, with every error as its code.

use crate::{
    Context,
    definition::Limits,
    error::Limit,
    xpath::{
        Expression,
        budget::Budget,
        casts,
        clock::Clock,
        dynamic_context::DynamicContext,
        failure::Failure,
        fault::Refusal,
        item::Item,
        sequence::Sequence,
        static_context::StaticContext,
    },
};
use std::{
    format,
    string::{String, ToString},
};

/// The budget of every expression, which is the default one of an assertion.
pub(super) static LIMITS: Limits = Limits::new();

/// The code of the standard for a value that exceeds a limit of the implementation, or the name of the limit.
fn code_of(limit: Limit) -> String {
    if limit == Limit::Year {
        "FODT0001".into()
    } else if [Limit::DurationMonths, Limit::DurationSeconds].contains(&limit) {
        "FODT0002".into()
    } else {
        format!("{limit:?}")
    }
}

/// Parses an expression. The error is its code.
pub(super) fn compiled(expression: &str, namespaces: &Context<'_>, base_uri: Option<&str>, variables: &[&str]) -> Result<Expression, String> {
    let context = StaticContext {
        namespaces,
        variables,
        base_uri,
        limits: &LIMITS,
    };
    Expression::new(expression, context).map_err(|refusal| match refusal {
        Refusal::Fault(fault) => fault.rule.code().into(),
        Refusal::Limit(limit) => code_of(limit),
    })
}

/// Evaluates an expression with these values for its variables. The error is its code.
pub(super) fn evaluated<'a>(expression: &'a Expression, values: &'a [Sequence<'a>], clock: &'a Clock) -> Result<Sequence<'a>, String> {
    let context = DynamicContext {
        variables: values,
        limits: &LIMITS,
        clock,
    };
    expression.evaluate(context).map_err(|failure| match failure {
        Failure::Error(code) => code.to_string(),
        Failure::Raised(name) => name.local_part().into(),
        Failure::Limit(limit) => code_of(limit),
        Failure::NoCurrentTime => "NoCurrentTime".into(),
    })
}

/// The characters of an item.
pub(super) fn text(item: &Item<'_>) -> String {
    casts::string_value(item, &mut Budget::new(&LIMITS)).unwrap().into_owned()
}
