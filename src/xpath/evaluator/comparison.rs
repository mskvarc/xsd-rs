//! The evaluation of comparisons (XPath 2.0 section 3.5).

use crate::xpath::{
    casts,
    error_code::ErrorCode,
    evaluator::{Evaluation, Outcome},
    failure::Failure,
    item::{AtomicType, Item},
    operators::{self, Relation, numeric::Number},
    sequence::{IntegerRange, Sequence},
    tree::{Expr, Operands},
};

impl<'a> Evaluation<'a> {
    /// Evaluates a value comparison such as `eq` (section 3.5.1).
    pub(super) fn value_comparison(&mut self, relation: Relation, operands: &'a Operands) -> Outcome<'a> {
        let left = self.only_item(&operands.left)?;
        let right = self.only_item(&operands.right)?;
        match (left, right) {
            (Some(left), Some(right)) => self.compare(relation, &left, &right).map(Sequence::from),
            (Some(_) | None, Some(_) | None) => Ok(Sequence::EMPTY),
        }
    }

    /// Evaluates an operand that has at most one item.
    fn only_item(&mut self, operand: &'a Expr) -> Result<Option<Item<'a>>, Failure> {
        self.evaluate(operand).and_then(Sequence::at_most_one)
    }

    /// Evaluates a general comparison such as `=` (section 3.5.2). It is true when any pair of items is related.
    pub(super) fn general_comparison(&mut self, relation: Relation, operands: &'a Operands) -> Outcome<'a> {
        let left = self.evaluate(&operands.left)?;
        let right = self.evaluate(&operands.right)?;
        if left.is_empty() || right.is_empty() {
            return Ok(false.into());
        }
        let is_true = match (&left, &right) {
            (Sequence::Range(range), Sequence::Range(_)) if left.len() > right.len() => self.is_related_to_range(relation.mirrored(), &right, *range)?,
            (_, Sequence::Range(range)) => self.is_related_to_range(relation, &left, *range)?,
            (Sequence::Range(range), _) => self.is_related_to_range(relation.mirrored(), &right, *range)?,
            (_, _) => self.has_related_pair(relation, &left, &right)?,
        };
        Ok(is_true.into())
    }

    /// Whether any item of the first operand is related to any item of the second one.
    fn has_related_pair(&mut self, relation: Relation, left: &Sequence<'_>, right: &Sequence<'_>) -> Result<bool, Failure> {
        // Nearly every comparison has a single item on each side, so this path avoids the iterators.
        if let (Sequence::AtMostOne(Some(left)), Sequence::AtMostOne(Some(right))) = (left, right) {
            self.budget.step()?;
            return self.is_related(relation, left.reborrow(), right.reborrow());
        }
        for left in left.iter() {
            for right in right.iter() {
                self.budget.step()?;
                if self.is_related(relation, left.reborrow(), right)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Whether any item is related to any integer of a range. A few integers of the range are enough to decide this.
    fn is_related_to_range(&mut self, relation: Relation, items: &Sequence<'_>, range: IntegerRange) -> Result<bool, Failure> {
        for item in items.iter() {
            let item = match item.atomic_type() {
                AtomicType::UntypedAtomic => casts::cast(item, AtomicType::DOUBLE, &mut self.budget)?,
                AtomicType::BuiltIn(_) => item,
            };
            let nearest = Number::of(&item).and_then(Number::as_integer);
            for representative in range.representatives(nearest) {
                self.budget.step()?;
                if self.is_related(relation, item.reborrow(), representative)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Whether two items of a general comparison are related. An `xs:untypedAtomic` is cast first, to a type that depends on
    /// the other item.
    fn is_related(&mut self, relation: Relation, left: Item<'_>, right: Item<'_>) -> Result<bool, Failure> {
        let (left, right) = match (left.atomic_type(), right.atomic_type()) {
            (AtomicType::UntypedAtomic, AtomicType::BuiltIn(_)) => (casts::cast(left, right.atomic_type().compared_with_untyped(), &mut self.budget)?, right),
            (AtomicType::BuiltIn(_), AtomicType::UntypedAtomic) => {
                let right = casts::cast(right, left.atomic_type().compared_with_untyped(), &mut self.budget)?;
                (left, right)
            }
            (AtomicType::UntypedAtomic, AtomicType::UntypedAtomic) | (AtomicType::BuiltIn(_), AtomicType::BuiltIn(_)) => (left, right),
        };
        self.compare(relation, &left, &right)
    }

    /// Whether two values are related, by the comparison operator for their types.
    pub(in crate::xpath) fn compare(&mut self, relation: Relation, left: &Item<'_>, right: &Item<'_>) -> Result<bool, Failure> {
        operators::compare(relation, left, right, self.context.clock.implicit_timezone, &mut self.budget)
    }

    /// Whether two values are equal by the operator `eq`. Values whose types it cannot compare count as different, as the
    /// functions on sequences require (XQuery 1.0 and XPath 2.0 Functions and Operators section 15.1.3).
    pub(in crate::xpath) fn are_equal(&mut self, left: &Item<'_>, right: &Item<'_>) -> Result<bool, Failure> {
        self.budget.step()?;
        match self.compare(Relation::Equal, left, right) {
            Err(Failure::Error(_)) => Ok(false),
            outcome => outcome,
        }
    }

    /// Evaluates a comparison of nodes (section 3.5.3). No node exists, so at least one operand has to be empty.
    pub(super) fn node_comparison(&mut self, operands: &'a Operands) -> Outcome<'a> {
        let (left, right) = (self.evaluate(&operands.left)?, self.evaluate(&operands.right)?);
        // One empty operand is enough for the empty sequence, but neither operand may have more than one item.
        if left.len() > 1 || right.len() > 1 || !left.is_empty() && !right.is_empty() {
            return Err(ErrorCode::TYPE.into());
        }
        Ok(Sequence::EMPTY)
    }
}
