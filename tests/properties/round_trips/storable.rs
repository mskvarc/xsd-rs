//! The way of a value into a format of serde and back.

#[cfg(feature = "serde")]
use serde::{Serialize, de::DeserializeOwned};
#[cfg(feature = "serde")]
use xsd_rs::Value;
use xsd_rs::XsdType;

/// A type whose values can be stored, which every type can where the crate has the feature `serde`.
#[cfg(feature = "serde")]
pub(super) trait Storable: DeserializeOwned + Serialize + XsdType {}

#[cfg(feature = "serde")]
impl<T: DeserializeOwned + Serialize + XsdType> Storable for T {}

/// A type whose values cannot be stored without the feature `serde`.
#[cfg(not(feature = "serde"))]
pub(super) trait Storable: XsdType {}

#[cfg(not(feature = "serde"))]
impl<T: XsdType> Storable for T {}

/// Asserts that a value reads back identical to itself from a text format and from a binary one, as its own type and as a
/// value of any datatype.
#[cfg(feature = "serde")]
pub(super) fn assert_stored<T: Storable>(value: &T) {
    /// The value after its way into both formats and back.
    fn read_back<T: DeserializeOwned + Serialize>(value: &T) -> [T; 2] {
        let (json, bytes) = (serde_json::to_string(value).unwrap(), postcard::to_allocvec(value).unwrap());
        [serde_json::from_str(&json).unwrap(), postcard::from_bytes(&bytes).unwrap()]
    }
    assert!(read_back(value).iter().all(|read| read.identical(value)), "{value:?}");
    let value: Value = value.clone().into();
    assert!(read_back(&value).iter().all(|read| read.identical(&value)), "{value:?}");
}

/// Without the feature `serde` there is nothing to assert.
#[cfg(not(feature = "serde"))]
pub(super) fn assert_stored<T: Storable>(_: &T) {}
