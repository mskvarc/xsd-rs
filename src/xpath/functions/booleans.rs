//! The functions on booleans (XQuery 1.0 and XPath 2.0 Functions and Operators section 9).

use crate::xpath::{
    evaluator::effective_boolean_value,
    functions::{Function, ITEMS, one, zero},
    sequence::Sequence,
};

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    zero("true", |_| Ok(Sequence::from(true))),
    zero("false", |_| Ok(Sequence::from(false))),
    one("not", [ITEMS], |_, argument| Ok(Sequence::from(!effective_boolean_value(&argument)?))),
];
