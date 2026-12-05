//! Lexical forms of the string datatypes.
//!
//! A string datatype is its own lexical space: every lexical form denotes
//! the value it spells.

pub use crate::{
    Id,
    IdBuf,
    IdRef,
    IdRefBuf,
    Language,
    LanguageBuf,
    NCName,
    NCNameBuf,
    NMToken,
    NMTokenBuf,
    Name,
    NameBuf,
    NormalizedStr,
    NormalizedString,
    Token,
    TokenBuf,
};
use std::convert::Infallible;

use super::LexicalFormOf;

impl LexicalFormOf<String> for str {
    type ValueError = Infallible;

    fn try_as_value(&self) -> Result<String, Infallible> {
        Ok(self.to_owned())
    }
}

macro_rules! own_lexical_space {
    ($($ty:ident: $buf:ident),*) => {
        $(
            impl LexicalFormOf<$buf> for $ty {
                type ValueError = Infallible;

                fn try_as_value(&self) -> Result<$buf, Infallible> {
                    Ok(self.to_owned())
                }
            }
        )*
    };
}

own_lexical_space! {
    NormalizedStr: NormalizedString,
    Token: TokenBuf,
    Language: LanguageBuf,
    Name: NameBuf,
    NCName: NCNameBuf,
    NMToken: NMTokenBuf,
    Id: IdBuf,
    IdRef: IdRefBuf
}
