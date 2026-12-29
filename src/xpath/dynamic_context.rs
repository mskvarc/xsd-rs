//! The input of an evaluation (XPath 2.0 section 2.1.2).

use crate::{
    definition::Limits,
    xpath::{clock::Clock, sequence::Sequence},
};

/// The part of the dynamic context that the caller of an evaluation chooses.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DynamicContext<'a> {
    /// A value for each variable of the static context, in the same order.
    pub(crate) variables: &'a [Sequence<'a>],
    /// The limits for the work of the evaluation.
    pub(crate) limits: &'a Limits,
    /// The current time and the implicit time zone. They are the same for all evaluations of one assessment.
    pub(crate) clock: &'a Clock,
}
