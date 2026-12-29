//! The value of a list datatype.

use crate::Value;
use alloc::vec::{self, Vec};
use core::{ops::Deref, slice};

/// The value of a list datatype, a sequence of atomic values. It derefs to a slice of them.
///
/// An item is never a list itself (XSD 1.1 Part 2 section 2.4.1.2). If you give a list as an item, its own items take
/// its place, so nothing nests.
///
/// ```
/// use xsd_rs::{Datatype, List, SimpleType, Value};
///
/// let numbers = SimpleType::list_of(Datatype::Integer)?;
/// let list = (1..=3_u8).map(Value::from).collect::<List>();
/// assert_eq!(numbers.parse("1 2 3")?, Value::from(list.clone()));
///
/// let longer = List::from(vec![Value::from(0_u8), Value::from(list)]);
/// let numbers = longer
///     .iter()
///     .map(u8::try_from)
///     .collect::<Result<Vec<_>, _>>()?;
/// assert_eq!(numbers, [0, 1, 2, 3]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct List(
    /// The items, none of which is a list.
    Vec<Value>,
);

impl Deref for List {
    type Target = [Value];

    fn deref(&self) -> &[Value] {
        &self.0
    }
}

/// A list of these items. If one of them is a list, its own items take its place.
impl From<Vec<Value>> for List {
    fn from(items: Vec<Value>) -> List {
        if items.iter().any(|item| matches!(item, Value::List(_))) {
            items.into_iter().collect()
        } else {
            List(items)
        }
    }
}

impl From<List> for Vec<Value> {
    fn from(list: List) -> Vec<Value> {
        list.0
    }
}

/// A list of these items. If one of them is a list, its own items take its place.
impl FromIterator<Value> for List {
    fn from_iter<I: IntoIterator<Item = Value>>(items: I) -> List {
        let mut list = List(Vec::new());
        list.extend(items);
        list
    }
}

/// Adds the items at the end. If one of them is a list, its own items take its place.
impl Extend<Value> for List {
    fn extend<I: IntoIterator<Item = Value>>(&mut self, items: I) {
        let items = items.into_iter();
        self.0.reserve(items.size_hint().0);
        for item in items {
            if let Value::List(list) = item {
                self.0.extend(list);
            } else {
                self.0.push(item);
            }
        }
    }
}

impl IntoIterator for List {
    type Item = Value;
    type IntoIter = vec::IntoIter<Value>;

    fn into_iter(self) -> vec::IntoIter<Value> {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a List {
    type Item = &'a Value;
    type IntoIter = slice::Iter<'a, Value>;

    fn into_iter(self) -> slice::Iter<'a, Value> {
        self.0.iter()
    }
}
