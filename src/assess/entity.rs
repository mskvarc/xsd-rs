//! Whether the names of entities have to be declared.

use crate::{Context, Error, Value, error::ErrorKind, name::Entity};

/// Which names are accepted as values of `xs:ENTITY`.
///
/// Every `xs:NCName` is a literal of that datatype, and its canonical representation is the name itself. But a name is a value
/// only when the document declares an unparsed entity with it (XSD 1.1 Part 2 section 3.4.11). So an operation that needs no
/// value can accept a name without a declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EntityCheck {
    /// Only a name that the context declares.
    Declared,
    /// Every name except one that the context knows to be undeclared.
    NotRefused,
    /// Every name.
    AnyName,
    /// Every name, inside a union too. This is for a definition, because it belongs to no document.
    NoDocument,
}

impl EntityCheck {
    /// The names that the member types of a union accept.
    ///
    /// They are the declared ones, whatever holds for the union. When a name is not declared, the next member type gives its
    /// value.
    pub(super) fn in_union(self) -> EntityCheck {
        match self {
            EntityCheck::Declared | EntityCheck::NotRefused | EntityCheck::AnyName => EntityCheck::Declared,
            EntityCheck::NoDocument => EntityCheck::NoDocument,
        }
    }
}

/// Checks that the context declares an entity for each of the items, which are names.
///
/// # Errors
///
/// Returns [`ValueSpace`](ErrorKind::ValueSpace) for a name that is not declared, and
/// [`NeedsContext`](ErrorKind::NeedsContext) when the context does not know whether it is.
pub(super) fn check_declared(items: &[Value], context: &Context<'_>) -> Result<(), Error> {
    for item in items {
        if let Value::String(name) = item
            && let Err(error) = Entity::check_declared(name, context)
        {
            return Err(error.violation_as(ErrorKind::ValueSpace));
        }
    }
    Ok(())
}
