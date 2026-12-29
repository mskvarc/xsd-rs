//! Definitions with any test of an assertion, and any number under them.
#![no_main]

use libfuzzer_sys::fuzz_target;
use xsd_rs::{
    Context,
    Datatype,
    SimpleType,
    Value,
    definition::{Assertion, DefinitionError, Limits},
    error::ErrorKind,
    temporal::{DateTimeStamp, TimezoneOffset},
};

/// Restricts `xs:integer` by a test within a small budget, so that the time goes into many inputs.
fn restricted(test: &str) -> Result<SimpleType, DefinitionError> {
    let limits = Limits::new().assertion_steps(10_000).assertion_items(10_000).assertion_built_text(1 << 16);
    let assertion = Assertion::new(test).namespace("xs", "http://www.w3.org/2001/XMLSchema");
    Datatype::Integer.restrict().assertion(assertion).limits(limits).build()
}

fuzz_target!(|input: (&str, i64)| {
    let (test, number) = input;
    // A space before an expression changes nothing but the places in it.
    let (outcome, moved) = (restricted(test), restricted(&format!(" {test}")));
    assert_eq!(outcome.is_ok(), moved.is_ok());
    // A test can ask for the time, which the system clock would give two answers to.
    let now = DateTimeStamp::new(2002, 10, 10, 12, 0, 0, TimezoneOffset::UTC);
    assert!(now.is_ok());
    if let (Ok(datatype), Ok(moved), Ok(now)) = (&outcome, &moved, now) {
        let (literal, context) = (number.to_string(), Context::partial().current_date_time(now));
        let kind = |datatype: &SimpleType| datatype.validate_in(&literal, &context).map_err(|error| error.kind());
        assert_eq!(kind(datatype), kind(moved));
        let is_value = datatype.contains_in(&Value::from(number), &context).map_err(|error| error.kind());
        assert_eq!(
            is_value.map_or_else(Err, |is_value| if is_value { Ok(()) } else { Err(ErrorKind::Facet) }),
            kind(datatype)
        );
    }
    if let (Err(error), Err(moved)) = (outcome, moved) {
        assert_eq!((error.kind(), error.code(), error.limit()), (moved.kind(), moved.code(), moved.limit()));
        assert_eq!(error.position().map(|position| position + 1), moved.position());
        assert!(error.position().is_none_or(|position| test.is_char_boundary(position)));
    }
});
