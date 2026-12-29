//! Compares the answers of an implementation with the vectors of one datatype.

use crate::{
    collection::Collection,
    definition::Definition,
    rulings::Rulings,
    vector::{Context, Relation, Subject, TypedLiteral},
};
use std::fmt;

/// What an implementation says about the literals of a datatype.
///
/// `None` stands for a question that it cannot answer, such as the order of a datatype without one. Such a question is counted
/// and never taken for a pass.
pub(crate) trait Implementation {
    /// Whether the literal is valid or, with a context, whether it has a value there.
    fn is_valid(&self, literal: &str, context: &Context) -> Option<bool>;

    /// The canonical representation of the value that a valid literal has in the context.
    fn canonical(&self, literal: &str, context: &Context) -> Option<String>;

    /// Whether the values that two valid literals have in the context have the relation. The second literal may be of a datatype
    /// with the same primitive, or of another one where the question is whether the values differ.
    fn holds(&self, literal: &str, relation: Relation, other: &TypedLiteral, context: &Context) -> Option<bool>;
}

/// The result of one run.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Report {
    /// The answers that agree with every test.
    pub(crate) passed: usize,
    /// The answers that agree with a ruling, and so differ from a test on purpose.
    pub(crate) ruled: usize,
    /// The questions without an answer.
    pub(crate) unanswered: usize,
    /// One line for each wrong answer.
    pub(crate) failed: Vec<String>,
}

impl fmt::Display for Report {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let counts = (self.passed, self.failed.len(), self.ruled, self.unanswered);
        write!(
            formatter,
            "{} passed, {} failed, {} ruled, {} unanswered",
            counts.0, counts.1, counts.2, counts.3
        )?;
        self.failed.iter().try_for_each(|line| write!(formatter, "\n  {line}"))
    }
}

impl Report {
    /// Counts one answer. `expected` comes from the tests, and `ruling` goes before it.
    fn count<A: PartialEq + fmt::Debug>(&mut self, question: impl Fn() -> String, answer: Option<A>, expected: &A, ruling: Option<&A>) {
        match answer {
            None => self.unanswered += 1,
            Some(answer) if answer != *ruling.unwrap_or(expected) => {
                let right = ruling.unwrap_or(expected);
                self.failed.push(format!("{}: {answer:?} instead of {right:?}", question()));
            }
            Some(_) if ruling.is_some_and(|ruling| ruling != expected) => self.ruled += 1,
            Some(_) => self.passed += 1,
        }
    }
}

/// Asks the implementation every question that the vectors of a built-in datatype hold.
///
/// A literal that is invalid by a ruling is asked for its validity alone, since it has no value.
pub(crate) fn run(collection: &Collection, rulings: &Rulings, datatype: &str, implementation: &dyn Implementation) -> Report {
    let mut report = Report::default();
    for (subject, literal, entry) in collection.literals_of(datatype) {
        let ruling = rulings.validity(subject, Some(literal));
        for (expected, tests) in &entry.validity {
            let question = || format!("{literal:?} is valid as {subject} ({})", tests.join(", "));
            report.count(question, implementation.is_valid(literal, &subject.context), expected, ruling.as_ref());
        }
        if ruling == Some(false) || entry.validity.contains_key(&false) && ruling.is_none() {
            continue;
        }
        let canonical = rulings.canonical(subject, Some(literal)).map(str::to_owned);
        for (expected, tests) in &entry.canonical {
            let question = || format!("the canonical form of {literal:?} as {subject} ({})", tests.join(", "));
            report.count(question, implementation.canonical(literal, &subject.context), expected, canonical.as_ref());
        }
        let this = TypedLiteral {
            datatype: datatype.to_owned(),
            text: literal.to_owned(),
        };
        for ((relation, other), tests) in &entry.relations {
            if is_refused(rulings, other, &subject.context) {
                continue;
            }
            // A ruling names the relation that the values have. It is asked for, and with it that the other one does not hold.
            let ruled = rulings.relation(&this, other).filter(|ruled| ruled.excludes(*relation));
            let question = || format!("{this} is {} to {other} ({})", relation.name(), tests.join(", "));
            let answer = match ruled {
                Some(ruled) => implementation
                    .holds(literal, ruled, other, &subject.context)
                    .zip(implementation.holds(literal, *relation, other, &subject.context))
                    .map(|(right, wrong)| wrong || !right),
                None => implementation.holds(literal, *relation, other, &subject.context),
            };
            report.count(question, answer, &true, ruled.map(|_| &false));
        }
    }
    report
}

/// Whether a ruling makes the literal invalid, so that no relation to it can hold.
fn is_refused(rulings: &Rulings, literal: &TypedLiteral, context: &Context) -> bool {
    let subject = Subject {
        datatype: Definition::BuiltIn(literal.datatype.clone()),
        context: context.clone(),
    };
    rulings.validity(&subject, Some(&literal.text)) == Some(false)
}
