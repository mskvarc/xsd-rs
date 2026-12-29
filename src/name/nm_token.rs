//! `xs:NMTOKEN`.

use crate::{
    text::{NormalizedString, Token, XmlString},
    text_value::text_type,
    xml_chars::names,
    xsd_type::total_cmp,
};
use alloc::string::String;

/// A value of `xs:NMTOKEN`, one or more characters that are allowed in an XML name (XSD 1.1 Part 2 section 3.4.4).
///
/// ```
/// use xsd_rs::name::NmToken;
///
/// let size: NmToken = xsd_rs::parse("10-inch")?;
/// assert_eq!(size, "10-inch");
/// assert!(xsd_rs::parse::<NmToken>("10 inch").is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct NmToken(String);

text_type! {
    NmToken as NmToken, names::nm_token, from [XmlString, NormalizedString, Token], into [Token, NormalizedString, XmlString];
}

total_cmp! {
    name::NmToken: "12-inch", "10-inch";
}
