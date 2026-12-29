//! A text that a conversion refused, returned to the caller.

use crate::Error;
use alloc::string::String;
use core::{error, fmt};

/// A `String` that a conversion refused, given back with the [`Error`] that says why.
///
/// A conversion that takes a text by value, such as `Token::try_from(String)`, returns it on refusal, so the allocation
/// is not lost. `?` turns a `Rejected` into its [`Error`] where a function returns that.
///
/// ```
/// use xsd_rs::{Datatype, Error, text::Token};
///
/// /// A token of the text, with its whitespace normalized where that is needed.
/// fn token(text: String) -> Result<Token, Error> {
///     Token::try_from(text).or_else(|rejected| {
///         let text = Datatype::Token.normalize_white_space(rejected.input());
///         Ok(Token::try_from(text)?)
///     })
/// }
///
/// assert_eq!(token(String::from("a  b "))?, "a b");
/// assert!(token(String::from("a\u{b}b")).is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejected {
    /// The text as given.
    input: String,
    /// Why the text is refused.
    error: Error,
}

impl Rejected {
    /// The text `input`, refused for `error`.
    pub(crate) fn new(input: String, error: Error) -> Rejected {
        Rejected { input, error }
    }

    /// The text as given.
    #[must_use]
    pub fn input(&self) -> &str {
        &self.input
    }

    /// The text as given, returned to the caller.
    #[must_use]
    pub fn into_input(self) -> String {
        self.input
    }

    /// Why the text is refused.
    #[must_use]
    pub fn error(&self) -> &Error {
        &self.error
    }
}

/// Writes the error alone, because the text can be long.
impl fmt::Display for Rejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.error, f)
    }
}

// There is no source, because the message is already that of the error.
impl error::Error for Rejected {}

/// The error without the text.
impl From<Rejected> for Error {
    fn from(rejected: Rejected) -> Error {
        rejected.error
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Datatype,
        Error,
        error::{ErrorKind, Rejected},
    };
    use alloc::string::{String, ToString};

    #[test]
    fn a_refused_text_comes_back_with_its_error() {
        let error = Error::new(ErrorKind::ValueSpace, Datatype::Token);
        let rejected = Rejected::new(String::from("a  b"), error.clone());
        assert_eq!((rejected.input(), rejected.error()), ("a  b", &error));
        assert_eq!(rejected.to_string(), error.to_string());
        assert_eq!(Error::from(rejected.clone()), error);
        assert_eq!(rejected.into_input(), "a  b");
    }
}
