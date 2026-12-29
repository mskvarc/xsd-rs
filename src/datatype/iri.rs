//! The IRIs and the names of the built-in datatypes.

use crate::{Datatype, datatype::registry::entry, error::UnknownDatatype};
use core::str::FromStr;
use iri_rs::Iri;

/// The namespace of the built-in datatypes.
pub(crate) const NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema";

/// The second namespace of the built-in datatypes, whose use XSD 1.1 Part 2 section I.1 deprecates.
const DATATYPES_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema-datatypes";

/// The datatypes with their names, by the [`slot`] of the name.
static SLOTS: [Option<(Datatype, &str)>; 128] = {
    let mut slots = [None; 128];
    let datatypes = Datatype::all();
    let mut rest = datatypes.as_slice();
    while let [datatype, others @ ..] = rest {
        let name = datatype.name();
        let slot = slots.split_at_mut(slot(name.as_bytes())).1;
        assert!(matches!(slot, [None, ..]), "two names share a slot");
        if let [first, ..] = slot {
            *first = Some((*datatype, name));
        }
        rest = others;
    }
    slots
};

/// A number below 128 that differs for each two names of datatypes.
///
/// It takes the length, the first, the fourth and the last byte. The factors are the ones for which [`SLOTS`] can be
/// made, and they have no other meaning. The length is reduced first, so that the sum fits 32 bits for a name of any
/// length.
const fn slot(name: &[u8]) -> usize {
    let (Some(first), Some(last)) = (name.first(), name.last()) else {
        return 0;
    };
    let fourth = if let [_, _, _, fourth, ..] = name { *fourth } else { 0 };
    (11 * *first as usize + 16 * *last as usize + fourth as usize + 21 * (name.len() % 128)) % 128
}

impl Datatype {
    /// The IRI of the datatype, `http://www.w3.org/2001/XMLSchema#` followed by its name.
    ///
    /// The method is `const`, so you can keep tables of IRIs in constants.
    ///
    /// ```
    /// use iri_rs::Iri;
    /// use xsd_rs::Datatype;
    ///
    /// const TIMES: [Iri<&str>; 2] = [Datatype::DateTime.iri(), Datatype::DateTimeStamp.iri()];
    /// assert_eq!(TIMES[0], "http://www.w3.org/2001/XMLSchema#dateTime");
    /// ```
    #[doc(alias = "uri")]
    #[must_use]
    pub const fn iri(self) -> Iri<&'static str> {
        entry(self).iri
    }

    /// The datatype with this IRI. `None` for any other text, the IRI of a facet included.
    ///
    /// Pass a `&str`, a `String` or an [`Iri`](iri_rs::Iri) of any storage. The comparison is exact and allocates
    /// nothing. `rdf:langString` is a datatype of RDF and not of XSD, so its IRI gives `None` too.
    ///
    /// ```
    /// use iri_rs::Iri;
    /// use xsd_rs::Datatype;
    ///
    /// let owned: Iri = "http://www.w3.org/2001/XMLSchema#date".parse()?;
    /// assert_eq!(Datatype::from_iri(&owned), Some(Datatype::Date));
    /// assert_eq!(Datatype::from_iri(owned.as_str()), Some(Datatype::Date));
    /// assert_eq!(Datatype::from_iri("http://example.org/date"), None);
    /// # Ok::<(), iri_rs::error::SyntaxError>(())
    /// ```
    #[doc(alias = "from_uri")]
    #[must_use]
    pub fn from_iri(iri: impl AsRef<str>) -> Option<Datatype> {
        Datatype::from_name(iri.as_ref().strip_prefix(NAMESPACE)?.strip_prefix('#')?)
    }

    /// The datatype with this local name, such as `unsignedByte`. Names are case-sensitive and take no prefix.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// assert_eq!(Datatype::from_name("anyURI"), Some(Datatype::AnyUri));
    /// assert_eq!(Datatype::from_name("anyUri"), None);
    /// ```
    #[must_use]
    pub fn from_name(name: &str) -> Option<Datatype> {
        let (datatype, only_name) = SLOTS.get(slot(name.as_bytes())).copied().flatten()?;
        (only_name == name).then_some(datatype)
    }

    /// The datatype with this namespace name and local name, as you get them from an XML document.
    ///
    /// Both namespaces of XSD 1.1 Part 2 section 3.1 work, `http://www.w3.org/2001/XMLSchema` and
    /// `http://www.w3.org/2001/XMLSchema-datatypes`.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let datatype = Datatype::from_expanded_name("http://www.w3.org/2001/XMLSchema", "date");
    /// assert_eq!(datatype, Some(Datatype::Date));
    /// ```
    #[must_use]
    pub fn from_expanded_name(namespace: impl AsRef<str>, name: &str) -> Option<Datatype> {
        match namespace.as_ref() {
            NAMESPACE | DATATYPES_NAMESPACE => Datatype::from_name(name),
            _ => None,
        }
    }
}

/// Reads the name of a datatype, with the prefix `xs:` as `Display` writes it, or without a prefix.
///
/// The comparison is exact. No other prefix is accepted, because only a document says what a prefix stands for. Use
/// [`from_expanded_name`](Datatype::from_expanded_name) with what the document says, and
/// [`from_iri`](Datatype::from_iri) for an IRI.
///
/// ```
/// use xsd_rs::Datatype;
///
/// let datatype: Datatype = "xs:integer".parse()?;
/// assert_eq!(datatype, Datatype::Integer);
/// assert_eq!("integer".parse(), Ok(datatype));
/// assert_eq!(datatype.to_string().parse(), Ok(datatype));
/// assert!("xsd:integer".parse::<Datatype>().is_err());
/// # Ok::<(), xsd_rs::error::UnknownDatatype>(())
/// ```
impl FromStr for Datatype {
    type Err = UnknownDatatype;

    fn from_str(name: &str) -> Result<Datatype, UnknownDatatype> {
        Datatype::from_name(name.strip_prefix("xs:").unwrap_or(name)).ok_or(UnknownDatatype(()))
    }
}
