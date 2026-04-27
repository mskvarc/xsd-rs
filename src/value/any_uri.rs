pub use crate::lexical::{AnyUri, AnyUriBuf, InvalidAnyUri};
use crate::{Datatype, ParseXsd, XsdValue};

impl XsdValue for AnyUri {
    fn datatype(&self) -> Datatype {
        Datatype::AnyUri
    }
}

impl XsdValue for AnyUriBuf {
    fn datatype(&self) -> Datatype {
        Datatype::AnyUri
    }
}

impl ParseXsd for AnyUriBuf {
    type LexicalForm = AnyUri;
}
