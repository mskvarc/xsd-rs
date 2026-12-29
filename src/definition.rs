//! Datatypes that a caller defines by restriction, list and union (XSD 1.1 Part 2 sections 2.4.1 and 2.4.2).
//!
//! A restriction starts at its base type with [`Datatype::restrict`](crate::Datatype::restrict) or
//! [`SimpleType::restrict`](crate::SimpleType::restrict). A list and a union are made by
//! [`SimpleType::list_of`](crate::SimpleType::list_of) and [`SimpleType::union_of`](crate::SimpleType::union_of). The
//! result is a [`SimpleType`](crate::SimpleType), which has every operation of a built-in datatype.
//!
//! # Restriction
//!
//! - [`Restriction`]: the facets of a new datatype, one method for each.
//! - [`FacetValue`]: a bound or an enumerated value, as a literal or as a value.
#![cfg_attr(feature = "assertions", doc = "- [`Assertion`]: an XPath test with its namespaces.")]
#![cfg_attr(feature = "patterns", doc = "- [`Limits`]: how much work a pattern and an assertion may cause.")]
//!
//! # Unions
//!
//! - [`Assessment`]: the value of a literal and the member type of the union that gave it, from
//!   [`SimpleType::assess`](crate::SimpleType::assess).
//!
//! # Errors
//!
//! - [`DefinitionError`]: why a definition is refused, of a [`DefinitionErrorKind`].
//!
//! A function that defines a datatype and checks a literal meets two types of errors. A [`DefinitionError`] is a fault of the
//! definition, and an [`Error`](crate::Error) one of the literal. Neither converts into the other, because a faulty definition says
//! nothing about a literal. So `?` on `build` needs a return type that both convert into. `Box<dyn Error>` is one.
//!
//! ```
//! use std::error::Error;
//! use xsd_rs::Datatype;
//!
//! fn percentage(literal: &str) -> Result<u8, Box<dyn Error>> {
//!     let percentage = Datatype::Integer
//!         .restrict()
//!         .min_inclusive(0)
//!         .max_inclusive(100)
//!         .build()?;
//!     Ok(u8::try_from(percentage.parse(literal)?)?)
//! }
//!
//! assert!(percentage("40").is_ok_and(|number| number == 40));
//! assert!(percentage("140").is_err());
//! ```
//!
//! An enum with a `From` for each of the two keeps them apart, for a caller who blames the program for one and the user for the
//! other.
//!
//! ```
//! # #[cfg(feature = "patterns")] {
//! use xsd_rs::{Datatype, Error, definition::DefinitionError};
//!
//! /// Why a postcode is not stored.
//! #[derive(Debug)]
//! enum Refusal {
//!     /// The pattern of the settings is wrong.
//!     Definition(DefinitionError),
//!     /// The postcode is wrong.
//!     Literal(Error),
//! }
//!
//! impl From<DefinitionError> for Refusal {
//!     fn from(error: DefinitionError) -> Refusal {
//!         Refusal::Definition(error)
//!     }
//! }
//!
//! impl From<Error> for Refusal {
//!     fn from(error: Error) -> Refusal {
//!         Refusal::Literal(error)
//!     }
//! }
//!
//! fn check(pattern: &str, postcode: &str) -> Result<(), Refusal> {
//!     let datatype = Datatype::Token.restrict().pattern(pattern).build()?;
//!     datatype.validate(postcode)?;
//!     Ok(())
//! }
//!
//! assert!(check("[0-9]{5}", "10115").is_ok());
//! assert!(matches!(
//!     check("[0-9]{5}", "1011"),
//!     Err(Refusal::Literal(_))
//! ));
//! assert!(matches!(
//!     check("[0-9]{5", "10115"),
//!     Err(Refusal::Definition(_))
//! ));
//! # }
//! ```
//!
//! # Which facet applies to which datatype
//!
//! Each base type allows some of the facets (XSD 1.1 Part 2 section 4.1.5). Another one is refused as
//! [`FacetNotApplicable`](DefinitionErrorKind::FacetNotApplicable).
//!
//! | Methods of [`Restriction`] | Base types |
//! |---|---|
//! | `pattern`, `assertion` | every one that can be restricted |
//! | `enumeration` | every one but `xs:boolean` |
//! | `length`, `min_length`, `max_length` | texts, `xs:anyURI`, the binary datatypes and lists, and also `xs:QName` and `xs:NOTATION`, where they refuse nothing |
//! | `min_inclusive`, `min_exclusive`, `max_inclusive`, `max_exclusive` | numbers, durations, dates and times |
//! | `total_digits`, `fraction_digits` | `xs:decimal` and the integers |
//! | `explicit_timezone` | dates and times |
//! | `white_space` | every one but a union, and only `xs:string` and the datatypes below it can get another value |
//!
//! # A definition that a program keeps
//!
//! A definition is made once and kept, because `build` checks it and compiles its patterns. `build` can refuse it, so a
//! `static` holds the `Result`. All threads can use the one datatype.
//!
//! ```
//! use std::sync::LazyLock;
//! use xsd_rs::{Datatype, SimpleType, definition::DefinitionError};
//!
//! /// A whole number from 0 to 100, or why there is no such datatype.
//! static PERCENTAGE: LazyLock<Result<SimpleType, DefinitionError>> = LazyLock::new(|| {
//!     Datatype::Integer
//!         .restrict()
//!         .min_inclusive(0)
//!         .max_inclusive(100)
//!         .build()
//! });
//!
//! /// The datatype for a function that passes its error on.
//! fn percentage() -> Result<&'static SimpleType, &'static DefinitionError> {
//!     PERCENTAGE.as_ref()
//! }
//!
//! assert!(percentage()?.validate("40").is_ok());
//! assert!(percentage()?.validate("140").is_err());
//! # Ok::<(), &DefinitionError>(())
//! ```

#[cfg(feature = "assertions")]
mod assertion;
mod assessment;
pub(crate) mod constraint;
pub(crate) mod construct;
mod error;
mod facet_value;
mod fundamental;
#[cfg(feature = "patterns")]
mod limits;
mod restriction;

#[cfg(feature = "assertions")]
pub use assertion::Assertion;
pub use assessment::Assessment;
pub use error::{DefinitionError, kind::DefinitionErrorKind};
pub use facet_value::FacetValue;
#[cfg(feature = "patterns")]
pub use limits::Limits;
pub use restriction::Restriction;
