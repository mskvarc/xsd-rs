use crate::{ParseXsd, lexical::xml_name, macros::str_newtype};

str_newtype! {
    /// NMTOKEN.
    ///
    /// ```abnf
    /// Nmtoken       = 1*NameChar
    ///
    /// NameStartChar = ":" / ALPHA / "_" / %xC0-D6 / %xD8-F6 / %xF8-2FF / %x370-37D / %x37F-1FFF / %x200C-200D
    ///               / %x2070-218F / %x2C00-2FEF / %x3001-D7FF / %xF900-FDCF / %xFDF0-FFFD / %x10000-EFFFF
    ///
    /// NameChar      = NameStartChar / "-" / "." / DIGIT / %xB7 / %x0300-036F / %x203F-2040
    /// ```
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct NMToken(str);

    /// Owned NMTOKEN.
    pub struct NMTokenBuf(String);

    pub struct InvalidNMToken;

    datatype: "NMTOKEN",
    as_ref: as_nmtoken,
    validate: xml_name::is_nmtoken,
}

impl ParseXsd for NMTokenBuf {
    type LexicalForm = crate::lexical::NMToken;
}
