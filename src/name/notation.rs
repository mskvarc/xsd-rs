//! `xs:NOTATION`.

use crate::{
    Context,
    Datatype,
    Error,
    XsdType,
    error::{ErrorKind, cause::Declaration},
    name::QName,
    xsd_type::{
        sealed::{Internal, LexicalMapping},
        total_cmp,
    },
};
use core::{cmp::Ordering, fmt};

/// A value of `xs:NOTATION`, the name of a notation that a schema declares (XSD 1.1 Part 2 section 3.3.19).
///
/// The Recommendation forbids validating a literal against `xs:NOTATION` itself, so [`parse`](crate::parse) and
/// [`parse_in`](crate::parse_in) refuse every literal. A restriction with an enumeration reads literals, and
/// [`Notation::resolve`] reads a single name.
///
/// ```
/// use xsd_rs::{
///     Context,
///     name::{Notation, QName},
/// };
///
/// let gif = QName::new("http://example.org/", "gif")?;
/// let context = Context::new()
///     .namespace("ex", "http://example.org/")
///     .notation(gif.clone());
/// assert_eq!(*Notation::resolve("ex:gif", &context)?.name(), gif);
/// assert!(Notation::resolve("ex:png", &context).is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Notation(QName);

impl Notation {
    /// The notation that a qualified name such as `ex:gif` stands for in the context.
    ///
    /// # Errors
    ///
    /// Returns [`Lexical`](ErrorKind::Lexical) for a literal that isn't a valid `xs:QName`,
    /// [`Undeclared`](ErrorKind::Undeclared) when the context says that the prefix or the notation is undeclared, and
    /// [`NeedsContext`](ErrorKind::NeedsContext) when it doesn't know.
    pub fn resolve(literal: &str, context: &Context<'_>) -> Result<Notation, Error> {
        let name = QName::resolve(literal, context, Datatype::Notation)?;
        context
            .check_notation(&name)
            .map_err(|kind| Error::because(kind, Datatype::Notation, Declaration::Notation))?;
        Ok(Notation(name))
    }

    /// The notation of a literal of a datatype whose enumerated values are declared, so that the context is asked for the
    /// prefix alone.
    pub(crate) fn read_name(literal: &str, context: &Context<'_>) -> Result<Notation, Error> {
        QName::resolve(literal, context, Datatype::Notation).map(Notation)
    }

    /// The notation with this name, for when you know that the schema declares it. Nothing checks that.
    #[must_use]
    pub fn assume_declared(name: QName) -> Notation {
        Notation(name)
    }

    /// The namespace name and local part that the schema declares the notation with.
    #[must_use]
    pub fn name(&self) -> &QName {
        &self.0
    }
}

/// Only a restriction with an enumeration validates literals (XSD 1.1 Part 2 section 3.3.19), so the datatype itself has
/// none.
impl LexicalMapping for Notation {
    fn check(_: &str, _: Internal) -> Result<(), Error> {
        Err(Error::new(ErrorKind::NotationNotEnumerated, Datatype::Notation))
    }

    fn read(_: &str, _: &Context<'_>, _: Internal) -> Result<Notation, Error> {
        Err(Error::new(ErrorKind::NotationNotEnumerated, Datatype::Notation))
    }

    fn is_canonical(_: &str, _: Internal) -> bool {
        false
    }
}

impl XsdType for Notation {
    const DATATYPE: Datatype = Datatype::Notation;

    fn total_cmp(&self, other: &Notation) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

total_cmp! {
    /// use xsd_rs::name::{Notation, QName};
    ///
    /// let mut values = vec![
    ///     Notation::assume_declared(QName::new("", "png")?),
    ///     Notation::assume_declared(QName::new("", "gif")?),
    /// ];
    /// values.sort_by(Notation::total_cmp);
    /// assert_eq!(values[0].name().local_part(), "gif");
    Notation
}

/// The name of the notation.
impl From<Notation> for QName {
    fn from(notation: Notation) -> QName {
        notation.0
    }
}

/// Writes the name as [`QName`] does. The text isn't a valid literal.
impl fmt::Display for Notation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}
