//! The behaviour that every release of a major version keeps.
//!
//! Each test is one promise, and its name says which. A change to what an existing test here asks for is a new major version,
//! and a release may add tests. The workflow `frozen.yaml` compares this directory with the last release, fails if a line was
//! changed or removed, and runs the tests as that release had them. So a table is a slice that can grow.
//!
//! The expected results come from XSD 1.1 Part 2 and from the documents of the crate, never from its output.

mod assertions;
mod canonical_representations;
mod contexts;
mod conversions;
mod datatypes;
mod definitions;
mod errors;
mod hostile_input;
mod keys;
mod limits;
mod literals;
mod relations;
mod serialization;
mod sums_and_differences;
mod types;
mod unions;
