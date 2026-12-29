//! The test of an assertion that ended with an error, in words.

use crate::{definition::Assertion, error::excerpt::Quoted, xpath::error_code::ErrorCode};
use core::fmt;

/// A test of an assertion that ended with an error in place of an answer.
pub(super) struct FailedTest<'a> {
    /// The assertion. `None` where nothing says which one of the datatype it is.
    pub(super) assertion: Option<&'a Assertion>,
    /// The code of the error. `None` for an error that the test names itself.
    pub(super) code: Option<ErrorCode>,
}

/// Writes the test, the code, and what the two codes say that a wrong test raises most often.
impl fmt::Display for FailedTest<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.assertion {
            Some(assertion) => write!(f, "the test {}", Quoted(assertion.test()))?,
            None => f.write_str("a test")?,
        }
        let Some(code) = self.code else {
            return f.write_str(" ends with an error of its own");
        };
        write!(f, " ends with the error {code}")?;
        f.write_str(match code {
            ErrorCode::NO_CONTEXT => ", because the test asks for a context item, and the value is in `$value`",
            ErrorCode::TYPE => ", because a value in the test has the wrong type",
            _ => "",
        })
    }
}
