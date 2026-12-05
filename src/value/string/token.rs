use crate::{ParseXsd, macros::str_newtype};

str_newtype! {
    /// Borrowed value space of the `xsd:token` datatype: normalized strings
    /// without leading, trailing or repeated spaces.
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Token(str);

    /// Owned value space of the `xsd:token` datatype.
    pub struct TokenBuf(String);

    pub struct InvalidToken;

    datatype: "token",
    as_ref: as_token,
    validate: validate,
}

fn validate(s: &str) -> bool {
    !s.contains(['\t', '\n', '\r']) && !s.starts_with(' ') && !s.ends_with(' ') && !s.contains("  ")
}

impl ParseXsd for TokenBuf {
    type LexicalForm = crate::lexical::Token;
}
