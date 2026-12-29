//! Evaluates a case of the suite and compares the result with what the case expects.

use super::reader::{Assertion, Environment, TestCase};
use crate::{
    Context,
    Value,
    temporal::TimezoneOffset,
    xpath::{
        Expression,
        budget::Budget,
        clock::Clock,
        item::Item,
        operators::{self, Relation, numeric::Number},
        sequence::Sequence,
        tests::outcome::{LIMITS, compiled, evaluated, text},
    },
};
use std::{format, string::String, vec::Vec};

/// The prefixes that every expression of the suite can use.
const PREFIXES: [(&str, &str); 3] = [
    ("fn", "http://www.w3.org/2005/xpath-functions"),
    ("local", "http://www.w3.org/2005/xquery-local-functions"),
    ("xs", "http://www.w3.org/2001/XMLSchema"),
];

/// How a case or one of its assertions ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    /// The evaluator does what the case expects.
    Passed,
    /// It does something else, which the text describes.
    Failed(String),
}

/// The outcome of an expression, which is a value or the code of an error.
type Outcome<'a> = Result<Sequence<'a>, String>;

impl Verdict {
    /// Passed where the condition holds, and otherwise failed with a description.
    fn of(holds: bool, description: impl FnOnce() -> String) -> Verdict {
        if holds { Verdict::Passed } else { Verdict::Failed(description()) }
    }

    /// The verdict on several assertions that all have to hold.
    fn all(verdicts: &[Verdict]) -> Verdict {
        let failed = verdicts.iter().find(|verdict| matches!(verdict, Verdict::Failed(_)));
        failed.cloned().unwrap_or(Verdict::Passed)
    }

    /// The verdict on several assertions of which one has to hold.
    fn any(verdicts: &[Verdict]) -> Verdict {
        let passed = verdicts.iter().find(|verdict| **verdict == Verdict::Passed);
        passed.or(verdicts.first()).cloned().unwrap()
    }

    /// The verdict on an assertion that must not hold.
    fn not(self) -> Verdict {
        match self {
            Verdict::Passed => Verdict::Failed(String::from("the assertion holds")),
            Verdict::Failed(_) => Verdict::Passed,
        }
    }
}

/// The names in scope of an expression of the suite, and its base URI.
struct Names<'e> {
    /// The bindings of the prefixes.
    namespaces: Context<'e>,
    /// The base URI.
    base_uri: Option<&'e str>,
}

impl Names<'_> {
    /// The names that an environment defines.
    fn of(environment: &Environment) -> Names<'_> {
        let own = environment.namespaces.iter().map(|(prefix, name)| (prefix.as_str(), name.as_str()));
        let namespaces = PREFIXES.into_iter().chain(own).fold(Context::new(), |context, (prefix, name)| {
            if prefix.is_empty() {
                context.default_namespace(name)
            } else {
                context.namespace(prefix, name)
            }
        });
        // This is how the suite writes that the base URI is undefined.
        let base_uri = environment.base_uri.as_deref().filter(|uri| *uri != "#UNDEFINED");
        Names { namespaces, base_uri }
    }

    /// Parses an expression. The error is its code.
    fn compiled(&self, expression: &str, variables: &[&str]) -> Result<Expression, String> {
        compiled(expression, &self.namespaces, self.base_uri, variables)
    }
}

/// Whether two items are equal by the rules of `fn:deep-equal`.
fn are_equal(left: &Item<'_>, right: &Item<'_>) -> bool {
    let is_nan = |item| match Number::of(item) {
        Some(Number::Double(number)) => number.is_nan(),
        Some(Number::Float(number)) => number.is_nan(),
        Some(Number::Integer(_) | Number::Decimal(_)) | None => false,
    };
    if is_nan(left) && is_nan(right) {
        return true;
    }
    operators::compare(Relation::Equal, left, right, TimezoneOffset::UTC, &mut Budget::new(&LIMITS)).unwrap_or(false)
}

/// A sequence as a text for a message.
fn shown(value: &Sequence<'_>) -> String {
    let items = value.iter().take(20).map(|item| format!("{:?} {}", item.atomic_type(), text(&item)));
    format!("({})", items.collect::<Vec<_>>().join(", "))
}

/// Whether an expression about a value, the variable `result`, is true.
fn holds(names: &Names<'_>, clock: &Clock, value: &Sequence<'_>, expression: &str) -> Verdict {
    let values = [value.clone()];
    let compiled = names.compiled(expression, &["result"]);
    match compiled.as_ref().map(|compiled| evaluated(compiled, &values, clock)) {
        Ok(Ok(truth)) => Verdict::of(is_boolean(&truth, true), || format!("{expression} is false for {}", shown(value))),
        Ok(Err(code)) => Verdict::Failed(format!("{expression} raises {code}")),
        Err(_) => Verdict::Failed(format!("{expression} is refused")),
    }
}

/// How the items of two sequences are compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Order {
    /// Each item is compared with the one at the same position.
    Kept,
    /// Each item is compared with every other one.
    Ignored,
}

/// Whether the items of a value are those of an expression.
fn has_items(names: &Names<'_>, clock: &Clock, value: &Sequence<'_>, expression: &str, order: Order) -> Verdict {
    let compiled = names.compiled(expression, &[]);
    let Ok(Ok(expected)) = compiled.as_ref().map(|compiled| evaluated(compiled, &[], clock)) else {
        return Verdict::Failed(format!("{expression} has no value"));
    };
    let mut rest = expected.iter().collect::<Vec<_>>();
    let differs = || Verdict::Failed(format!("{} is not {expression}", shown(value)));
    for item in value.iter() {
        let candidates = if order == Order::Ignored { rest.len() } else { rest.len().min(1) };
        let Some(place) = rest.iter().take(candidates).position(|candidate| are_equal(&item, candidate)) else {
            return differs();
        };
        rest.remove(place);
    }
    if rest.is_empty() { Verdict::Passed } else { differs() }
}

/// Whether a sequence is one boolean with this value.
fn is_boolean(value: &Sequence<'_>, truth: bool) -> bool {
    let mut items = value.iter();
    let only = items.next().filter(|_| value.len() == 1);
    only.is_some_and(|item| matches!(item.value(), Value::Boolean(found) if *found == truth))
}

/// Checks an assertion of a case against the outcome of its expression.
fn check(names: &Names<'_>, clock: &Clock, outcome: &Outcome<'_>, assertion: &Assertion) -> Verdict {
    let each = |parts: &[Assertion]| parts.iter().map(|part| check(names, clock, outcome, part)).collect::<Vec<_>>();
    if let Assertion::All(parts) = assertion {
        return Verdict::all(&each(parts));
    }
    if let Assertion::Any(parts) = assertion {
        return Verdict::any(&each(parts));
    }
    if let Assertion::Not(part) = assertion {
        return check(names, clock, outcome, part).not();
    }
    let value = match (outcome, assertion) {
        (Err(code), Assertion::Error(expected)) => {
            return Verdict::of(expected == "*" || expected == code, || format!("{code} in place of {expected}"));
        }
        (Err(code), expected) => return Verdict::Failed(format!("{code} in place of {expected:?}")),
        (Ok(value), _) => value,
    };
    let differs = || format!("{} in place of {assertion:?}", shown(value));
    match assertion {
        Assertion::True => Verdict::of(is_boolean(value, true), differs),
        Assertion::False => Verdict::of(is_boolean(value, false), differs),
        Assertion::Empty => Verdict::of(value.is_empty(), differs),
        Assertion::Count(count) => Verdict::of(value.len() == *count as u128, differs),
        Assertion::Equal(expression) => holds(names, clock, value, &format!("$result eq ({expression})")),
        Assertion::DeepEqual(expression) => has_items(names, clock, value, &format!("({expression})"), Order::Kept),
        Assertion::Permutation(expression) => has_items(names, clock, value, &format!("({expression})"), Order::Ignored),
        Assertion::Type(expected) => holds(names, clock, value, &format!("$result instance of {expected}")),
        Assertion::Holds(expression) => holds(names, clock, value, expression),
        Assertion::StringValue { text: expected, is_normalized } => {
            let found = value.iter().map(|item| text(&item)).collect::<Vec<_>>().join(" ");
            let normalized = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
            let are_equal = found == *expected || *is_normalized && normalized(&found) == normalized(expected);
            Verdict::of(are_equal, differs)
        }
        Assertion::All(_) | Assertion::Any(_) | Assertion::Not(_) | Assertion::Error(_) | Assertion::OfNodes(_) => Verdict::Failed(differs()),
    }
}

/// Runs a case.
pub(super) fn verdict(case: &TestCase) -> Verdict {
    with_outcome(case, |names, clock, outcome| check(names, clock, outcome, &case.expected))
}

/// Whether a case ends with an error because its document is missing. It needs a context node, a document by its URI, or a
/// variable whose value is a document.
pub(super) fn asks_for_a_document(case: &TestCase) -> bool {
    let names_document = || case.environment.documents.iter().any(|name| case.expression.contains(&format!("${name}")));
    with_outcome(case, |_, _, outcome| match outcome {
        Ok(_) => false,
        Err(code) => ["XPDY0002", "XPTY0020", "FODC0002"].contains(&code.as_str()) || code == "XPST0008" && names_document(),
    })
}

/// Evaluates a case and calls `judge` with the outcome. An error in the expression for a variable is the outcome of the case.
fn with_outcome<T>(case: &TestCase, judge: impl FnOnce(&Names<'_>, &Clock, &Outcome<'_>) -> T) -> T {
    let names = Names::of(&case.environment);
    let clock = Clock::new(&names.namespaces);
    let variables = &case.environment.variables;
    let sources = variables.iter().map(|(_, source)| names.compiled(source, &[])).collect::<Vec<_>>();
    let mut values = Vec::new();
    for source in &sources {
        match source.as_ref().map(|source| evaluated(source, &[], &clock)) {
            Ok(Ok(value)) => values.push(value),
            Ok(outcome @ Err(_)) => return judge(&names, &clock, &outcome),
            Err(code) => return judge(&names, &clock, &Err(code.clone())),
        }
    }
    let variables = variables.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>();
    match names.compiled(&case.expression, &variables) {
        Ok(compiled) => judge(&names, &clock, &evaluated(&compiled, &values, &clock)),
        Err(code) => judge(&names, &clock, &Err(code)),
    }
}
