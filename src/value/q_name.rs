use crate::ParseXsd;
pub use crate::lexical::{QName, QNameBuf};

impl ParseXsd for QNameBuf {
    type LexicalForm = QName;
}
