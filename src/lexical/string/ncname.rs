use crate::{InvalidNCName, lexical::LexicalFormOf};
pub use crate::{NCName, NCNameBuf};

impl LexicalFormOf<crate::NCNameBuf> for NCName {
    type ValueError = InvalidNCName<String>;

    fn try_as_value(&self) -> Result<crate::NCNameBuf, Self::ValueError> {
        self.as_str().parse()
    }
}
