//! The vectors of every built-in datatype, run against the operations that take the datatype when the program runs.

use crate::{
    collection::Collection,
    definition::ExpandedName,
    rulings::Rulings,
    runner::{Implementation, run},
    validity::declarations,
    vector::{Context, Relation, TypedLiteral},
};
use std::cmp::Ordering;
use xsd_rs::{
    Context as Declarations,
    Datatype,
    Error,
    Value,
    error::ErrorKind,
    name::{Notation, QName},
};

/// The answers of a datatype. A question about a value beyond a limit of the crate has none.
struct Named(Datatype);

/// The declarations that a literal is read with. Where a vector lists none of a kind, the names in the literal are taken for
/// declared ones, because the value of a name depends on them.
fn declared<'a>(datatype: Datatype, literal: &'a str, context: &'a Context) -> Declarations<'a> {
    let mut declared = declarations(context);
    if context.namespaces.is_none()
        && let Some((prefix, _)) = literal.split_once(':')
    {
        declared = declared.namespace(prefix, "http://example.org/");
    }
    if context.entities.is_none() && matches!(datatype, Datatype::Entity | Datatype::Entities) {
        declared = literal.split(' ').fold(declared, Declarations::unparsed_entity);
    }
    let name = |notation: &ExpandedName| QName::new(notation.namespace.as_deref().unwrap_or_default(), &notation.local);
    let notations = context.notations.iter().flatten().map(name);
    notations.fold(declared, |declared, name| declared.notation(name.unwrap()))
}

/// The value of a literal. The datatype of notations has none itself, so its literals are resolved.
fn read(datatype: Datatype, literal: &str, context: &Context) -> Result<Value, Error> {
    let declared = declared(datatype, literal, context);
    if datatype != Datatype::Notation {
        return datatype.parse_in(literal, &declared);
    }
    match (&context.notations, xsd_rs::parse_in::<QName>(literal, &declared)) {
        (Some(_), _) => Notation::resolve(literal, &declared).map(Value::from),
        (None, name) => name.map(Notation::assume_declared).map(Value::from),
    }
}

/// The value of a literal, or `None` beyond a limit of the crate.
fn supported(datatype: Datatype, literal: &str, context: &Context) -> Option<Value> {
    match read(datatype, literal, context) {
        Ok(value) => Some(value),
        Err(error) if error.kind() == ErrorKind::Unsupported => None,
        Err(error) => panic!("{literal:?} is {error}"),
    }
}

impl Implementation for Named {
    fn is_valid(&self, literal: &str, context: &Context) -> Option<bool> {
        let value = read(self.0, literal, context);
        let has_value = value.as_ref().map_or_else(|error| error.kind() == ErrorKind::Unsupported, |_| true);
        let is_literal = self.0.validate(literal);
        if self.0 != Datatype::Notation {
            assert!(!has_value || is_literal.is_ok(), "{literal:?} has a value and is no literal of {}", self.0);
            let refusal = value.err().filter(|error| error.kind() == ErrorKind::Lexical);
            assert_eq!(refusal, is_literal.err(), "{literal:?} as {}", self.0);
        }
        Some(has_value)
    }

    fn canonical(&self, literal: &str, context: &Context) -> Option<String> {
        let value = supported(self.0, literal, context)?;
        let text = self.0.canonicalize(literal).unwrap();
        assert_eq!(self.0.canonical_text(&value).as_deref(), Ok(&*text), "{literal:?} as {}", self.0);
        Some(text.into_owned())
    }

    fn holds(&self, literal: &str, relation: Relation, other: &TypedLiteral, context: &Context) -> Option<bool> {
        let value = supported(self.0, literal, context)?;
        let other = supported(Datatype::from_name(&other.datatype)?, &other.text, context)?;
        let (order, is_equal, is_identical) = (value.partial_cmp(&other), value == other, value.identical(&other));
        let has_equal_keys = value.equality_key().is_some_and(|key| Some(key) == other.equality_key());
        assert_eq!(
            (has_equal_keys, value.identity_key() == other.identity_key()),
            (is_equal, is_identical),
            "{value} and {other}"
        );
        Some(match relation {
            Relation::Equal => is_equal,
            Relation::Unequal => !is_equal,
            Relation::Identical => is_identical,
            Relation::Distinct => !is_identical,
            Relation::Less => order == Some(Ordering::Less),
            Relation::Greater => order == Some(Ordering::Greater),
            Relation::Incomparable => order.is_none(),
        })
    }
}

#[test]
fn every_vector_of_a_built_in_datatype_passes_or_is_ruled() {
    let (collection, rulings) = (Collection::load().unwrap(), Rulings::load().unwrap());
    let (mut datatypes, mut answered, mut faults) = (0, 0, Vec::new());
    for datatype in Datatype::all().into_iter().filter(|datatype| !datatype.is_special()) {
        let report = run(&collection, &rulings, datatype.name(), &Named(datatype));
        println!(
            "{datatype}: {} passed, {} ruled, {} failed, {} unanswered",
            report.passed,
            report.ruled,
            report.failed.len(),
            report.unanswered
        );
        assert!(report.passed >= 200, "{datatype} has only {} answers", report.passed);
        datatypes += 1;
        answered += report.passed + report.ruled;
        faults.extend(report.failed);
    }
    assert!(faults.is_empty(), "{} answers are wrong:\n{}", faults.len(), faults.join("\n"));
    assert!(datatypes == 47 && answered > 40_000, "{answered} answers for {datatypes} datatypes");
}
