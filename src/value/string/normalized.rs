use crate::{ParseXsd, macros::str_newtype};

str_newtype! {
    /// Borrowed value space of the `xsd:normalizedString` datatype: strings
    /// without carriage return, line feed or tab.
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct NormalizedStr(str);

    /// Owned value space of the `xsd:normalizedString` datatype.
    pub struct NormalizedString(String);

    pub struct InvalidNormalizedStr;

    datatype: "normalizedString",
    as_ref: as_normalized_str,
    validate: validate,
}

fn validate(s: &str) -> bool {
    !s.contains(['\t', '\n', '\r'])
}

impl ParseXsd for NormalizedString {
    type LexicalForm = crate::lexical::NormalizedStr;
}
