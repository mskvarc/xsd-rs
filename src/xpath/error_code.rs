//! The codes of the errors that an evaluation can raise.

use core::fmt;

/// The local part of the name of an error in the namespace `http://www.w3.org/2005/xqt-errors`.
///
/// A code that only one file raises is a constant of that file. The codes below are raised in several files.
///
/// Every code has eight characters, which are stored in place. The evaluator has room for a
/// [`Failure`](crate::xpath::failure::Failure) at each level of the stack, so a small one saves stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ErrorCode([u8; 8]);

impl ErrorCode {
    /// An expression needs a part of the dynamic context that is missing, such as the context item (XPath 2.0 appendix G).
    pub(crate) const NO_CONTEXT: ErrorCode = ErrorCode(*b"XPDY0002");
    /// A value does not have the type that is required (XPath 2.0 appendix G).
    pub(crate) const TYPE: ErrorCode = ErrorCode(*b"XPTY0004");
    /// A text or a value cannot be cast to the target type (XQuery 1.0 and XPath 2.0 Functions and Operators appendix C).
    pub(super) const INVALID_VALUE: ErrorCode = ErrorCode(*b"FORG0001");

    /// The error with this local name.
    pub(super) const fn new(local_name: [u8; 8]) -> ErrorCode {
        ErrorCode(local_name)
    }
}

/// Writes the eight characters of the code.
impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        str::from_utf8(&self.0).map_or(Err(fmt::Error), |name| f.write_str(name))
    }
}
