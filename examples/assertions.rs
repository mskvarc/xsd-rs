//! How do I check a rule that no facet has?
//!
//! An assertion is a test in XPath 2.0, with the value as `$value`. You need one when a rule is about a calculation or
//! about a whole list, such as shares that have to add up to 100.
//!
//! A `pattern` has to match the whole text. The function `matches` finds a match anywhere, as most other tools do, so
//! `b+` doesn't mean the same in both.
//!
//! An error doesn't always mean that the text is wrong. A test has a budget, and if it runs out, nobody knows the answer.
//! `is_violation` is false then, so don't tell people that their text is invalid.

use std::error::Error;
use xsd_rs::{
    Context,
    Datatype,
    SimpleType,
    definition::{Assertion, Limits},
};

/// The namespace of the datatypes. A test that names one of them needs a prefix for it.
const XML_SCHEMA: &str = "http://www.w3.org/2001/XMLSchema";

fn main() -> Result<(), Box<dyn Error>> {
    let numbers = SimpleType::list_of(Datatype::Decimal)?;
    let shares = numbers.restrict().assertion("sum($value) = 100").build()?;
    assert!(shares.validate("10 25.5 64.5").is_ok());
    assert!(shares.validate("10 25 60").is_err_and(|error| error.is_violation()));

    let whole = Datatype::String.restrict().pattern("b+").build()?;
    let anywhere = Datatype::String.restrict().assertion("matches($value, 'b+')").build()?;
    assert!(whole.validate("abba").is_err() && anywhere.validate("abba").is_ok());

    // This test needs more steps than its budget has.
    let small = Limits::new().assertion_steps(10);
    let test = "every $share in $value satisfies $share ge 0";
    let positive = numbers.restrict().limits(small).assertion(test).build()?;
    let error = positive.validate("1 2 3 4 5 6 7 8 9").err().ok_or("no error")?;
    assert!(!error.is_violation());
    println!("{error}");

    // The clock of the system gives the date. A program that sets it gets the same answer on every day.
    let test = "$value ge xs:date('2025-01-01') and $value le current-date()";
    let test = Assertion::new(test).namespace("xs", XML_SCHEMA);
    let past = Datatype::Date.restrict().assertion(test).build()?;
    let june = Context::partial().current_date_time(xsd_rs::parse("2025-06-01T12:00:00Z")?);
    assert!(past.validate_in("2025-05-31", &june).is_ok());
    assert!(past.validate_in("2025-06-02", &june).is_err());

    // A mistake in a test is found when you build the definition.
    assert!(Datatype::Integer.restrict().assertion("$value mod 2 =").build().is_err());
    Ok(())
}
