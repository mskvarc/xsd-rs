//! Datatypes that a caller defines by restriction, by list and by union.

mod derivation;
#[cfg(feature = "patterns")]
mod fundamental;
#[cfg(feature = "assertions")]
mod index;
#[cfg(feature = "patterns")]
mod limits;
mod list;
#[cfg(feature = "assertions")]
mod message;
mod naming;
#[cfg(feature = "assertions")]
mod reason;
#[cfg(feature = "assertions")]
mod refusal;
#[cfg(feature = "assertions")]
mod restriction;
mod union;
#[cfg(feature = "assertions")]
mod value;

use xsd_rs::SimpleType;

/// The list of these items.
pub(crate) fn list_of(item_type: impl Into<SimpleType>) -> SimpleType {
    SimpleType::list_of(item_type).unwrap()
}

/// The union of these member types.
pub(crate) fn union_of<T: Into<SimpleType>>(member_types: impl IntoIterator<Item = T>) -> SimpleType {
    SimpleType::union_of(member_types).unwrap()
}
