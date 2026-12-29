//! The collation argument of functions (XQuery 1.0 and XPath 2.0 Functions and Operators section 7.3.1).

use crate::xpath::{error_code::ErrorCode, evaluator::Evaluation, failure::Failure, functions::uris, sequence::Sequence};

/// The URI of the collation by code points, which compares strings as Rust does. It is the default collation and the only one
/// that is supported.
pub(super) const BY_CODE_POINTS: &str = "http://www.w3.org/2005/xpath-functions/collation/codepoint";

/// A collation is not supported (XQuery 1.0 and XPath 2.0 Functions and Operators appendix C).
const NOT_SUPPORTED: ErrorCode = ErrorCode::new(*b"FOCH0002");

/// Checks that a collation argument names the collation by code points. A relative reference is resolved against the base
/// URI.
pub(super) fn check(evaluation: &mut Evaluation<'_>, argument: &Sequence<'_>) -> Result<(), Failure> {
    let name = argument.text();
    if name == BY_CODE_POINTS {
        return Ok(());
    }
    let base = evaluation.expression.base_uri.as_deref();
    match uris::resolved(name, base, evaluation.budget()) {
        Ok(name) if *name == *BY_CODE_POINTS => Ok(()),
        Ok(_) | Err(Failure::Error(_) | Failure::Raised(_)) => Err(NOT_SUPPORTED.into()),
        Err(undecided @ (Failure::Limit(_) | Failure::NoCurrentTime)) => Err(undecided),
    }
}
