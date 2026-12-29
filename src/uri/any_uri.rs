//! `xs:anyURI`.

use crate::{text_value::text_type, uri::legacy_extended, xml_chars, xsd_type::total_cmp};
use alloc::{borrow::Cow, string::String};
use iri_rs::{Iri, IriRef, error::SyntaxError};

/// A value of `xs:anyURI`, a reference to a resource (XSD 1.1 Part 2 section 3.3.17).
///
/// Every string of XML characters is a valid one, even if it breaks the grammar of RFC 3987.
/// [`to_iri_ref`](AnyUri::to_iri_ref) says whether the text follows that grammar. Two values are equal when their texts
/// are the same. The facet `length` counts characters, as `chars().count()` does, while `len` of `str` counts bytes.
///
/// ```
/// use xsd_rs::uri::AnyUri;
///
/// let home: AnyUri = xsd_rs::parse("http://example.org/caf\u{e9}")?;
/// assert!(home.to_iri_ref().is_ok());
///
/// let draft: AnyUri = xsd_rs::parse("../my draft")?;
/// assert!(draft.to_iri_ref().is_err());
/// assert_eq!(draft.to_escaped(), "../my%20draft");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[doc(alias("Url", "Iri"))]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct AnyUri(String);

impl AnyUri {
    /// The value as an IRI reference that borrows the text.
    ///
    /// Only the grammar of RFC 3987 is checked. It has the seven bidirectional formatting characters U+200E, U+200F and
    /// U+202A to U+202E, which section 4.1 of the RFC forbids in an IRI. So a text with one of them is returned here,
    /// although it can be displayed as if it were another address. [`to_escaped`](AnyUri::to_escaped) replaces them.
    ///
    /// ```
    /// use xsd_rs::uri::AnyUri;
    ///
    /// let address: AnyUri = xsd_rs::parse("http://example.org/\u{202e}x")?;
    /// assert!(address.to_iri_ref().is_ok());
    /// assert_eq!(address.to_escaped(), "http://example.org/%E2%80%AEx");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the error of `iri-rs` with the place and the reason, if the text breaks the grammar.
    pub fn to_iri_ref(&self) -> Result<IriRef<&str>, SyntaxError> {
        IriRef::parse(self.as_str())
    }

    /// The text with each character percent-encoded that a legacy extended IRI may hold and an IRI may not.
    ///
    /// A space is one of these characters, which LEIRI section 5 lists, and section 4 says how to encode them. Those
    /// for private use stay in the query, where an IRI may hold them too. The text is borrowed if there is nothing to
    /// encode.
    ///
    /// This is the first step from a value to the address of a resource, and
    /// [`IriRef::to_uri`](iri_rs::Identifier::to_uri) is the second. Section 4 asks to take it only when it's necessary
    /// and as late as possible, so keep the value and pass that on. The result may still not be an IRI reference, as
    /// with `%zz`.
    #[doc(alias = "percent_encode")]
    #[must_use]
    pub fn to_escaped(&self) -> Cow<'_, str> {
        legacy_extended::escaped(self)
    }
}

text_type! {
    AnyUri as AnyUri, xml_chars::string, from [], into [];
}

total_cmp! {
    uri::AnyUri: "http://example.org/b", "http://example.org/a";
}

/// Writes `From` for each kind of identifier, owned and borrowed. Every one that `iri-rs` has checked is a string of XML
/// characters.
macro_rules! from_identifier {
    ($($identifier:ty),+) => {
        $(
            /// The text of an IRI or IRI reference of `iri-rs`. One that `iri-rs` has checked is always a valid literal.
            ///
            /// The text is not checked again. An identifier from `parse_unchecked` of `iri-rs` is taken as it is, so its
            /// maker answers for a character that XML forbids.
            impl From<$identifier> for AnyUri {
                fn from(identifier: $identifier) -> AnyUri {
                    AnyUri::from_checked(identifier.into_inner().into())
                }
            }
        )+
    };
}

from_identifier!(Iri, Iri<&str>, IriRef, IriRef<&str>);
