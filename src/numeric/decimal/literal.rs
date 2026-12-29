//! The lexical mapping of `xs:decimal`.

use crate::{
    Context,
    Datatype,
    Error,
    kernel::{number::scaled, number_form},
    numeric::{Decimal, canonical::is_canonical_decimal},
    scan::{
        fault::Expected,
        numeral::{self, Sign, U64_DIGITS},
    },
    xsd_type::sealed::{Internal, LexicalMapping},
};

impl LexicalMapping for Decimal {
    #[inline]
    fn check(literal: &str, _: Internal) -> Result<(), Error> {
        if number_form::is_decimal(literal.as_bytes()) {
            return Ok(());
        }
        if let Some(fault) = numeral::fault_at_start(literal, Expected::Digit) {
            return Err(Error::lexical(Datatype::Decimal, fault));
        }
        match numeral::fault_of_decimal(literal) {
            None => Ok(()),
            Some(fault) => Err(Error::lexical(Datatype::Decimal, fault)),
        }
    }

    #[inline]
    fn read_common<R>(literal: &str, _: Internal, then: impl FnOnce(Decimal) -> R) -> Option<R> {
        let number = scaled::decimal(literal.as_bytes())?;
        Some(then(Decimal::from_parts(number.is_negative(), number.digits.into(), number.places())))
    }

    #[inline]
    fn read(literal: &str, _: &Context<'_>, _: Internal) -> Result<Decimal, Error> {
        if let Some(fault) = numeral::fault_at_start(literal, Expected::Digit) {
            return Err(Error::lexical(Datatype::Decimal, fault));
        }
        // A short literal comes here with a fault, and a long one mostly without.
        if literal.len() <= U64_DIGITS
            && let Some(fault) = numeral::fault_of_decimal(literal)
        {
            return Err(Error::lexical(Datatype::Decimal, fault));
        }
        read_any(literal)
    }

    #[inline]
    fn is_canonical(literal: &str, _: Internal) -> bool {
        is_canonical_decimal(literal)
    }
}

/// Reads a literal of any length.
#[inline(never)]
fn read_any(literal: &str) -> Result<Decimal, Error> {
    match numeral::decimal(literal) {
        Ok(numeral) => Ok(Decimal::from_digits(numeral.sign == Sign::Minus, numeral.integer, numeral.fraction)),
        Err(fault) => Err(Error::lexical(Datatype::Decimal, fault)),
    }
}
