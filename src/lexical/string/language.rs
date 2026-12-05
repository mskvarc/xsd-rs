use crate::{InvalidLanguage, lexical::LexicalFormOf};
pub use crate::{Language, LanguageBuf};

impl LexicalFormOf<crate::LanguageBuf> for Language {
    type ValueError = InvalidLanguage<String>;

    fn try_as_value(&self) -> Result<crate::LanguageBuf, Self::ValueError> {
        self.as_str().parse()
    }
}
