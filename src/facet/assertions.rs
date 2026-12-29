//! `assertions`, and the value that a test sees as `$value` (XSD 1.1 Part 2 section 4.3.13).

use crate::{
    Error,
    assess::call::Call,
    definition::{Assertion, Limits},
    error::{
        ErrorKind,
        cause::{Cause, Index},
    },
    facet::FacetKind,
    value::assessed::Assessed,
    xpath::{Expression, dynamic_context::DynamicContext, failure::Failure, sequence::Sequence},
};
use alloc::{sync::Arc, vec::Vec};

/// The assertions of a datatype, those of its base type first (section 4.3.13.4).
#[derive(Clone, Debug, Default)]
pub(crate) struct Assertions {
    /// The assertions as the caller gave them.
    written: Vec<Assertion>,
    /// The tests, one for each assertion and in the same order.
    tests: Vec<Arc<Test>>,
}

/// The test of an assertion with the limits of the step that gave it.
#[derive(Debug)]
struct Test {
    /// The expression.
    expression: Expression,
    /// How much work an evaluation may do.
    limits: Limits,
}

impl Assertions {
    /// Adds an assertion with its test, which may do as much work as `limits` say.
    pub(crate) fn add(&mut self, assertion: Assertion, expression: Expression, limits: Limits) {
        self.written.push(assertion);
        self.tests.push(Arc::new(Test { expression, limits }));
    }

    /// The levels by which the highest test can go deeper into the stack than the one who asks for the check.
    pub(super) fn height(&self) -> usize {
        self.tests.iter().map(|test| test.expression.height()).max().unwrap_or(0)
    }

    /// Those of the base type and these ones behind them. `None` when there are none at all.
    pub(super) fn behind(self, base: Option<&Arc<Assertions>>) -> Option<Arc<Assertions>> {
        if self.tests.is_empty() {
            return base.cloned();
        }
        let mut assertions = base.map(|base| Assertions::clone(base)).unwrap_or_default();
        assertions.written.extend(self.written);
        assertions.tests.extend(self.tests);
        Some(Arc::new(assertions))
    }

    /// The assertions as the caller gave them.
    pub(super) fn written(&self) -> &[Assertion] {
        &self.written
    }

    /// Checks that each test is true for the value (section 4.3.13.3, Assertions Valid). A test that ends with an error is not.
    ///
    /// A test that refuses the value goes before one that nobody can decide, so all of them are asked until one refuses it.
    ///
    /// # Errors
    ///
    /// Returns [`Facet`](ErrorKind::Facet) for a value that is refused, [`Unsupported`](ErrorKind::Unsupported) when a test
    /// needs more than a limit allows, and [`NeedsContext`](ErrorKind::NeedsContext) when nobody tells the current time.
    pub(super) fn check(&self, assessed: Assessed<'_>, call: &Call<'_>) -> Result<(), Error> {
        let value = [Sequence::of_value(assessed)];
        let mut open = None;
        for (index, test) in self.tests.iter().enumerate() {
            let index = Index::new(index);
            let refused = |cause: Cause| Err(Error::because(ErrorKind::Facet, assessed.simple_type(), cause));
            if let Some(holds) = test.expression.holds_at_once(assessed.items(), &test.limits) {
                if holds {
                    continue;
                }
                return refused(Cause::Facet(FacetKind::Assertions, index));
            }
            let context = DynamicContext {
                variables: &value,
                limits: &test.limits,
                clock: call.clock(),
            };
            match test.expression.holds(context) {
                Ok(true) => {}
                Ok(false) => return refused(Cause::Facet(FacetKind::Assertions, index)),
                Err(Failure::Error(code)) => return refused(Cause::RaisedError(Some(code), index)),
                Err(Failure::Raised(_)) => return refused(Cause::RaisedError(None, index)),
                Err(Failure::Limit(limit)) => {
                    open.get_or_insert_with(|| Error::unsupported(assessed.simple_type(), limit));
                }
                Err(Failure::NoCurrentTime) => {
                    open.get_or_insert_with(|| Error::because(ErrorKind::NeedsContext, assessed.simple_type(), Cause::NoCurrentTime));
                }
            }
        }
        open.map_or(Ok(()), Err)
    }
}
