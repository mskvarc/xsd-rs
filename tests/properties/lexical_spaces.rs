//! Every lexical space against the regular expression that the Recommendation gives for it, with the place of each
//! refusal.

mod binary;
mod calendar;
mod characters;
mod duration;
mod name;
mod numeric;
mod text;

use crate::{automaton::Automaton, generator::literals};
use xsd_rs::{XsdType, error::ErrorKind, literal::Lexical};

/// Whether a text is a literal of `T`.
fn is_literal<T: XsdType>(text: &str) -> bool {
    Lexical::<T>::new(text).is_ok()
}

/// Asserts that `T` accepts the texts that match `expression`, and refuses each other one at the place where no
/// continuation matches any more.
fn assert_lexical_space<T: XsdType>(expression: &str, texts: &[String]) {
    let automaton = Automaton::new(expression);
    let mut accepted = 0;
    for text in texts {
        let fault = automaton.fault(text);
        let found = Lexical::<T>::new(text).map_err(|error| (error.kind(), error.position(), error.simple_type().clone()));
        let expected = fault.map(|_| (ErrorKind::Lexical, fault, T::DATATYPE.into()));
        assert_eq!(found.err(), expected, "{text:?} as a literal of {}", T::DATATYPE);
        accepted += usize::from(fault.is_none());
    }
    assert!(
        0 < accepted && accepted < texts.len(),
        "{accepted} of {} texts are literals of {}",
        texts.len(),
        T::DATATYPE
    );
}

/// Asserts the lexical space on texts made from `slots`, as [`literals`] makes them.
fn assert_on_slots<T: XsdType>(expression: &str, slots: &[&[&str]], alphabet: &str) {
    assert_lexical_space::<T>(expression, &literals(slots, alphabet, is_literal::<T>));
}
