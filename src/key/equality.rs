//! The key of a value under equality.

use crate::{
    Value,
    XsdType,
    canonical_text::append,
    key::text::key,
    numeric::{Double, Float},
};
use alloc::string::String;
use core::fmt;

/// A key that two values share exactly when they are equal.
///
/// `1.0` and `1` share one, `12:00:00Z` and `13:00:00+01:00` do, and so do the two zeros of `xs:double`. The number 1
/// as an `xs:decimal` and as an `xs:double` don't, because values of two primitive datatypes are never equal. The order
/// of keys isn't the order of the values.
///
/// ```
/// use std::collections::HashMap;
/// use xsd_rs::Datatype;
///
/// let mut readings = HashMap::new();
/// for literal in ["2002-10-10T12:00:00Z", "2002-10-10T13:00:00+01:00"] {
///     let when = Datatype::DateTime.parse(literal)?;
///     if let Some(key) = when.equality_key() {
///         readings.entry(key).or_insert_with(Vec::new).push(literal);
///     }
/// }
/// assert_eq!(readings.len(), 1);
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EqualityKey(String);

impl EqualityKey {
    /// The key of the value with these items, as [`Value::equality_key`] gives it.
    pub(crate) fn of(items: &[Value]) -> Option<EqualityKey> {
        let is_nan = |item: &Value| {
            if let Value::Double(number) = item {
                number.get().is_nan()
            } else if let Value::Float(number) = item {
                number.get().is_nan()
            } else {
                false
            }
        };
        // Nothing but NaN differs from itself, alone or in a list.
        (!items.iter().any(is_nan)).then(|| EqualityKey(key(items, append_shared_text)))
    }

    /// The stable text of the key.
    ///
    /// ```
    /// use std::collections::BTreeMap;
    /// use xsd_rs::Datatype;
    ///
    /// // An index as a database holds it, with a text for each value.
    /// let mut index = BTreeMap::new();
    /// let noon = Datatype::Time.parse("12:00:00Z")?;
    /// index.extend(noon.equality_key().map(|key| (String::from(key), "lunch")));
    ///
    /// let same = Datatype::Time.parse("13:00:00+01:00")?;
    /// let found = same
    ///     .equality_key()
    ///     .and_then(|key| index.get(key.as_str()).copied());
    /// assert_eq!(found, Some("lunch"));
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The stable text of the key.
impl From<EqualityKey> for String {
    fn from(key: EqualityKey) -> String {
        key.0
    }
}

impl Value {
    /// The key that two values share exactly when they are equal. `None` for a value that contains NaN, which equals
    /// nothing.
    #[doc(alias = "hash")]
    #[must_use]
    pub fn equality_key(&self) -> Option<EqualityKey> {
        EqualityKey::of(self.items())
    }
}

/// Appends the text that equal values of a primitive datatype share, and no other value of it has. No value is NaN here.
///
/// It is the canonical representation where equal values are identical. The two zeros of a floating-point datatype share
/// that of the positive one, and the dates and times that start at one moment share the place on the timeline.
fn append_shared_text(atomic: &Value, text: &mut String) {
    match atomic {
        // The sum of the two zeros is the positive one, and no other number changes.
        Value::Float(number) => Float::new(number.get() + 0.0).append_to(text),
        Value::Double(number) => Double::new(number.get() + 0.0).append_to(text),
        Value::DateTime(value) => append(&value.place(), text),
        Value::Time(value) => append(&value.place(), text),
        Value::Date(value) => append(&value.place(), text),
        Value::GYearMonth(value) => append(&value.place(), text),
        Value::GYear(value) => append(&value.place(), text),
        Value::GMonthDay(value) => append(&value.place(), text),
        Value::GDay(value) => append(&value.place(), text),
        Value::GMonth(value) => append(&value.place(), text),
        Value::String(_)
        | Value::Boolean(_)
        | Value::Decimal(_)
        | Value::Duration(_)
        | Value::HexBinary(_)
        | Value::Base64Binary(_)
        | Value::AnyUri(_)
        | Value::QName(_)
        | Value::Notation(_)
        | Value::List(_) => atomic.append_to(text),
    }
}

/// Writes the stable text of the key.
impl fmt::Display for EqualityKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}
