//! The number of vectors of each source, datatype and kind, compared with `counts.toml`.

use crate::{
    definition::Definition,
    expressions::{ExpressionVector, Outcome},
    importer::{directory, imported, sources},
    vector::Vector,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::Path,
};

/// The numbers of one source as a piece of TOML.
fn counts(source: &str, vectors: &str, expressions: &str, unread: &str) -> String {
    let mut rows = BTreeSet::new();
    let mut tables: BTreeMap<String, BTreeMap<&str, usize>> = BTreeMap::new();
    for line in vectors.lines() {
        let vector = Vector::from_line(line).unwrap();
        let name = match &vector.subject.datatype {
            Definition::BuiltIn(name) => name.clone(),
            Definition::Restriction { .. } | Definition::List(_) | Definition::Union(_) => "user-defined".to_owned(),
        };
        let table = tables.entry(name).or_default();
        let mut count = |kind| *table.entry(kind).or_default() += 1;
        count(match (&vector.literal, vector.is_valid) {
            (Some(_), true) => "valid",
            (Some(_), false) => "invalid",
            (None, true) => "valid-definition",
            (None, false) => "invalid-definition",
        });
        if vector.canonical.is_some() {
            count("canonical");
        }
        for (relation, _) in &vector.relations {
            count(relation.name());
        }
        rows.extend(vector.tests);
    }
    for line in expressions.lines() {
        let vector = ExpressionVector::from_line(line).unwrap();
        let kind = match vector.outcome {
            Outcome::Items(_) => "result",
            Outcome::Error(_) => "error",
        };
        *tables.entry("expressions".to_owned()).or_default().entry(kind).or_default() += 1;
        rows.extend(vector.tests);
    }
    let mut text = format!("[{source}]\nread = {}\nunread = {}\n", rows.len(), unread.lines().count());
    for (datatype, table) in tables {
        let cells: Vec<_> = table.iter().map(|(kind, count)| format!("{kind} = {count}")).collect();
        writeln!(text, "{datatype} = {{ {} }}", cells.join(", ")).unwrap();
    }
    text
}

#[test]
fn cor_8_no_number_of_vectors_changes_unseen() {
    let recorded = fs::read_to_string(directory().join("counts.toml")).unwrap();
    let recorded_tables: Vec<_> = recorded.split("\n\n").skip(1).map(str::trim).collect();
    let imported = imported().unwrap();
    let mut tables = Vec::new();
    for source in sources().unwrap() {
        let from = if source.is_stored { Some(directory()) } else { imported.clone() };
        if let Some(from) = from {
            let read = |file: String| fs::read_to_string(from.join(file)).unwrap();
            tables.push(counts(
                &source.name,
                &read(format!("vectors/{}.jsonl", source.name)),
                &fs::read_to_string(from.join(format!("expressions/{}.jsonl", source.name))).unwrap_or_default(),
                &read(format!("unread/{}.txt", source.name)),
            ));
        } else {
            println!("XSD_CORPUS is not set, so {} is not counted", source.name);
        }
    }
    let found = Path::new(env!("CARGO_TARGET_TMPDIR")).join("counts.toml");
    let head = recorded.split("\n\n").next().unwrap().trim_end();
    fs::write(&found, format!("{head}\n\n{}", tables.join("\n"))).unwrap();
    for table in &tables {
        let is_recorded = recorded_tables.contains(&table.trim());
        assert!(
            is_recorded,
            "counts.toml has other numbers, {} has the ones that were counted:\n{table}",
            found.display()
        );
    }
    assert!(
        imported.is_none() || recorded_tables.len() == tables.len(),
        "counts.toml has a source that does not exist"
    );
}

#[test]
fn a_count_tells_the_kinds_apart() {
    let vectors = r#"{"datatype":"float","literal":"1","valid":true,"canonical":"1.0E0","less":{"float":["2","3"]},"tests":{"s":["a","b"]}}
{"datatype":"float","literal":"x","valid":false,"tests":{"s":["c"]}}
{"definition":{"item":"float"},"valid":true,"tests":{"s":["c"]}}
"#;
    let expressions = r#"{"expression":"1","result":[["number","1"]],"tests":{"s":["c","d"]}}
{"expression":"a:b","error":["XPST0081"],"tests":{"s":["e"]}}
"#;
    let expected = "[s]\nread = 5\nunread = 1\nexpressions = { error = 1, result = 1 }\nfloat = { canonical = 1, invalid = 1, less = 2, valid = 1 }\nuser-defined = { valid-definition = 1 }\n";
    assert_eq!(counts("s", vectors, expressions, "f\tno literal\n"), expected);
}
