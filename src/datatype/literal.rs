//! The operations of a built-in datatype on a literal, which are those of [`SimpleType`].

use crate::{Context, Datatype, Error, SimpleType, TypedValue, Value};
use alloc::borrow::Cow;

impl Datatype {
    /// Checks that a literal is in the lexical space of the datatype, and builds no value.
    ///
    /// Whitespace isn't trimmed. For a text from an XML document,
    /// [`normalize_white_space`](Datatype::normalize_white_space) collapses the whitespace first. The position in an error
    /// counts in the text that is given here.
    ///
    /// A literal whose value is beyond a limit of the crate is accepted when it is in the lexical space. So is a name whose
    /// prefix or whose entity nobody has declared. [`validate_in`](Datatype::validate_in) refuses that one.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// assert!(Datatype::Date.validate("2002-10-10").is_ok());
    /// assert!(Datatype::Date.validate(" 2002-10-10").is_err());
    ///
    /// let error = Datatype::Date.validate("2002-02-30").unwrap_err();
    /// assert_eq!(error.position(), Some(8));
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Lexical`](crate::error::ErrorKind::Lexical) for a literal that is not valid, and
    /// [`NotationNotEnumerated`](crate::error::ErrorKind::NotationNotEnumerated) for `xs:NOTATION`.
    #[inline]
    pub fn validate(self, literal: &str) -> Result<(), Error> {
        SimpleType::from(self).validate(literal)
    }

    /// Checks a literal with what `context` knows. A name that the context says is not declared is refused.
    ///
    /// It refuses what [`parse_in`](Datatype::parse_in) refuses as not valid. Something that the context doesn't know isn't a
    /// refusal, so under [`Context::partial`] the form of a name is enough.
    ///
    /// ```
    /// use xsd_rs::{Context, Datatype, error::ErrorKind};
    ///
    /// let context = Context::new().namespace("ex", "http://example.org/");
    /// assert!(Datatype::QName.validate_in("ex:colour", &context).is_ok());
    ///
    /// let error = Datatype::QName
    ///     .validate_in("dc:title", &context)
    ///     .unwrap_err();
    /// assert_eq!(error.kind(), ErrorKind::Undeclared);
    /// assert!(Datatype::QName.validate("dc:title").is_ok());
    /// ```
    ///
    /// # Errors
    ///
    /// As [`validate`](Datatype::validate), and [`Undeclared`](crate::error::ErrorKind::Undeclared) when the context says
    /// that a name in the literal is not declared.
    #[inline]
    pub fn validate_in(self, literal: &str, context: &Context<'_>) -> Result<(), Error> {
        SimpleType::from(self).validate_in(literal, context)
    }

    /// Reads a literal as a value. Whitespace isn't trimmed.
    ///
    /// For a text from an XML document, [`normalize_white_space`](Datatype::normalize_white_space) collapses the whitespace
    /// first. The position in an error counts in the text that is given here.
    ///
    /// ```
    /// use xsd_rs::{Datatype, Value};
    ///
    /// let value = Datatype::Date.parse("2002-10-10")?;
    /// assert!(matches!(value, Value::Date(date) if date.year() == 2002));
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the errors of [`validate`](Datatype::validate), [`Unsupported`](crate::error::ErrorKind::Unsupported)
    /// for a value beyond a limit of the crate, [`NeedsContext`](crate::error::ErrorKind::NeedsContext) for `xs:QName`,
    /// `xs:ENTITY` and `xs:ENTITIES`, which need [`parse_in`](Datatype::parse_in), and
    /// [`NoSingleValue`](crate::error::ErrorKind::NoSingleValue) for `xs:anySimpleType` and `xs:anyAtomicType`.
    #[inline]
    pub fn parse(self, literal: &str) -> Result<Value, Error> {
        SimpleType::from(self).parse(literal)
    }

    /// Reads a literal as a value, with what `context` knows about it.
    ///
    /// ```
    /// use xsd_rs::{Context, Datatype};
    ///
    /// let context = Context::new().namespace("ex", "http://example.org/");
    /// let name = Datatype::QName.parse_in("ex:colour", &context)?;
    /// assert_eq!(name.to_string(), "{http://example.org/}colour");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`parse`](Datatype::parse), and [`Undeclared`](crate::error::ErrorKind::Undeclared) when the context says
    /// that a name in the literal is not declared.
    #[inline]
    pub fn parse_in(self, literal: &str, context: &Context<'_>) -> Result<Value, Error> {
        SimpleType::from(self).parse_in(literal, context)
    }

    /// Reads a literal and keeps the datatype with the value. Whitespace isn't trimmed.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let date = Datatype::Date.parse_typed("2002-10-10+00:00")?;
    /// assert_eq!(
    ///     (date.nearest_built_in(), date.to_string()),
    ///     (Datatype::Date, String::from("2002-10-10Z"))
    /// );
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`parse`](Datatype::parse).
    #[inline]
    pub fn parse_typed(self, literal: &str) -> Result<TypedValue, Error> {
        SimpleType::from(self).parse_typed(literal)
    }

    /// Reads a literal with what `context` knows, and keeps the datatype with the value.
    ///
    /// ```
    /// use xsd_rs::{Context, Datatype};
    ///
    /// let context = Context::new().namespace("ex", "http://example.org/");
    /// let name = Datatype::QName.parse_typed_in("ex:colour", &context)?;
    /// assert_eq!(name.to_string(), "{http://example.org/}colour");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`parse_in`](Datatype::parse_in).
    #[inline]
    pub fn parse_typed_in(self, literal: &str, context: &Context<'_>) -> Result<TypedValue, Error> {
        SimpleType::from(self).parse_typed_in(literal, context)
    }

    /// The canonical spelling of a literal. It is borrowed when the literal has it already.
    ///
    /// Two literals have the same canonical spelling exactly when their values are identical. The literal is taken as
    /// given, whitespace included.
    ///
    /// The canonical spelling of an `xs:decimal`, of an integer and of a finite `xs:float` or `xs:double` is a number of
    /// JSON (RFC 8259 section 6). `INF`, `-INF` and `NaN` are not. A library for JSON can round a long one all the same, as
    /// `serde_json` does without its feature `arbitrary_precision`.
    ///
    /// ```
    /// use std::borrow::Cow;
    /// use xsd_rs::Datatype;
    ///
    /// assert_eq!(Datatype::Decimal.canonicalize("+007.50")?, "7.5");
    /// assert_eq!(
    ///     Datatype::DateTime.canonicalize("1999-12-31T24:00:00")?,
    ///     "2000-01-01T00:00:00"
    /// );
    /// assert!(matches!(
    ///     Datatype::Integer.canonicalize("7")?,
    ///     Cow::Borrowed("7")
    /// ));
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the errors of [`parse`](Datatype::parse), and [`NoCanonicalForm`](crate::error::ErrorKind::NoCanonicalForm) for
    /// `xs:QName`, `xs:NOTATION`, `xs:anySimpleType` and `xs:anyAtomicType`. A literal of `xs:ENTITY` or `xs:ENTITIES`
    /// is returned as it is.
    #[inline]
    pub fn canonicalize(self, literal: &str) -> Result<Cow<'_, str>, Error> {
        SimpleType::from(self).canonicalize(literal)
    }

    /// Whether a literal has the canonical spelling, which is the one that [`canonicalize`](Datatype::canonicalize) returns. The
    /// literal is taken as given, whitespace included.
    ///
    /// Nothing is allocated for a canonical literal.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// assert!(Datatype::Double.is_canonical("1.0E2")?);
    /// assert!(!Datatype::Double.is_canonical("100")?);
    /// assert!(Datatype::Double.is_canonical("1,0").is_err());
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`canonicalize`](Datatype::canonicalize). A literal that is not valid is an error and never `false`.
    pub fn is_canonical(self, literal: &str) -> Result<bool, Error> {
        SimpleType::from(self).is_canonical(literal)
    }

    /// The text as the facet `whiteSpace` of the datatype leaves it. It is borrowed when nothing changes.
    ///
    /// The other operations never do this. A schema processor does it with the text of an element or an attribute
    /// before it validates (XSD 1.1 Part 1 section 3.1.4). RDF and JSON-LD do not.
    ///
    /// The position of an error counts in the text that this returns. A program that shows the place in the document has to add
    /// the whitespace that is gone.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let attribute = " 2002-10-10\n";
    /// let literal = Datatype::Date.normalize_white_space(attribute);
    /// assert_eq!(literal, "2002-10-10");
    /// assert!(Datatype::Date.validate(&literal).is_ok());
    /// ```
    #[must_use]
    pub fn normalize_white_space(self, text: &str) -> Cow<'_, str> {
        SimpleType::from(self).normalize_white_space(text)
    }
}
