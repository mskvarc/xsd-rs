//! `xs:Name` and `xs:NCName`.

use crate::{
    text::{NormalizedString, Token, XmlString},
    text_value::text_type,
    xml_chars::names,
    xsd_type::total_cmp,
};
use alloc::string::String;

/// A value of `xs:Name`, an XML 1.0 name, which may contain colons (XSD 1.1 Part 2 section 3.4.6).
///
/// ```
/// use xsd_rs::name::Name;
///
/// let element: Name = xsd_rs::parse("svg:path")?;
/// assert_eq!(element, "svg:path");
/// assert!(xsd_rs::parse::<Name>("1st").is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Name(String);

/// A value of `xs:NCName`, a name without a colon (XSD 1.1 Part 2 section 3.4.7).
///
/// The prefix and the local part of a qualified name are such names.
///
/// ```
/// use xsd_rs::name::{Name, NcName};
///
/// let prefix: NcName = xsd_rs::parse("svg")?;
/// assert_eq!(Name::from(prefix), "svg");
/// assert!(xsd_rs::parse::<NcName>("svg:path").is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct NcName(String);

text_type! {
    Name as Name, names::name, from [XmlString, NormalizedString, Token], into [Token, NormalizedString, XmlString];
    NcName as NcName, names::nc_name, from [XmlString, NormalizedString, Token, Name], into [Name, Token, NormalizedString, XmlString];
}

total_cmp! {
    name::Name: "svg:path", "svg:line";
    name::NcName: "path", "line";
}
