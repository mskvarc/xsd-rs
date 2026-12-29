//! The classes of faults.

/// The class of a fault, which decides what a caller can do about it.
///
/// Four kinds say that a literal or a value is not valid. They are [`Lexical`](ErrorKind::Lexical),
/// [`Facet`](ErrorKind::Facet), [`ValueSpace`](ErrorKind::ValueSpace) and [`Undeclared`](ErrorKind::Undeclared). The
/// others never say so. A caller who has to tell the two apart asks
/// [`Error::is_violation`](crate::Error::is_violation), which also sorts a kind that a later version adds.
///
/// ```
/// use xsd_rs::{Context, Error, error::ErrorKind, name::QName};
///
/// /// What the author of a document can do about a refused name.
/// fn advice(error: &Error) -> &'static str {
///     match error.kind() {
///         ErrorKind::Undeclared => "declare the prefix",
///         ErrorKind::Lexical => "write a local name, or a prefix, a colon and a local name",
///         _ => "report this to the maintainers",
///     }
/// }
///
/// let advice_for = |literal| {
///     xsd_rs::parse_in::<QName>(literal, &Context::new())
///         .map_err(|error| advice(&error))
///         .err()
/// };
/// assert_eq!(advice_for("ex:colour"), Some("declare the prefix"));
/// assert_eq!(advice_for("colour"), None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// The literal is outside the lexical space of a built-in datatype, or no member type of a union accepts it. A number
    /// outside the range of a bounded datatype is such a literal, so `128` is not an `xs:byte`.
    Lexical,
    /// A facet that a user-defined restriction added refuses the literal. [`Error::facet`](crate::Error::facet) names it.
    /// A value that a facet refuses is a [`ValueSpace`](ErrorKind::ValueSpace).
    Facet,
    /// A value, or an argument of a constructor or of a conversion, is not in the value space of the datatype. If a facet
    /// refuses it, [`Error::facet`](crate::Error::facet) names the facet.
    ValueSpace,
    /// The literal or the value is beyond a limit of the crate, which says nothing about its validity.
    /// [`Error::limit`](crate::Error::limit) names the limit.
    Unsupported,
    /// The answer depends on a namespace binding, a notation, an unparsed entity or the current time, and the
    /// [`Context`](crate::Context) does not know it.
    NeedsContext,
    /// The [`Context`](crate::Context) knows that the prefix, the notation or the unparsed entity is not declared. A union
    /// reports it when one member type does and no other one accepts the literal.
    Undeclared,
    /// `xs:NOTATION` itself validates no literal (XSD 1.1 Part 2 section 3.3.19). Only a restriction of it with an
    /// enumeration does.
    NotationNotEnumerated,
    /// The datatype has no canonical representation for the value. A pattern can refuse that representation and accept
    /// another literal of the value, so `contains` and `TypedValue::new` report this kind if they can't tell. A text has only
    /// one literal, so for a text they always can.
    ///
    /// The two also report it for a list whose items have several member types. An assertion can refuse the list under one member
    /// type of an item and accept it under another one, and the crate does not try every combination. The value can have a
    /// canonical representation then.
    NoCanonicalForm,
    /// A literal of `xs:anySimpleType` or of `xs:anyAtomicType` stands for several values, and the Recommendation
    /// prefers none of them.
    NoSingleValue,
    /// A valid value has no exact counterpart in the type of another crate or of `core`, or it has none at another offset from
    /// UTC, because it has no offset. Two values of which only one has an offset have no time between them either.
    NoCounterpart,
}
