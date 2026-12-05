use crate::{ParseXsd, macros::str_newtype};

str_newtype! {
    /// Language.
    ///
    /// ```abnf
    /// language = 1*8ALPHA *("-" 1*8(ALPHA / DIGIT))
    /// ```
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Language(str);

    /// Owned language.
    pub struct LanguageBuf(String);

    pub struct InvalidLanguage;

    datatype: "language",
    as_ref: as_language,
    validate: validate,
}

fn validate(s: &str) -> bool {
    let mut subtags = s.split('-');
    let primary = subtags.next().unwrap_or_default();

    is_subtag(primary, u8::is_ascii_alphabetic) && subtags.all(|subtag| is_subtag(subtag, u8::is_ascii_alphanumeric))
}

/// Checks that `subtag` has 1 to 8 characters, all accepted by `f`.
fn is_subtag(subtag: &str, f: fn(&u8) -> bool) -> bool {
    (1..=8).contains(&subtag.len()) && subtag.bytes().all(|b| f(&b))
}

impl ParseXsd for LanguageBuf {
    type LexicalForm = crate::lexical::Language;
}
