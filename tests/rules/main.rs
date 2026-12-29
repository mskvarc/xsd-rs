//! The rules of `identifiers.txt`, one test or more for each.

mod any_uri;
#[cfg(feature = "assertions")]
mod assertion;
mod binary;
mod boolean;
mod context;
mod coverage;
mod decimal;
mod definition;
mod duration;
mod errors;
mod expectations;
mod facet;
mod float;
mod integer;
mod interop;
mod list;
mod literals;
mod module_tree;
mod name;
#[path = "../exhaustive/plus_duration.rs"]
mod plus_duration;
mod qualified_name;
mod registry;
#[cfg(feature = "patterns")]
mod regular_expression;
mod relations;
#[cfg(feature = "serde")]
mod serialization;
mod simple_type;
mod string;
mod temporal;
mod text_type;
mod total_order;
mod value;
mod white_space;
