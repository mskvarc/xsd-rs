//! Values that borrow, handed to code that asks for a shorter life. The compiler is the test.

use crate::Outcome;
use xsd_rs::{
    Context,
    Datatype,
    SimpleType,
    definition::{DefinitionError, Restriction},
    literal::Lexical,
    temporal::Date,
};

/// A context for a shorter life.
fn shorter_context<'s>(context: Context<'static>) -> Context<'s> {
    context
}

/// A restriction for a shorter life.
fn shorter_restriction<'s>(restriction: Restriction<'static>) -> Restriction<'s> {
    restriction
}

/// A literal for a shorter life.
fn shorter_literal<'s>(literal: Lexical<'static, Date>) -> Lexical<'s, Date> {
    literal
}

/// The colours of a document, whose context lives longer than the reference to it.
fn colour(document: &Context<'_>) -> Result<SimpleType, DefinitionError> {
    Datatype::QName.restrict_in(document).enumeration(["ex:red", "ex:green"]).build()
}

/// What borrows from the program itself fits beside what borrows from a text that was just read.
pub(crate) fn a_long_life_fits_a_shorter_one() -> Outcome {
    let text = String::from("http://example.org/ 2002-10-10");
    let (name, date) = text.split_once(' ').ok_or("no date")?;

    let context = shorter_context(Context::new()).namespace("ex", name);
    assert!(colour(&context)?.validate_in("ex:red", &context).is_ok());

    let earliest = shorter_restriction(Datatype::Date.restrict()).min_inclusive(date).build()?;
    let literals = [shorter_literal(Lexical::new("2002-10-11")?), Lexical::new(date)?];
    for literal in literals {
        assert!(earliest.validate(literal.as_str()).is_ok());
    }
    Ok(())
}
