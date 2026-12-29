//! `xs:ID` and `xs:IDREF`.

use crate::{
    name::{Name, NcName},
    text::{NormalizedString, Token, XmlString},
    text_value::{text_type, widened_text},
    xml_chars::names,
    xsd_type::total_cmp,
};
use alloc::string::String;

/// A value of `xs:ID`, the identifier of an element (XSD 1.1 Part 2 section 3.4.8).
///
/// Every `xs:NCName` is a valid one. The datatype doesn't check that an identifier is unique in its document.
///
/// ```
/// use xsd_rs::name::{Id, NcName};
///
/// let id: Id = xsd_rs::parse("section-2")?;
/// assert_eq!(NcName::from(id), "section-2");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Id(String);

/// A value of `xs:IDREF`, a reference to an `xs:ID` (XSD 1.1 Part 2 section 3.4.9).
///
/// Every `xs:NCName` is a valid one. The datatype doesn't check that the document has an element with this identifier.
///
/// ```
/// use xsd_rs::name::{Id, IdRef};
///
/// let target: IdRef = xsd_rs::parse("section-2")?;
/// let id: Id = xsd_rs::parse("section-2")?;
/// assert_eq!(target.as_str(), id.as_str());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct IdRef(String);

text_type! {
    Id as Id, names::nc_name, from [XmlString, NormalizedString, Token, Name], into [NcName, Name, Token, NormalizedString, XmlString];
    IdRef as IdRef, names::nc_name, from [XmlString, NormalizedString, Token, Name], into [NcName, Name, Token, NormalizedString, XmlString];
}

total_cmp! {
    name::Id: "section-2", "section-1";
    name::IdRef: "section-2", "section-1";
}

widened_text!(NcName into Id, IdRef);
