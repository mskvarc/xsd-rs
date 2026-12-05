use crate::{ParseXsd, lexical::xml_name, macros::str_newtype};

str_newtype! {
    /// ID.
    ///
    /// ```abnf
    /// NCName          = NCNameStartChar *NCNameChar
    ///
    /// NCNameStartChar = ALPHA / "_" / %xC0-D6 / %xD8-F6 / %xF8-2FF / %x370-37D / %x37F-1FFF / %x200C-200D
    ///                 / %x2070-218F / %x2C00-2FEF / %x3001-D7FF / %xF900-FDCF / %xFDF0-FFFD / %x10000-EFFFF
    ///
    /// NCNameChar      = NCNameStartChar / "-" / "." / DIGIT / %xB7 / %x0300-036F / %x203F-2040
    /// ```
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Id(str);

    /// Owned ID.
    pub struct IdBuf(String);

    pub struct InvalidId;

    datatype: "ID",
    as_ref: as_id,
    validate: xml_name::is_nc_name,
}

impl ParseXsd for IdBuf {
    type LexicalForm = crate::lexical::Id;
}
