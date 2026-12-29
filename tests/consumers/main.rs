//! What callers need, as programs written the way they would write them.
//!
//! Each program returns an error or panics when it does not get what it expects.

use std::{
    any::Any,
    error::Error,
    panic::{self, AssertUnwindSafe},
};

mod broker;
mod datatypes;
mod dates;
mod definitions;
mod json;
mod lifetimes;
mod literals;
mod names;
mod numbers;
mod rdf;
mod storage;

/// What a program returns.
type Outcome = Result<(), Box<dyn Error>>;

/// The programs with their names.
macro_rules! programs {
    ($($module:ident::$name:ident,)*) => {
        [$((concat!(stringify!($module), "::", stringify!($name)), $module::$name as fn() -> Outcome),)*]
    };
}

/// Runs a program and returns the message of its failure.
fn run(program: fn() -> Outcome) -> Result<(), String> {
    match panic::catch_unwind(AssertUnwindSafe(program)) {
        Ok(outcome) => outcome.map_err(|error| error.to_string()),
        Err(payload) => Err(message(&*payload)),
    }
}

/// The message of a panic.
fn message(payload: &(dyn Any + Send)) -> String {
    let text = payload.downcast_ref::<String>().map(String::as_str);
    text.or_else(|| payload.downcast_ref::<&str>().copied())
        .unwrap_or("a panic without a message")
        .to_owned()
}

#[test]
fn every_program_passes() {
    let programs = programs! {
        broker::a_table_of_datatype_iris_is_a_constant,
        broker::a_datatype_iri_of_any_storage_is_recognised,
        broker::a_literal_is_checked_without_its_value,
        broker::a_json_number_is_checked_against_a_datatype,
        broker::a_value_is_stored_by_its_kind,
        broker::an_index_finds_equal_values,
        datatypes::every_datatype_has_a_kind,
        dates::literals_are_sorted_with_and_without_an_offset,
        dates::an_instant_goes_to_jiff_and_back,
        definitions::a_refusal_is_explained_to_a_user,
        definitions::a_value_passes_an_assertion,
        definitions::a_definition_is_made_from_values,
        definitions::a_price_with_two_digits_keeps_its_value,
        json::typed_values_become_json,
        json::a_value_of_any_datatype_becomes_json,
        lifetimes::a_long_life_fits_a_shorter_one,
        literals::a_date_is_checked_with_a_helpful_message,
        literals::a_request_is_answered_with_the_canonical_spelling,
        literals::an_attribute_is_read_with_its_whitespace,
        literals::a_spelling_is_explained,
        names::a_prefix_is_resolved,
        names::every_element_keeps_its_context,
        numbers::a_price_goes_to_a_database,
        rdf::a_literal_keeps_its_datatype,
        rdf::a_rust_value_becomes_a_literal,
        rdf::a_string_is_borrowed,
        storage::equal_values_meet_in_a_map,
        storage::a_value_is_stored_with_serde,
    };
    let faults = programs
        .into_iter()
        .filter_map(|(name, program)| Some(format!("{name} fails: {}", run(program).err()?)));
    let faults = faults.collect::<Vec<_>>();
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn a_program_fails_by_an_error_and_by_a_panic() {
    assert_eq!(run(|| Ok(())), Ok(()));
    assert_eq!(run(|| Err("no".into())), Err("no".to_owned()));
    assert_eq!(run(|| panic!("no")), Err("no".to_owned()));
    assert_eq!(run(|| panic!("{}", 1)), Err("1".to_owned()));
}
