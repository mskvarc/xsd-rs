pub use crate::{IdRef, IdRefBuf};
use crate::{InvalidIdRef, lexical::LexicalFormOf};

impl LexicalFormOf<crate::IdRefBuf> for IdRef {
    type ValueError = InvalidIdRef<String>;

    fn try_as_value(&self) -> Result<crate::IdRefBuf, Self::ValueError> {
        self.as_str().parse()
    }
}
