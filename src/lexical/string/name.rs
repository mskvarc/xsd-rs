use crate::{InvalidName, lexical::LexicalFormOf};
pub use crate::{Name, NameBuf};

impl LexicalFormOf<crate::NameBuf> for Name {
    type ValueError = InvalidName<String>;

    fn try_as_value(&self) -> Result<crate::NameBuf, Self::ValueError> {
        self.as_str().parse()
    }
}
