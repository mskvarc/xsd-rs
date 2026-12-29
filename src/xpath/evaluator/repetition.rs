//! The evaluation of `for`, `some` and `every`, which bind variables to items (XPath 2.0 sections 3.7 and 3.9).

use crate::xpath::{
    evaluator::{Evaluation, Outcome},
    failure::Failure,
    sequence::{Items, Sequence},
    tree::{Expr, Loop, Quantifier},
};
use core::ops::ControlFlow;

/// Whether a loop continues with the next item or stops.
type Flow = ControlFlow<()>;

/// The body of a loop, which is called for each combination of its variables.
type Visit<'v, 'a> = dyn FnMut(&mut Evaluation<'a>) -> Result<Flow, Failure> + 'v;

impl<'a> Evaluation<'a> {
    /// Evaluates a `for` expression (section 3.7).
    pub(super) fn for_expression(&mut self, repeated: &'a Loop) -> Outcome<'a> {
        let mut result = Sequence::EMPTY;
        let _finished = self.repeat(&repeated.sources, &mut |evaluation| {
            let items = evaluation.evaluate(&repeated.body);
            items.and_then(|items| evaluation.append(&mut result, items)).map(Flow::Continue)
        })?;
        Ok(result)
    }

    /// Evaluates a quantified expression (section 3.9). It stops at the first test that decides the result, which is a true
    /// one for `some` and a false one for `every`.
    pub(super) fn quantified(&mut self, quantifier: Quantifier, repeated: &'a Loop) -> Outcome<'a> {
        let decisive = quantifier == Quantifier::Some;
        let end = self.repeat(&repeated.sources, &mut |evaluation| {
            let is_decided = evaluation.truth(&repeated.body)? == decisive;
            Ok(if is_decided { Flow::Break(()) } else { Flow::Continue(()) })
        })?;
        Ok((end.is_break() == decisive).into())
    }

    /// Calls `visit` for each combination of items from the sources, with a variable bound to each item. There is at least
    /// one source. The method recurses for each source.
    fn repeat(&mut self, sources: &'a [Expr], visit: &mut Visit<'_, 'a>) -> Result<Flow, Failure> {
        let Some((source, inner)) = sources.split_first() else {
            return Ok(Flow::Continue(()));
        };
        let mut items = self.items_of(source)?;
        while self.bind_next(&mut items)? {
            let flow = if inner.is_empty() { visit(self)? } else { self.repeat(inner, visit)? };
            self.unbind();
            if flow.is_break() {
                return Ok(flow);
            }
        }
        Ok(Flow::Continue(()))
    }

    /// Evaluates the sequence that a variable is bound to.
    fn items_of(&mut self, source: &'a Expr) -> Result<Items<'a>, Failure> {
        self.evaluate(source).map(Sequence::into_iter)
    }

    /// Binds a new variable to the next item. Returns whether there was one.
    fn bind_next(&mut self, items: &mut Items<'a>) -> Result<bool, Failure> {
        let Some(item) = items.next() else { return Ok(false) };
        self.budget.step()?;
        self.bound.push(item.shared());
        Ok(true)
    }

    /// Removes the variable that was bound last.
    fn unbind(&mut self) {
        self.bound.pop();
    }
}
