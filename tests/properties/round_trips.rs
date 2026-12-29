//! That a literal is read as it is checked, and that the text of a value is its canonical representation (XSD 1.1 Part 2
//! section 2.3.1).

mod binary;
mod declared;
mod numeric;
mod storable;
mod temporal;
mod text;

use crate::{
    generator::literals,
    round_trips::storable::{Storable, assert_stored},
};
use std::collections::BTreeSet;
use xsd_rs::{Context, Datatype, XsdType, error::Limit, literal::Lexical};

/// The value of a text, or `None` where it has none. Asserts that the text is read as a value of `T` exactly when the check
/// accepts it, and refused with the same error otherwise. Only the value of a date, a time or a duration can be beyond a
/// limit.
pub(crate) fn read_as_checked<T: XsdType>(text: &str, context: &Context<'_>) -> Option<T> {
    let refusal = Lexical::<T>::new(text).err();
    match xsd_rs::parse_in::<T>(text, context) {
        Ok(value) => {
            assert_eq!(refusal, None, "{text:?} has a value and is no literal of {}", T::DATATYPE);
            Some(value)
        }
        Err(error) => {
            let is_beyond_a_limit = matches!(
                error.limit(),
                Some(Limit::Year | Limit::SecondFraction | Limit::DurationMonths | Limit::DurationSeconds)
            );
            let expected = if is_beyond_a_limit { None } else { Some(error) };
            assert_eq!(refusal, expected, "the check of {text:?} as {}, and then its reading", T::DATATYPE);
            None
        }
    }
}

/// Reads the literals of `T` made from the slots, and asserts that the text of each value is a literal of the same value
/// that prints as itself. It also stores the value and reads it back. Returns the datatype and the number of values.
fn round_trip<T: Storable>(slots: &[&[&str]], alphabet: &str) -> (Datatype, usize) {
    let context = Context::partial();
    let mut values = 0;
    for literal in literals(slots, alphabet, |text| Lexical::<T>::new(text).is_ok()) {
        let Some(value) = read_as_checked::<T>(&literal, &context) else { continue };
        let canonical = value.to_string();
        let again = xsd_rs::parse::<T>(&canonical).unwrap_or_else(|error| panic!("{literal:?} prints as {canonical:?}, which is {error}"));
        assert!(again.identical(&value), "{literal:?} prints as {canonical:?}, which is another value");
        assert_eq!(again.to_string(), canonical, "{literal:?}");
        assert_stored(&value);
        values += 1;
    }
    (T::DATATYPE, values)
}

#[test]
fn gen_4_a_literal_of_every_datatype_is_read_as_it_is_checked_and_a_value_as_it_prints() {
    let trips = [numeric::round_trips(), text::round_trips(), temporal::round_trips(), binary::round_trips()].concat();
    for (datatype, values) in &trips {
        assert!(*values > 0, "no literal of {datatype} has a value");
    }
    let read = trips.into_iter().map(|(datatype, _)| datatype).chain(declared::datatypes());
    let read = read.map(Datatype::name).collect::<BTreeSet<_>>();
    // No Rust type stands for `xs:anySimpleType` or `xs:anyAtomicType`.
    let typed = Datatype::all().into_iter().filter(|datatype| !datatype.is_special());
    assert_eq!(read, typed.map(Datatype::name).collect());
}
