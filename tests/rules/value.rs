//! Values whose datatype is known when the program runs.

mod conversion;
#[cfg(feature = "patterns")]
mod definition;
mod dispatch;
mod key;
mod membership;
mod relations;
mod text;

use xsd_rs::{Context, Datatype, Value};

/// The context in which `p` is the prefix of a namespace and `a` and `b` are unparsed entities.
fn context() -> Context<'static> {
    ["a", "b"]
        .into_iter()
        .fold(Context::new().namespace("p", "http://example.org/"), Context::unparsed_entity)
}

/// The value of a literal.
fn read(datatype: Datatype, literal: &str) -> Value {
    datatype.parse_in(literal, &context()).unwrap_or_else(|error| panic!("{literal:?} is {error}"))
}
