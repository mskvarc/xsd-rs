//! Laws that hold for every literal and every value, tested on generated ones.
//!
//! The generators are deterministic, so a failure repeats.

#[cfg(feature = "assertions")]
mod agreement;
#[cfg(feature = "assertions")]
mod any_definition;
mod any_input;
mod automaton;
mod cost;
#[cfg(feature = "assertions")]
mod datatype_valid;
mod date_time_type;
#[cfg(feature = "assertions")]
mod declared_names;
#[cfg(feature = "assertions")]
mod definitions;
mod duration_order;
mod generator;
mod lexical_spaces;
#[cfg(feature = "patterns")]
mod regular_expression;
#[cfg(feature = "patterns")]
mod restrictions;
mod round_trips;
mod seven_properties;
mod timeline;
mod total_order;
mod value_relations;
