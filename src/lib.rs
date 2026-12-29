//! The datatypes of XML Schema (XSD) 1.1: validate, parse, compare, write and define them.
//!
//! ```
//! use xsd_rs::{Datatype, Value, temporal::Date};
//!
//! // Parse into a Rust type, or into a value of a datatype that you name.
//! let day: Date = xsd_rs::parse("2025-06-01")?;
//! let price = Datatype::Decimal.parse("+0012.50")?;
//!
//! // Build values from Rust types.
//! let values = [price, Value::from(day), Value::from(42), Value::from(true)];
//!
//! // Match on one.
//! let text = match &values[1] {
//!     Value::Decimal(number) => format!("the number {number}"),
//!     Value::Date(date) => format!("a day in {}", date.year()),
//!     other => format!("something else, {other}"),
//! };
//! assert_eq!(text, "a day in 2025");
//!
//! // Get Rust types back.
//! assert_eq!(values[0].to_f64_nearest(), Some(12.5));
//! assert_eq!(i64::try_from(&values[2])?, 42);
//!
//! // Print the canonical text.
//! assert_eq!(values[0].to_string(), "12.5");
//! # Ok::<(), xsd_rs::Error>(())
//! ```
//!
//! The crate has the 49 built-in datatypes of the W3C Recommendation XSD 1.1 Part 2 and the ones that you define. It
//! follows the rules of the Recommendation. An `xs:float` or `xs:double` is rounded to the nearest number, so `1e400`
//! is `INF`. Any other value that the crate can't hold is an error, and is never rounded or cut.
//!
//! # Where to start
//!
//! - [`parse`] reads a text when you know the datatype at compile time. Pick its Rust type from the
//!   [table](#the-rust-type-of-each-datatype) below.
//! - [`Datatype`] is one of the 49 built-in datatypes, for when you learn the datatype at run time. Find one with
//!   [`Datatype::from_iri`], then use [`validate`](Datatype::validate), [`parse`](Datatype::parse) or
//!   [`canonicalize`](Datatype::canonicalize).
//! - [`Value`] is a value of any datatype. [`TypedValue`] keeps the datatype with it.
//! - [`SimpleType`] is any datatype, built in or defined by you.
//! - [`Error`] says which datatype refused a text, why and where.
//!
//! # Rust numbers and strings from a value
//!
//! ```
//! use xsd_rs::{Datatype, Value};
//!
//! let count = Datatype::Integer.parse("+42")?;
//! assert_eq!(i64::try_from(&count)?, 42);
//! assert!(u8::try_from(&Value::from(300)).is_err());
//!
//! // `f64::try_from` accepts an `xs:double` only, because a decimal has to be rounded.
//! let price = Datatype::Decimal.parse("0.10")?;
//! assert_eq!(price.to_f64_nearest(), Some(0.1));
//!
//! let city = Datatype::Token.parse("New York")?;
//! assert_eq!(city.as_str(), Some("New York"));
//! # Ok::<(), xsd_rs::Error>(())
//! ```
//!
//! # The Rust type of each datatype
//!
//! | Datatype | Rust type | Datatype | Rust type |
//! | --- | --- | --- | --- |
//! | `xs:anyURI` | [`uri::AnyUri`] | `xs:integer` | [`numeric::Integer`] |
//! | `xs:base64Binary` | [`binary::Base64Binary`] | `xs:language` | [`text::Language`] |
//! | `xs:boolean` | [`bool`] | `xs:long` | [`i64`] |
//! | `xs:byte` | [`i8`] | `xs:Name` | [`name::Name`] |
//! | `xs:date` | [`temporal::Date`] | `xs:NCName` | [`name::NcName`] |
//! | `xs:dateTime` | [`temporal::DateTime`] | `xs:negativeInteger` | [`numeric::NegativeInteger`] |
//! | `xs:dateTimeStamp` | [`temporal::DateTimeStamp`] | `xs:NMTOKEN` | [`name::NmToken`] |
//! | `xs:dayTimeDuration` | [`temporal::DayTimeDuration`] | `xs:NMTOKENS` | [`name::NmTokens`] |
//! | `xs:decimal` | [`numeric::Decimal`] | `xs:nonNegativeInteger` | [`numeric::NonNegativeInteger`] |
//! | `xs:double` | [`numeric::Double`] | `xs:nonPositiveInteger` | [`numeric::NonPositiveInteger`] |
//! | `xs:duration` | [`temporal::Duration`] | `xs:normalizedString` | [`text::NormalizedString`] |
//! | `xs:ENTITIES` | [`name::Entities`] | `xs:NOTATION` | [`name::Notation`] |
//! | `xs:ENTITY` | [`name::Entity`] | `xs:positiveInteger` | [`numeric::PositiveInteger`] |
//! | `xs:float` | [`numeric::Float`] | `xs:QName` | [`name::QName`] |
//! | `xs:gDay` | [`temporal::GDay`] | `xs:short` | [`i16`] |
//! | `xs:gMonth` | [`temporal::GMonth`] | `xs:string` | [`text::XmlString`] |
//! | `xs:gMonthDay` | [`temporal::GMonthDay`] | `xs:time` | [`temporal::Time`] |
//! | `xs:gYear` | [`temporal::GYear`] | `xs:token` | [`text::Token`] |
//! | `xs:gYearMonth` | [`temporal::GYearMonth`] | `xs:unsignedByte` | [`u8`] |
//! | `xs:hexBinary` | [`binary::HexBinary`] | `xs:unsignedInt` | [`u32`] |
//! | `xs:ID` | [`name::Id`] | `xs:unsignedLong` | [`u64`] |
//! | `xs:IDREF` | [`name::IdRef`] | `xs:unsignedShort` | [`u16`] |
//! | `xs:IDREFS` | [`name::IdRefs`] | `xs:yearMonthDuration` | [`temporal::YearMonthDuration`] |
//! | `xs:int` | [`i32`] | | |
//!
//! `xs:anySimpleType` and `xs:anyAtomicType` have no type, because a text of one of them stands for several values. The
//! trait [`XsdType`] is what the types have in common.
//!
//! Rust integers are read by the rules of XSD, so `-0` is a valid `xs:unsignedByte`, which `str::parse` refuses. The
//! [`numeric`] module has more on numbers.
//!
//! # Whitespace
//!
//! No operation trims whitespace, so ` 42` isn't a valid `xs:integer`. RDF and JSON-LD don't trim it either. A schema
//! processor for XML does, and [`normalize_white_space`](Datatype::normalize_white_space) is that step.
//!
//! ```
//! use xsd_rs::Datatype;
//!
//! let text = "\n  42 ";
//! assert!(Datatype::Integer.validate(text).is_err());
//! let literal = Datatype::Integer.normalize_white_space(text);
//! assert_eq!(literal, "42");
//! ```
//!
//! `xs:string`, `xs:anySimpleType` and `xs:anyAtomicType` keep all whitespace. `xs:normalizedString` turns each tab and
//! line break into a space. Every other datatype also joins runs of spaces and removes the ones at the ends.
//!
//! # Comparing, sorting and hashing
//!
//! | | In Rust | Worth knowing |
//! | --- | --- | --- |
//! | Equality | `==` | `12:00:00Z` equals `13:00:00+01:00`, the two zeros of `xs:double` are equal, and NaN equals nothing |
//! | Order | `<`, and `Ord` where it is total | Two values can be incomparable, such as `P1M` and `P30D`, and strings have no order |
//! | Identity | [`XsdType::identical`], [`Value::identical`] | Nothing can tell two identical values apart |
//! | Sorting | [`XsdType::total_cmp`], [`Value::total_cmp`] | Any two values have an order |
//!
//! [`Value`] has neither `Eq` nor `Hash`, because of NaN. The [`key`] module has keys for maps and for a database
//! index.
//!
//! # Names with a prefix
//!
//! The value of an `xs:QName`, an `xs:NOTATION` or an `xs:ENTITY` depends on the document around it. A [`Context`]
//! holds what the document declares, and each operation that can need one has a second form that ends in `_in`.
//!
//! ```
//! use xsd_rs::{Context, name::QName};
//!
//! let context = Context::new().namespace("ex", "http://example.org/");
//! let name: QName = xsd_rs::parse_in("ex:colour", &context)?;
//! assert_eq!(name.namespace(), Some("http://example.org/"));
//! # Ok::<(), xsd_rs::Error>(())
//! ```
//!
//! # Defining a datatype
//!
//! You can define a datatype by restriction, as a list or as a union. The result is a [`SimpleType`] with every
//! operation of a built-in datatype. Each facet of XSD has a method, and the [`definition`] module lists them.
//!
//! ```
//! use xsd_rs::{Datatype, SimpleType};
//!
//! let percentage = Datatype::Integer
//!     .restrict()
//!     .min_inclusive(0)
//!     .max_inclusive(100)
//!     .build()?;
//! let error = percentage.validate("101").unwrap_err();
//! assert_eq!(error.reason().to_string(), "the largest value is 100");
//!
//! let percentages = SimpleType::list_of(&percentage)?;
//! assert_eq!(percentages.parse("10 25 65")?.items().len(), 3);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! An assertion is a test in XPath 2.0, for a rule that no other facet has. `$value` is the value in it, so a list of
//! shares can ask for `sum($value) = 100`.
//!
//! # Limits
//!
//! No operation panics, and each operation of a built-in datatype takes time and memory linear in the length of the
//! text. Decimals and integers can have any number of digits. A few values are out of range, such as a year that
//! doesn't fit an `i32`. The error is then [`Unsupported`](error::ErrorKind::Unsupported), never "invalid", and
//! [`Limit`](error::Limit) lists the reasons. [`Error::is_violation`] is `false` for such an error.
//!
//! A definition can ask for more work, because a pattern or an assertion can be large. `definition::Limits` bounds that
//! work. If you take definitions from untrusted sources, set smaller limits than the defaults.
//!
//! # Features
//!
//! - `std` (default) gives assertions the system clock, and lets the dependencies detect the SIMD instructions of the
//!   processor at run time. Without it, the crate needs only `alloc`.
//! - `patterns` (default) adds the facet `pattern`, and with it the crate `regex`.
//! - `assertions` (default) adds the facet `assertions`. It turns on `patterns`, because XPath has functions that take
//!   a regular expression.
//! - `serde` adds `Serialize` and `Deserialize`. The page of [`Value`](Value#the-form-of-every-type) has a table with
//!   the form of every type.
//! - `bigdecimal-0_4`, `chrono-0_4`, `jiff-1`, `num-bigint-0_4` and `num-bigint-0_5` add conversions with the types of
//!   another crate, in the version that the name says. The [`temporal`] module has a table of what each date and time
//!   type can hold.
//!
//! Everything else about definitions needs no feature.
//!
//! # Conformance
//!
//! With its default features, the crate claims minimal conformance to XSD 1.1 Part 2, independent of any host language
//! (section 5.2). It supports all the built-in datatypes, refuses a definition that breaks a constraint on schemas, and
//! implements all the Validation Rules. It doesn't read schema documents and makes no claim about them. Appendix H asks for
//! the choices that the Recommendation leaves to the crate.
//!
//! - Characters and names are those of XML 1.0 (Fifth Edition) and Namespaces in XML 1.0 (Third Edition).
//! - There is no primitive datatype and no constraining facet beyond those of the Recommendation.
//! - `\p{...}` in a pattern follows Unicode 16.0, for categories and for blocks. A block that Unicode 16.0 doesn't have
//!   stands for every character, unless `Restriction::unknown_blocks_match_nothing` says otherwise.
//! - [`Limit`](error::Limit) lists every limit, and `definition::Limits` has the values that you can change.
//!
//! In a few places the letter of the Recommendation contradicts another part of it or its test suite, and the crate follows
//! the other part.
//!
//! - `--02-29` is a value of `xs:gMonthDay`, because the missing year counts as 1972 and not as 1.
//! - `P400Y` and `P146097D` are neither equal nor ordered, because their months and their seconds differ.
//! - `PT1.S` and `PT.5S` aren't valid durations, and `[b-a]` isn't a valid pattern.
//! - A bound is accepted although a pattern of the base type refuses each of its literals.
//!
//! # Stability
//!
//! The crate follows Semantic Versioning. Every release of a major version keeps the canonical texts, the texts of both
//! keys, the forms of serde, and the kinds and the positions of errors. A minor release can add items, raise a limit and
//! raise the minimum Rust version. The text of messages, `Debug` output, hash values, the size of a type and the version of
//! Unicode behind patterns and assertions can change in any release.
//!
//! # Examples
//!
//! The [examples](https://github.com/mskvarc/xsd-rs/tree/main/examples) are complete programs, and `cargo run --example
//! check_a_date` runs one. `rdf_literal`, `read_xml` and `values_to_json` are a good start for RDF, XML and JSON.
#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;
#[cfg(any(feature = "std", test))]
extern crate std;

mod assess;
pub mod binary;
mod boolean;
mod canonical_text;
mod context;
mod datatype;
pub mod definition;
pub mod error;
pub mod facet;
mod interop;
mod kernel;
pub mod key;
mod list_literal;
pub mod literal;
pub mod name;
pub mod numeric;
#[cfg(feature = "patterns")]
mod regular_expression;
mod scan;
mod simple_type;
pub mod temporal;
pub mod text;
mod text_value;
pub mod uri;
mod value;
mod xml_chars;
#[cfg(feature = "assertions")]
mod xpath;
mod xsd_type;

pub use context::Context;
pub use datatype::{Datatype, primitive::Primitive};
pub use error::refusal::Error;
pub use simple_type::SimpleType;
pub use value::{Value, list::List, typed::TypedValue};
pub use xsd_type::{XsdType, parse, parse_in};

/// The examples of the README, compiled and run as documentation tests. They use every feature that is named here.
#[cfg(all(doctest, feature = "assertions", feature = "bigdecimal-0_4", feature = "jiff-1", feature = "serde"))]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
