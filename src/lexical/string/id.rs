pub use crate::{Id, IdBuf};
use crate::{InvalidId, lexical::LexicalFormOf};

impl LexicalFormOf<crate::IdBuf> for Id {
    type ValueError = InvalidId<String>;

    fn try_as_value(&self) -> Result<crate::IdBuf, Self::ValueError> {
        self.as_str().parse()
    }
}
