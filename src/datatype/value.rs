//! The operations of a built-in datatype on a value, which are those of [`SimpleType`].

use crate::{Context, Datatype, Error, SimpleType, Value};
use alloc::string::String;

impl Datatype {
    /// Whether a value is in the value space of the datatype. [`TypedValue::new`](crate::TypedValue::new) also
    /// says why it is not.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let value = Datatype::Integer.parse("300")?;
    /// assert!(Datatype::Short.contains(&value)?);
    /// assert!(!Datatype::Byte.contains(&value)?);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// A list of one item and that item are the same value (XSD 1.1 Part 2 section 2.4.1.2), so `xs:NMTOKEN` has the value of
    /// the literal `a` of `xs:NMTOKENS`.
    ///
    /// # Errors
    ///
    /// Returns [`NeedsContext`](crate::error::ErrorKind::NeedsContext) for `xs:ENTITY` and `xs:ENTITIES`, which need
    /// [`contains_in`](Datatype::contains_in).
    pub fn contains(self, value: &Value) -> Result<bool, Error> {
        SimpleType::from(self).contains(value)
    }

    /// Whether a value is in the value space of the datatype, with what `context` knows. Only `xs:ENTITY` and
    /// `xs:ENTITIES` ask it.
    ///
    /// ```
    /// use xsd_rs::{Context, Datatype, Value, text::XmlString};
    ///
    /// let context = Context::new().unparsed_entity("logo");
    /// let text = |text: &str| XmlString::try_from(text).map(Value::from);
    /// assert!(Datatype::Entity.contains_in(&text("logo")?, &context)?);
    /// assert!(!Datatype::Entity.contains_in(&text("photo")?, &context)?);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`NeedsContext`](crate::error::ErrorKind::NeedsContext) for `xs:ENTITY` and `xs:ENTITIES` when the context does not
    /// know whether the entity is declared.
    pub fn contains_in(self, value: &Value, context: &Context<'_>) -> Result<bool, Error> {
        SimpleType::from(self).contains_in(value, context)
    }

    /// The canonical representation of a value under the datatype, as [`SimpleType::canonical_text`] gives it.
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](crate::error::ErrorKind::ValueSpace) for a value outside the datatype, and
    /// [`NoCanonicalForm`](crate::error::ErrorKind::NoCanonicalForm) as [`canonicalize`](Datatype::canonicalize) does. No built-in
    /// datatype needs a context for it, `xs:ENTITY` and `xs:ENTITIES` included.
    pub fn canonical_text(self, value: &Value) -> Result<String, Error> {
        SimpleType::from(self).canonical_text(value)
    }
}
