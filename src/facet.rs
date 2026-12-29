//! The facets of a datatype. The fundamental ones describe its value space, and a definition sets the constraining
//! ones.
//!
//! [`Datatype::facets`](crate::Datatype::facets) and [`SimpleType::facets`](crate::SimpleType::facets) return the
//! constraining facets. Each fundamental facet has a method of its own there, such as
//! [`Datatype::ordered`](crate::Datatype::ordered).
//!
//! # Fundamental facets
//!
//! - [`Variety`]: whether the values are atomic or lists, or whether the datatype is a union.
//! - [`Ordered`]: whether the values have an order, and whether it is total.
//! - [`Cardinality`]: whether the values are finitely many.
//!
//! # Constraining facets
//!
//! - [`Facets`]: the constraining facets of one datatype, those it inherits included.
//! - [`FacetKind`]: the name of a constraining facet, for errors and for `Restriction::fix`.
//! - [`WhiteSpace`], [`ExplicitTimezone`] and [`Pattern`]: the values of the facets that need a type of their own.

pub(crate) mod applicability;
#[cfg(feature = "assertions")]
pub(crate) mod assertions;
pub(crate) mod bounds;
pub(crate) mod built_in;
pub(crate) mod checks;
pub(crate) mod derivation;
pub(crate) mod digits;
pub(crate) mod enumeration;
mod explicit_timezone;
pub(crate) mod facet_set;
pub(crate) mod facets;
pub(crate) mod fixable_facets;
pub(crate) mod fundamental;
mod kind;
pub(crate) mod length;
mod pattern;
mod value_check;
mod white_space;

pub use explicit_timezone::ExplicitTimezone;
pub use facets::Facets;
pub use fundamental::{Cardinality, Ordered, Variety};
pub use kind::FacetKind;
pub use pattern::Pattern;
pub use white_space::WhiteSpace;
