//! The operations of a datatype on a literal. The work is done in [`assess`](crate::assess).

use crate::{
    Context,
    Error,
    SimpleType,
    TypedValue,
    Value,
    assess::{
        call::Call,
        canonical,
        entity::EntityCheck,
        literal::{self, Reading},
        normalization,
    },
    context::PARTIAL,
    definition::Assessment,
};
use alloc::borrow::Cow;

impl SimpleType {
    /// Checks that a literal is in the lexical space of the datatype, and builds no value where none is needed.
    ///
    /// Whitespace isn't trimmed. For a text from an XML document,
    /// [`normalize_white_space`](SimpleType::normalize_white_space) collapses the whitespace first.
    ///
    /// A literal whose value is beyond a limit of the crate is accepted if it is in the lexical space. The answer is only left
    /// open if a facet has to know the value. A pattern, the length of a list and `explicitTimezone` never need it.
    ///
    /// ```
    /// # #[cfg(feature = "patterns")] {
    /// use xsd_rs::{Datatype, facet::FacetKind};
    ///
    /// let postcode = Datatype::Token.restrict().pattern("[0-9]{5}").build()?;
    /// assert!(postcode.validate("10115").is_ok());
    ///
    /// let error = postcode.validate("1011").unwrap_err();
    /// assert_eq!(error.facet(), Some(FacetKind::Pattern));
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Lexical`](crate::error::ErrorKind::Lexical) or [`Facet`](crate::error::ErrorKind::Facet) for a literal
    /// that is not valid, [`Unsupported`](crate::error::ErrorKind::Unsupported) when a limit keeps the crate from
    /// deciding, [`NotationNotEnumerated`](crate::error::ErrorKind::NotationNotEnumerated) for `xs:NOTATION`, and
    /// [`NeedsContext`](crate::error::ErrorKind::NeedsContext) when a facet asks for something that needs a
    /// [`Context`].
    #[inline]
    pub fn validate(&self, literal: &str) -> Result<(), Error> {
        literal::check(self, literal, Call::new(&PARTIAL).accepting(EntityCheck::AnyName))
    }

    /// Checks a literal with what `context` knows. A name that the context says is not declared is refused.
    ///
    /// It refuses what [`parse_in`](SimpleType::parse_in) refuses as not valid. Something that the context doesn't know isn't a
    /// refusal, unless a facet asks for it. So under [`Context::partial`] the form of a name is enough, as it is for
    /// [`validate`](SimpleType::validate). A union accepts a name that is not declared when another member type accepts the
    /// literal.
    ///
    /// ```
    /// use xsd_rs::{Context, Datatype};
    ///
    /// let schema = Context::new().namespace("ex", "http://example.org/");
    /// let colour = Datatype::QName
    ///     .restrict_in(&schema)
    ///     .enumeration(["ex:red", "ex:green"])
    ///     .build()?;
    ///
    /// // A document may bind another prefix to the same namespace.
    /// let document = Context::new().default_namespace("http://example.org/");
    /// assert!(colour.validate_in("red", &document).is_ok());
    /// assert!(colour.validate_in("blue", &document).is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`validate`](SimpleType::validate), and [`Undeclared`](crate::error::ErrorKind::Undeclared) when the context says
    /// that a name in the literal is not declared.
    #[inline]
    pub fn validate_in(&self, literal: &str, context: &Context<'_>) -> Result<(), Error> {
        let entities = if self.needs_declarations() && context.refuses_names() {
            EntityCheck::NotRefused
        } else {
            EntityCheck::AnyName
        };
        literal::check(self, literal, Call::new(context).accepting(entities))
    }

    /// Reads a literal as a value. Whitespace isn't trimmed.
    ///
    /// For a text from an XML document, [`normalize_white_space`](SimpleType::normalize_white_space) collapses the whitespace
    /// first. The position in an error counts in the text that is given here.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let percentage = Datatype::Integer
    ///     .restrict()
    ///     .min_inclusive(0)
    ///     .max_inclusive(100)
    ///     .build()?;
    /// let known_or_not = SimpleType::union_of([
    ///     percentage,
    ///     Datatype::Token
    ///         .restrict()
    ///         .enumeration(["unknown"])
    ///         .build()?,
    /// ])?;
    /// assert_eq!(known_or_not.parse("40")?.to_string(), "40");
    /// assert_eq!(known_or_not.parse("unknown")?.to_string(), "unknown");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the errors of [`validate`](SimpleType::validate), [`Unsupported`](crate::error::ErrorKind::Unsupported)
    /// for a value beyond a limit of the crate, [`NeedsContext`](crate::error::ErrorKind::NeedsContext) for a value
    /// that depends on a [`Context`], and [`NoSingleValue`](crate::error::ErrorKind::NoSingleValue) for
    /// `xs:anySimpleType` and `xs:anyAtomicType`.
    #[inline]
    pub fn parse(&self, literal: &str) -> Result<Value, Error> {
        self.parse_in(literal, &PARTIAL)
    }

    /// Reads a literal as a value, with what `context` knows about it.
    ///
    /// ```
    /// use xsd_rs::{Context, Datatype, SimpleType};
    ///
    /// let names = SimpleType::list_of(Datatype::QName)?;
    /// let context = Context::new().namespace("ex", "http://example.org/");
    /// let value = names.parse_in("ex:red ex:green", &context)?;
    /// assert_eq!(
    ///     value.to_string(),
    ///     "{http://example.org/}red {http://example.org/}green"
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`parse`](SimpleType::parse), and [`Undeclared`](crate::error::ErrorKind::Undeclared) when the context says
    /// that a name in the literal is not declared.
    #[inline]
    pub fn parse_in(&self, literal: &str, context: &Context<'_>) -> Result<Value, Error> {
        literal::read(self, literal, Call::new(context).accepting(EntityCheck::Declared))
    }

    /// Reads a literal and keeps the datatype with the value. Whitespace isn't trimmed.
    ///
    /// # Errors
    ///
    /// As [`parse`](SimpleType::parse).
    #[inline]
    pub fn parse_typed(&self, literal: &str) -> Result<TypedValue, Error> {
        self.parse_typed_in(literal, &PARTIAL)
    }

    /// Reads a literal with what `context` knows, and keeps the datatype with the value.
    ///
    /// ```
    /// use xsd_rs::{Context, Datatype, SimpleType};
    ///
    /// let names = SimpleType::list_of(Datatype::QName)?;
    /// let context = Context::new().default_namespace("http://example.org/");
    /// let typed = names.parse_typed_in("red green", &context)?;
    /// assert_eq!(typed.value().items().len(), 2);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`parse_in`](SimpleType::parse_in).
    #[inline]
    pub fn parse_typed_in(&self, literal: &str, context: &Context<'_>) -> Result<TypedValue, Error> {
        canonical::assess_to_write(self, literal, &Call::new(context)).map(TypedValue::from_assessment)
    }

    /// Reads a literal as a value, and says which member type of a union gave it. The literal is taken as given,
    /// whitespace included.
    ///
    /// [`Assessment`] has an example.
    ///
    /// # Errors
    ///
    /// As [`parse`](SimpleType::parse).
    #[inline]
    pub fn assess(&self, literal: &str) -> Result<Assessment, Error> {
        self.assess_in(literal, &PARTIAL)
    }

    /// Reads a literal as a value with what `context` knows about it, and says which member type of a union gave it.
    ///
    /// ```
    /// use xsd_rs::{Context, Datatype, SimpleType};
    ///
    /// let name_or_number = SimpleType::union_of([Datatype::Integer, Datatype::QName])?;
    /// let context = Context::new().default_namespace("http://example.org/");
    /// let assessment = name_or_number.assess_in("colour", &context)?;
    /// assert_eq!(*assessment.member_type(), Datatype::QName);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`parse_in`](SimpleType::parse_in).
    #[inline]
    pub fn assess_in(&self, literal: &str, context: &Context<'_>) -> Result<Assessment, Error> {
        let Reading { value, members } = literal::assess(self, literal, Call::new(context).accepting(EntityCheck::Declared))?;
        Ok(Assessment::new(value, self.clone(), members))
    }

    /// The canonical spelling of a literal. It is borrowed when the literal has it already.
    ///
    /// Two literals have the same canonical spelling exactly when their values are identical. This holds for every
    /// datatype without a union in it. The canonical spelling of a union can read back as another value, because an
    /// earlier member type can accept it. Store the value, or the member type of an [`Assessment`](crate::definition::Assessment)
    /// beside the text. Whitespace isn't trimmed.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let prices = SimpleType::list_of(Datatype::Decimal)?;
    /// assert_eq!(prices.canonicalize("1.0 02.50 3")?, "1 2.5 3");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the errors of [`parse`](SimpleType::parse), and [`NoCanonicalForm`](crate::error::ErrorKind::NoCanonicalForm) for
    /// `xs:QName`, `xs:NOTATION`, `xs:anySimpleType` and `xs:anyAtomicType`, and where a pattern refuses the canonical
    /// representation. A union also has the errors that [`canonical_text`](SimpleType::canonical_text) names for it. A literal of
    /// `xs:ENTITY` or `xs:ENTITIES` is returned as it is, without a context.
    #[inline]
    pub fn canonicalize<'l>(&self, literal: &'l str) -> Result<Cow<'l, str>, Error> {
        self.canonicalize_in(literal, &PARTIAL)
    }

    /// The canonical spelling of a literal, with what `context` knows about it.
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
    /// assert_eq!(
    ///     past.canonicalize_in("2025-05-31-00:00", &context)?,
    ///     "2025-05-31Z"
    /// );
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`canonicalize`](SimpleType::canonicalize), and [`Undeclared`](crate::error::ErrorKind::Undeclared) when a facet or a union asks
    /// for a name that the context says is not declared.
    #[inline]
    pub fn canonicalize_in<'l>(&self, literal: &'l str, context: &Context<'_>) -> Result<Cow<'l, str>, Error> {
        canonical::canonicalize(self, literal, &Call::new(context))
    }

    /// Whether a literal has the canonical spelling, which is the one that [`canonicalize`](SimpleType::canonicalize) returns.
    /// Whitespace isn't trimmed.
    ///
    /// Nothing is allocated for a canonical literal of a built-in datatype.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let prices = SimpleType::list_of(Datatype::Decimal)?;
    /// assert!(prices.is_canonical("1 2.5 3")?);
    /// assert!(!prices.is_canonical("1.0 2.5 3")?);
    /// assert!(prices.is_canonical("1,0").is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`canonicalize`](SimpleType::canonicalize). A literal that is not valid is an error and never `false`.
    pub fn is_canonical(&self, literal: &str) -> Result<bool, Error> {
        self.is_canonical_in(literal, &PARTIAL)
    }

    /// Whether a literal has the canonical spelling, with what `context` knows about it.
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
    /// assert!(past.is_canonical_in("2025-05-31Z", &context)?);
    /// assert!(!past.is_canonical_in("2025-05-31-00:00", &context)?);
    /// assert!(past.is_canonical_in("2025-06-02Z", &context).is_err());
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`canonicalize_in`](SimpleType::canonicalize_in). A literal that is not valid is an error and never `false`.
    pub fn is_canonical_in(&self, literal: &str, context: &Context<'_>) -> Result<bool, Error> {
        self.canonicalize_in(literal, context).map(|canonical| canonical == literal)
    }

    /// The text as the facet `whiteSpace` of the datatype leaves it. It is borrowed when nothing changes.
    ///
    /// The other operations never do this. A schema processor does it with the text of an element or an attribute
    /// before it validates (XSD 1.1 Part 1 section 3.1.4). RDF and JSON-LD don't.
    ///
    /// The position in an error counts in the text that this returns. To show the place in the document, add the whitespace that
    /// was removed.
    ///
    /// A union has no `whiteSpace` of its own. The first member type that accepts the result decides how the text is changed. If
    /// none accepts it, the text stays as it is.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let numbers = SimpleType::list_of(Datatype::Integer)?;
    /// let attribute = "\n  1 2\t3 ";
    /// assert!(numbers.validate(attribute).is_err());
    /// assert_eq!(numbers.normalize_white_space(attribute), "1 2 3");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn normalize_white_space<'l>(&self, text: &'l str) -> Cow<'l, str> {
        self.normalize_white_space_in(text, &PARTIAL)
    }

    /// The text as the facet `whiteSpace` leaves it, where `context` helps to find the member type of a union.
    ///
    /// If no member type accepts the result, the first one counts that refuses it only because `context` doesn't declare a name.
    ///
    /// ```
    /// use xsd_rs::{Context, Datatype, SimpleType};
    ///
    /// let schema = Context::new().namespace("ex", "http://example.org/");
    /// let colour = Datatype::QName
    ///     .restrict_in(&schema)
    ///     .enumeration(["ex:red", "ex:green"])
    ///     .build()?;
    /// let colour_or_text = SimpleType::union_of([colour, SimpleType::from(Datatype::String)])?;
    /// assert_eq!(
    ///     colour_or_text.normalize_white_space_in(" ex:red ", &schema),
    ///     "ex:red"
    /// );
    /// assert_eq!(
    ///     colour_or_text.normalize_white_space_in(" ex:blue ", &schema),
    ///     " ex:blue "
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn normalize_white_space_in<'l>(&self, text: &'l str, context: &Context<'_>) -> Cow<'l, str> {
        let normalized = normalization::normalize(self, text, Call::new(context).accepting(EntityCheck::Declared));
        normalized.unwrap_or(Cow::Borrowed(text))
    }
}
