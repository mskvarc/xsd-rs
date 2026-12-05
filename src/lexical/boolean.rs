use crate::macros::str_newtype;
use std::{
    borrow::ToOwned,
    cmp::Ordering,
    hash::{Hash, Hasher},
};

str_newtype! {
    /// Boolean.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#boolean>
    pub struct Boolean(str);

    /// Owned boolean.
    ///
    /// See: <https://www.w3.org/TR/xmlschema-2/#boolean>
    pub struct BooleanBuf(String);

    pub struct InvalidBoolean;

    datatype: "boolean",
    as_ref: as_boolean,
    validate: validate,
}

impl Boolean {
    /// Interprets this lexical form as a boolean value.
    pub fn value(&self) -> crate::Boolean {
        crate::Boolean(matches!(&self.0, "true" | "1"))
    }
}

impl PartialEq for Boolean {
    fn eq(&self, other: &Self) -> bool {
        self.value() == other.value()
    }
}

impl Eq for Boolean {}

impl Hash for Boolean {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value().hash(state)
    }
}

impl Ord for Boolean {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value().cmp(&other.value())
    }
}

impl PartialOrd for Boolean {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl From<bool> for BooleanBuf {
    fn from(b: bool) -> Self {
        if b {
            unsafe { BooleanBuf::new_unchecked("true".to_owned()) }
        } else {
            unsafe { BooleanBuf::new_unchecked("false".to_owned()) }
        }
    }
}

impl<'a> From<&'a Boolean> for crate::Boolean {
    fn from(b: &'a Boolean) -> crate::Boolean {
        b.value()
    }
}

impl From<BooleanBuf> for crate::Boolean {
    fn from(b: BooleanBuf) -> crate::Boolean {
        b.value()
    }
}

impl<'a> From<&'a Boolean> for bool {
    fn from(b: &'a Boolean) -> bool {
        b.value().into()
    }
}

impl From<BooleanBuf> for bool {
    fn from(b: BooleanBuf) -> bool {
        b.value().into()
    }
}

fn validate(s: &str) -> bool {
    matches!(s, "true" | "false" | "0" | "1")
}
