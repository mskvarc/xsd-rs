//! The vectors of `boolean`, run against an implementation that is short enough to read, and the counts of the report.

use crate::{
    collection::Collection,
    rulings::Rulings,
    runner::{Implementation, Report, run},
    vector::{Context, Relation, TypedLiteral, Vector},
};

/// The two values of `boolean` as XSD 1.1 Part 2 section 3.3.2 maps them.
struct Booleans;

/// The value of a literal.
fn value(literal: &str) -> Option<bool> {
    match literal {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _other => None,
    }
}

impl Implementation for Booleans {
    fn is_valid(&self, literal: &str, _context: &Context) -> Option<bool> {
        Some(value(literal).is_some())
    }

    fn canonical(&self, literal: &str, _context: &Context) -> Option<String> {
        value(literal).map(|value| value.to_string())
    }

    fn holds(&self, literal: &str, relation: Relation, other: &TypedLiteral, _context: &Context) -> Option<bool> {
        let same = other.datatype == "boolean" && value(literal)? == value(&other.text)?;
        match relation {
            Relation::Equal | Relation::Identical => Some(same),
            Relation::Unequal | Relation::Distinct | Relation::Incomparable => Some(!same),
            Relation::Less | Relation::Greater => Some(false),
        }
    }
}

/// An implementation that is wrong about everything and orders nothing.
struct Contrary;

impl Implementation for Contrary {
    fn is_valid(&self, literal: &str, _context: &Context) -> Option<bool> {
        Some(value(literal).is_none())
    }

    fn canonical(&self, _literal: &str, _context: &Context) -> Option<String> {
        Some("maybe".to_owned())
    }

    fn holds(&self, _literal: &str, _relation: Relation, _other: &TypedLiteral, _context: &Context) -> Option<bool> {
        None
    }
}

/// Vectors of `boolean` from two sources, one of which is wrong about `yes` and about the canonical form of `1`.
fn example() -> Collection {
    let lines = [
        r#"{"datatype":"boolean","literal":"1","valid":true,"canonical":"true","equal":{"boolean":["true"]},"tests":{"one":["a"]}}"#,
        r#"{"datatype":"boolean","literal":"1","valid":true,"canonical":"1","unequal":{"boolean":["true"]},"tests":{"two":["b"]}}"#,
        r#"{"datatype":"boolean","literal":"yes","valid":true,"tests":{"two":["c"]}}"#,
        r#"{"datatype":"string","literal":"yes","valid":true,"tests":{"two":["d"]}}"#,
    ];
    let mut collection = Collection::default();
    for line in lines {
        collection.add(Vector::from_line(line).unwrap());
    }
    collection
}

/// The rulings against the second source.
const RULINGS: &str = r#"
[[ruling]]
id = "literals"
rule = "BOOL-2"
standard = "xmlschema11-2"
text = "the four literals"
invalid.boolean = ["yes"]
canonical.boolean = [["1", "true"]]
equal.boolean = [["1", "true"]]
"#;

#[test]
fn the_vectors_of_one_datatype_run_against_an_implementation() {
    let report = run(&Collection::load().unwrap(), &Rulings::load().unwrap(), "boolean", &Booleans);
    assert_eq!(report.failed, Vec::<String>::new());
    assert!(report.passed > 200, "{report}");
    assert_eq!((report.ruled, report.unanswered), (0, 0));
}

#[test]
fn a_report_counts_passed_ruled_failed_and_unanswered_apart() {
    let (collection, rulings) = (example(), Rulings::from_text(RULINGS).unwrap());
    // Valid twice, one canonical form and one relation agree. The other form, the other relation and `yes` are ruled.
    let expected = Report {
        passed: 3,
        ruled: 3,
        ..Report::default()
    };
    assert_eq!(run(&collection, &rulings, "boolean", &Booleans), expected);

    let report = run(&collection, &rulings, "boolean", &Contrary);
    let failed = [
        r#""1" is valid as boolean (one: a, two: b): false instead of true"#,
        r#"the canonical form of "1" as boolean (two: b): "maybe" instead of "true""#,
        r#"the canonical form of "1" as boolean (one: a): "maybe" instead of "true""#,
        r#""yes" is valid as boolean (two: c): true instead of false"#,
    ];
    assert_eq!(report.failed, failed);
    assert_eq!((report.passed, report.ruled, report.unanswered), (0, 0, 2));
    assert!(report.to_string().starts_with("0 passed, 4 failed, 0 ruled, 2 unanswered\n"), "{report}");
}

#[test]
fn without_a_ruling_a_wrong_test_is_a_failure() {
    let report = run(&example(), &Rulings::default(), "boolean", &Booleans);
    let failed = [
        r#"the canonical form of "1" as boolean (two: b): "true" instead of "1""#,
        r#""1"^^boolean is unequal to "true"^^boolean (two: b): false instead of true"#,
        r#""yes" is valid as boolean (two: c): false instead of true"#,
    ];
    assert_eq!(report.failed, failed);
}
