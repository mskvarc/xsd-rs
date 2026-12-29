//! The key of a value under identity.

use crate::{Value, key::text::key};
use alloc::string::String;
use core::fmt;

/// A key that two values share exactly when they are identical.
///
/// `1.0` and `1` share one. `12:00:00Z` and `13:00:00+01:00` don't, although they are equal, and neither do the two
/// zeros of `xs:double`. NaN has a key, because it's identical to itself. The order of keys isn't the order of the
/// values.
///
/// ```
/// use std::collections::HashSet;
/// use xsd_rs::Datatype;
///
/// let mut seen = HashSet::new();
/// for literal in ["1", "1.0", "NaN", "NaN", "-0", "0"] {
///     seen.insert(Datatype::Double.parse(literal)?.identity_key());
/// }
/// assert_eq!(seen.len(), 4);
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdentityKey(String);

impl IdentityKey {
    /// The key of the value with these items, as [`Value::identity_key`] gives it.
    pub(crate) fn of(items: &[Value]) -> IdentityKey {
        IdentityKey(key(items, Value::append_to))
    }

    /// The stable text of the key.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let stored = String::from(Datatype::Decimal.parse("1.0")?.identity_key());
    /// assert_eq!(
    ///     Datatype::Integer.parse("1")?.identity_key().as_str(),
    ///     stored
    /// );
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The stable text of the key.
impl From<IdentityKey> for String {
    fn from(key: IdentityKey) -> String {
        key.0
    }
}

impl Value {
    /// The key that two values share exactly when they are identical.
    #[doc(alias = "hash")]
    #[must_use]
    pub fn identity_key(&self) -> IdentityKey {
        IdentityKey::of(self.items())
    }
}

/// Writes the stable text of the key.
impl fmt::Display for IdentityKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}
