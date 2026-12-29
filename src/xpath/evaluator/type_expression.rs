//! The evaluation of `instance of`, `treat as`, `castable as` and `cast as` (XPath 2.0 section 3.10).

use crate::xpath::{
    casts,
    error_code::ErrorCode,
    evaluator::{Evaluation, Outcome},
    failure::Failure,
    sequence::Sequence,
    sequence_type::SequenceType,
    tree::{Expr, OnEmpty, SingleType},
};

/// The operand of `treat as` does not have the type that is named (XPath 2.0 appendix G).
const NOT_TREATABLE: ErrorCode = ErrorCode::new(*b"XPDY0050");

impl<'a> Evaluation<'a> {
    /// Evaluates `instance of` (section 3.10.1).
    pub(super) fn instance_of(&mut self, operand: &'a Expr, expected: SequenceType) -> Outcome<'a> {
        let value = self.evaluate(operand)?;
        self.is_of_type(&value, expected).map(Sequence::from)
    }

    /// Evaluates `treat as` (section 3.10.5). The value stays as it is and has to be of the type.
    pub(super) fn treat_as(&mut self, operand: &'a Expr, expected: SequenceType) -> Outcome<'a> {
        let value = self.evaluate(operand)?;
        if self.is_of_type(&value, expected)? {
            Ok(value)
        } else {
            Err(NOT_TREATABLE.into())
        }
    }

    /// Whether a sequence is of a type. Each item costs a step.
    pub(super) fn is_of_type(&mut self, value: &Sequence<'_>, expected: SequenceType) -> Result<bool, Failure> {
        self.budget.visit(value)?;
        Ok(expected.matches(value))
    }

    /// Evaluates `castable as`, which says whether a cast would succeed (section 3.10.3).
    pub(super) fn castable_as(&mut self, operand: &'a Expr, target: SingleType) -> Outcome<'a> {
        let value = self.evaluate(operand)?;
        match self.cast(value, target) {
            Ok(_) => Ok(true.into()),
            Err(Failure::Error(_) | Failure::Raised(_)) => Ok(false.into()),
            Err(undecided @ (Failure::Limit(_) | Failure::NoCurrentTime)) => Err(undecided),
        }
    }

    /// Evaluates `cast as` (section 3.10.2).
    pub(super) fn cast_as(&mut self, operand: &'a Expr, target: SingleType) -> Outcome<'a> {
        let value = self.evaluate(operand)?;
        self.cast(value, target)
    }

    /// Casts a sequence of at most one item.
    fn cast(&mut self, value: Sequence<'a>, target: SingleType) -> Outcome<'a> {
        match (value.at_most_one()?, target.empty) {
            (Some(item), _) => casts::cast(item, target.atomic_type, &mut self.budget).map(Sequence::from),
            (None, OnEmpty::Keep) => Ok(Sequence::EMPTY),
            (None, OnEmpty::Refuse) => Err(ErrorCode::TYPE.into()),
        }
    }
}
