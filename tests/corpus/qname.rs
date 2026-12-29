//! The vectors of `QName` that jing gives with their namespace declarations, run against an implementation that needs them.

use crate::{
    collection::Collection,
    importer::directory,
    rulings::Rulings,
    runner::{Implementation, Report, run},
    vector::{Context, Relation, TypedLiteral, Vector},
};
use std::fs;

/// The values of `QName`, as XSD 1.1 Part 2 section 3.3.18 maps them. It takes any text without a colon for a name.
struct Names;

/// The namespace name, if there is one, and the local name that a literal stands for in the context.
fn value<'a>(literal: &'a str, context: &'a Context) -> Option<(Option<&'a str>, &'a str)> {
    let namespaces = context.namespaces.as_ref()?;
    match literal.split(':').collect::<Vec<_>>().as_slice() {
        [local] => Some((namespaces.get("").map(String::as_str), *local)),
        [prefix, local] => Some((Some(namespaces.get(*prefix)?.as_str()), *local)),
        _other => None,
    }
}

impl Implementation for Names {
    fn is_valid(&self, literal: &str, context: &Context) -> Option<bool> {
        Some(value(literal, context).is_some())
    }

    fn canonical(&self, _literal: &str, _context: &Context) -> Option<String> {
        None
    }

    fn holds(&self, literal: &str, relation: Relation, other: &TypedLiteral, context: &Context) -> Option<bool> {
        let same = value(literal, context)? == value(&other.text, context)?;
        match relation {
            Relation::Equal | Relation::Identical => Some(same),
            Relation::Unequal | Relation::Distinct | Relation::Incomparable => Some(!same),
            Relation::Less | Relation::Greater => Some(false),
        }
    }
}

#[test]
fn a_relation_of_names_is_asked_with_the_declarations_around_them() {
    let mut collection = Collection::default();
    for line in fs::read_to_string(directory().join("vectors/jing-trang.jsonl")).unwrap().lines() {
        collection.add(Vector::from_line(line).unwrap());
    }
    // Eleven literals are valid or not, `foo`, `x:foo`, `x:bar`, `y:foo` and `y:bar` equal another text or themselves, and the
    // five classes differ in ten pairs.
    let expected = Report {
        passed: 11 + 6 + 10,
        ..Report::default()
    };
    assert_eq!(run(&collection, &Rulings::default(), "QName", &Names), expected);
}
