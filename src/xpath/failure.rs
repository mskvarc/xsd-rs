//! The reasons why an evaluation ends without a value.

use crate::{Error, error::Limit, name::QName, xpath::error_code::ErrorCode};
use alloc::boxed::Box;

/// Why an evaluation ends without a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    /// The expression raises a dynamic error or a type error.
    Error(ErrorCode),
    /// The expression calls `fn:error` with a name of its own (XQuery 1.0 and XPath 2.0 Functions and Operators section 3).
    Raised(Box<QName>),
    /// The evaluation exceeds a limit of this crate, so its result stays unknown.
    Limit(Limit),
    /// The expression needs the current time, and neither the caller nor a system clock gives it.
    NoCurrentTime,
}

impl From<ErrorCode> for Failure {
    fn from(code: ErrorCode) -> Failure {
        Failure::Error(code)
    }
}

/// A value that is not in the value space of its datatype is a dynamic error. A value beyond a limit of this crate is not an
/// error of the expression.
impl From<Error> for Failure {
    fn from(error: Error) -> Failure {
        error.limit().map_or(ErrorCode::INVALID_VALUE.into(), Failure::Limit)
    }
}

impl From<Limit> for Failure {
    fn from(limit: Limit) -> Failure {
        Failure::Limit(limit)
    }
}
