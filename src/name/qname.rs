//! `xs:QName`.

use crate::{
    Context,
    Datatype,
    Error,
    XsdType,
    canonical_text::write_in_parts,
    error::{ErrorKind, cause::Declaration},
    name::NcName,
    uri::AnyUri,
    xml_chars::names,
    xsd_type::{
        sealed::{Internal, LexicalMapping},
        total_cmp,
    },
};
use core::{cmp::Ordering, fmt};

/// A value of `xs:QName`, a namespace name and a local part (XSD 1.1 Part 2 section 3.3.18).
///
/// The prefix of a literal isn't part of the value. [`parse_in`](crate::parse_in) resolves it with the
/// [`Context`](crate::Context). There's no `FromStr`, because a literal alone never says enough. If you need the
/// prefix, keep the literal in a [`Lexical`](crate::literal::Lexical).
///
/// ```
/// use xsd_rs::{Context, name::QName};
///
/// let context = Context::new().namespace("ex", "http://example.org/");
/// let colour: QName = xsd_rs::parse_in("ex:colour", &context)?;
/// assert_eq!(colour, QName::new("http://example.org/", "colour")?);
/// assert_eq!(colour.to_string(), "{http://example.org/}colour");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
///
/// The datatype has no canonical representation, so `Display` writes `{namespace}local`, which isn't a valid literal.
#[doc(alias("CURIE", "PrefixedName", "ExpandedName"))]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct QName {
    /// The namespace name, which is never empty. `None` for a name in no namespace.
    namespace: Option<AnyUri>,
    /// The local part.
    local_part: NcName,
}

impl QName {
    /// The name `local_part` in `namespace`.
    ///
    /// An empty namespace name gives a name in no namespace, as in Namespaces in XML 1.0 section 6.2.
    ///
    /// ```
    /// use xsd_rs::name::QName;
    ///
    /// let name = QName::new("", "colour")?;
    /// assert_eq!(name.namespace(), None);
    /// assert_eq!(name, QName::without_namespace("colour".parse()?));
    /// assert!(QName::new("http://example.org/", "ex:colour").is_err());
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](ErrorKind::ValueSpace) for a namespace name with a character that XML forbids, and for a
    /// local part that isn't a valid `xs:NCName`.
    pub fn new(namespace: impl AsRef<str>, local_part: &str) -> Result<QName, Error> {
        let namespace = Some(namespace.as_ref()).filter(|name| !name.is_empty());
        match (namespace.map(AnyUri::try_from).transpose(), NcName::try_from(local_part)) {
            (Ok(namespace), Ok(local_part)) => Ok(QName { namespace, local_part }),
            (Err(error), _) | (_, Err(error)) => Err(error.of_part_of(Datatype::QName)),
        }
    }

    /// The name `local_part` in no namespace. This can't fail.
    ///
    /// ```
    /// use xsd_rs::name::QName;
    ///
    /// let name = QName::without_namespace("colour".parse()?);
    /// assert_eq!(name.namespace(), None);
    /// assert_eq!(name.to_string(), "colour");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn without_namespace(local_part: NcName) -> QName {
        QName { namespace: None, local_part }
    }

    /// The name that a literal of `datatype` has in the context (XSD 1.1 Part 2 sections 3.3.18 and 3.3.19).
    pub(super) fn resolve(literal: &str, context: &Context<'_>, datatype: Datatype) -> Result<QName, Error> {
        let (prefix, local_part) = names::q_name(literal).map_err(|fault| Error::lexical(datatype, fault))?;
        let namespace = match (prefix, context.namespace_of(prefix.unwrap_or_default())) {
            (_, Ok(name)) => Some(AnyUri::from_checked(name.into())),
            // A name without a prefix is in no namespace where there is no default one.
            (None, Err(ErrorKind::Undeclared)) => None,
            (Some(_), Err(kind)) => return Err(Error::because(kind, datatype, Declaration::Prefix)),
            (None, Err(kind)) => return Err(Error::because(kind, datatype, Declaration::DefaultNamespace)),
        };
        Ok(QName {
            namespace,
            local_part: NcName::from_checked(local_part.into()),
        })
    }

    /// The name of these two parts, for a caller who knows that the namespace name is not empty.
    pub(crate) fn from_parts(namespace: Option<AnyUri>, local_part: NcName) -> QName {
        QName { namespace, local_part }
    }

    /// The namespace name. `None` for a name in no namespace.
    #[must_use]
    pub fn namespace(&self) -> Option<&str> {
        self.namespace.as_deref()
    }

    /// The local part.
    #[must_use]
    pub fn local_part(&self) -> &str {
        &self.local_part
    }

    /// The namespace name and the local part, which keep their memory.
    pub(crate) fn into_parts(self) -> (Option<AnyUri>, NcName) {
        (self.namespace, self.local_part)
    }
}

/// The production alone decides on a literal, and only its value needs the bindings of the context.
impl LexicalMapping for QName {
    fn check(literal: &str, _: Internal) -> Result<(), Error> {
        names::q_name(literal).map(|_| ()).map_err(|fault| Error::lexical(Datatype::QName, fault))
    }

    fn read(literal: &str, context: &Context<'_>, _: Internal) -> Result<QName, Error> {
        QName::resolve(literal, context, Datatype::QName)
    }

    /// The literals of a value vary with the context, so none of them is the canonical one.
    fn is_canonical(_: &str, _: Internal) -> bool {
        false
    }
}

impl XsdType for QName {
    const DATATYPE: Datatype = Datatype::QName;

    /// The order of the namespace names and then of the local parts. A name in no namespace comes first.
    fn total_cmp(&self, other: &QName) -> Ordering {
        (self.namespace(), self.local_part()).cmp(&(other.namespace(), other.local_part()))
    }
}

total_cmp! {
    /// use xsd_rs::name::QName;
    ///
    /// let mut values = vec![QName::new("http://example.org/", "colour")?, QName::new("", "size")?];
    /// values.sort_by(QName::total_cmp);
    /// assert_eq!(values[0].to_string(), "size");
    QName
}

/// Writes `{namespace}local`, or the local part alone for a name in no namespace. The text isn't a valid literal. A
/// width and a fill apply to the whole.
impl fmt::Display for QName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_in_parts(f, |out| match &self.namespace {
            Some(namespace) => write!(out, "{{{namespace}}}{}", self.local_part),
            None => out.write_str(&self.local_part),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        name::{NcName, QName},
        uri::AnyUri,
    };
    use alloc::string::{String, ToString};

    #[test]
    fn the_text_of_a_name_has_its_namespace_in_braces() {
        let local_part = NcName::from_checked(String::from("colour"));
        let name = QName {
            namespace: Some(AnyUri::from_checked(String::from("http://example.org/"))),
            local_part: local_part.clone(),
        };
        assert_eq!(name.to_string(), "{http://example.org/}colour");
        assert_eq!(QName::without_namespace(local_part).to_string(), "colour");
    }
}
