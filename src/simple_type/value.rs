//! The operations of a datatype on a value. The work is done in [`assess`](crate::assess).

use crate::{
    Context,
    Error,
    SimpleType,
    Value,
    assess::{call::Call, canonical, entity::EntityCheck, value::check_value},
    context::PARTIAL,
};
use alloc::string::String;

impl SimpleType {
    /// Whether a value is in the value space of the datatype.
    ///
    /// The number 300 is in `xs:short` and not in `xs:byte`. A pattern constrains literals. A text is its own only
    /// literal, so a pattern that refuses it refuses the value. A value of another kind can have several, so when a
    /// pattern refuses the canonical one the answer is an error and never `false`.
    ///
    /// A list of one item and that item are the same value (XSD 1.1 Part 2 section 2.4.1.2). So `xs:NMTOKEN` has the value of
    /// the literal `a` of `xs:NMTOKENS`, and `xs:NMTOKENS` has that of the literal `a` of `xs:NMTOKEN`.
    ///
    /// A value is in a union when it is in one of the member types (section 2.4.1.3). An assertion of the union or of a list
    /// of unions also asks which member type has the value (section 4.3.13.3). For a text, that is the first one that accepts
    /// it as a literal, if the value of the literal is the text itself. This holds for each text in a list, whatever the other
    /// items are. The first one can also read another value, as `xs:integer` reads a number from the text `1`. In that
    /// case, and for a value that is not a text, it is enough that one member type has the value and the assertion holds under it.
    ///
    /// [`TypedValue::new`](crate::TypedValue::new) also says why a value is refused.
    ///
    /// ```
    /// # #[cfg(feature = "assertions")] {
    /// use xsd_rs::{Datatype, Value, error::ErrorKind, numeric::Decimal};
    ///
    /// let even = Datatype::Integer
    ///     .restrict()
    ///     .assertion("$value mod 2 = 0")
    ///     .build()?;
    /// assert!(even.contains(&Value::from(Decimal::from(42)))?);
    /// assert!(!even.contains(&Value::from(Decimal::new(425, 1)?))?);
    ///
    /// let price = Datatype::Decimal
    ///     .restrict()
    ///     .pattern(r"[0-9]+\.[0-9]{2}")
    ///     .build()?;
    /// let value = price.parse("12.50")?;
    /// let kind = price.contains(&value).map_err(|error| error.kind());
    /// assert_eq!(kind, Err(ErrorKind::NoCanonicalForm));
    ///
    /// let postcode = Datatype::Token.restrict().pattern("[0-9]{5}").build()?;
    /// assert!(!postcode.contains(&Datatype::Token.parse("1234 AB")?)?);
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`NoCanonicalForm`](crate::error::ErrorKind::NoCanonicalForm) when only a pattern stands against a value that is no
    /// text, because it refuses the canonical representation or the value has none. Returns it too when an assertion refuses
    /// a list under one member type of an item, and another member type can have the item.
    /// [`parse_typed`](SimpleType::parse_typed) decides for a literal in both cases.
    ///
    /// Returns [`Unsupported`](crate::error::ErrorKind::Unsupported) when an assertion exceeds a limit, and
    /// [`NeedsContext`](crate::error::ErrorKind::NeedsContext) for `xs:ENTITY`, `xs:ENTITIES` and an assertion that asks for the
    /// current time when there is no clock.
    pub fn contains(&self, value: &Value) -> Result<bool, Error> {
        self.contains_in(value, &PARTIAL)
    }

    /// Whether a value is in the value space of the datatype, with what `context` knows.
    ///
    /// ```
    /// # #[cfg(feature = "assertions")] {
    /// use xsd_rs::{Context, Datatype};
    ///
    /// let past = Datatype::Date
    ///     .restrict()
    ///     .assertion("$value lt current-date()")
    ///     .build()?;
    /// let context = Context::partial().current_date_time(xsd_rs::parse("2025-06-01T12:00:00Z")?);
    /// assert!(past.contains_in(&Datatype::Date.parse("2025-05-31")?, &context)?);
    /// assert!(!past.contains_in(&Datatype::Date.parse("2025-06-02")?, &context)?);
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`contains`](SimpleType::contains).
    pub fn contains_in(&self, value: &Value, context: &Context<'_>) -> Result<bool, Error> {
        match check_value(self, value.items(), Call::new(context).accepting(EntityCheck::Declared)) {
            Ok(()) => Ok(true),
            Err(error) if error.is_violation() => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// The canonical representation of a value under the datatype.
    ///
    /// The same value can have another one under another datatype. For a union it is that of the first member type that
    /// has the value, which can be an earlier one than that which read a literal of it.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let zero = Datatype::Duration.parse("P0Y")?;
    /// assert_eq!(Datatype::Duration.canonical_text(&zero)?, "PT0S");
    /// assert_eq!(Datatype::YearMonthDuration.canonical_text(&zero)?, "P0M");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](crate::error::ErrorKind::ValueSpace) for a value outside the datatype, and
    /// [`NoCanonicalForm`](crate::error::ErrorKind::NoCanonicalForm) as [`canonicalize`](SimpleType::canonicalize) does. Returns
    /// [`Unsupported`](crate::error::ErrorKind::Unsupported) and [`NeedsContext`](crate::error::ErrorKind::NeedsContext) where
    /// [`contains`](SimpleType::contains) does. For a union these errors also come from a member type that cannot tell
    /// whether it has the value, when no earlier one has it. A value of `xs:ENTITY` or `xs:ENTITIES` itself needs no
    /// context.
    pub fn canonical_text(&self, value: &Value) -> Result<String, Error> {
        self.canonical_text_in(value, &PARTIAL)
    }

    /// The canonical representation of a value under the datatype, with what `context` knows.
    ///
    /// ```
    /// # #[cfg(feature = "assertions")] {
    /// use xsd_rs::{Context, Datatype};
    ///
    /// let past = Datatype::Date
    ///     .restrict()
    ///     .assertion("$value lt current-date()")
    ///     .build()?;
    /// let context = Context::partial().current_date_time(xsd_rs::parse("2025-06-01T12:00:00Z")?);
    /// let day = Datatype::Date.parse("2025-05-31-00:00")?;
    /// assert_eq!(past.canonical_text_in(&day, &context)?, "2025-05-31Z");
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`canonical_text`](SimpleType::canonical_text).
    pub fn canonical_text_in(&self, value: &Value, context: &Context<'_>) -> Result<String, Error> {
        canonical::canonical_text(self, value, &Call::new(context))
    }
}
