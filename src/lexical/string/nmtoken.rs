use crate::{InvalidNMToken, lexical::LexicalFormOf};
pub use crate::{NMToken, NMTokenBuf};

impl LexicalFormOf<crate::NMTokenBuf> for NMToken {
    type ValueError = InvalidNMToken<String>;

    fn try_as_value(&self) -> Result<crate::NMTokenBuf, Self::ValueError> {
        self.as_str().parse()
    }
}
