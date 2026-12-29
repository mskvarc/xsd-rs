//! The expressions in the tests of other projects, which `tests/corpus/` imports.
//!
//! The outcome of every vector has to be the one that its source expects, or the one of a ruling in
//! `tests/corpus/rulings.toml`.

mod check;
mod reader;

use crate::regular_expression::tests::source;
use check::difference;
use reader::{ExpressionVector, Outcome, Subject, answers};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    format,
    fs,
    io::{Write, stderr},
    path::{Path, PathBuf},
    process::Command,
    string::String,
    vec::Vec,
};
use toml::Table;

/// The number of vectors that the repository does not hold.
const WITHHELD: usize = 471;

/// The directory of the vectors, or `None` with a message in the published package, which does not have them.
fn directory() -> Option<PathBuf> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus");
    if !directory.is_dir() {
        writeln!(stderr(), "the package holds no vectors, so none is evaluated").unwrap();
        return None;
    }
    Some(directory)
}

/// The vectors in the repository.
fn stored(directory: &Path) -> Vec<ExpressionVector> {
    let files = fs::read_dir(directory.join("expressions")).unwrap();
    let texts = files.map(|file| fs::read_to_string(file.unwrap().path()).unwrap()).collect::<Vec<_>>();
    texts
        .iter()
        .flat_map(|text| text.lines())
        .map(|line| ExpressionVector::from_line(line).unwrap())
        .collect()
}

/// The vectors that are not stored in the repository. They are examples of a standard or come from a test suite of W3C, whose
/// licences do not clearly allow a copy. `None` with a message when the sources are missing.
fn withheld(directory: &Path) -> Option<Vec<ExpressionVector>> {
    let corpus = source("elementpath")?;
    let script = directory.join("import/examples.py");
    let output = Command::new("python3").arg("-I").arg(script).arg(corpus.parent().unwrap()).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    Some(text.lines().map(|line| ExpressionVector::from_line(line).unwrap()).collect())
}

/// The correct outcomes from `rulings.toml` for the expressions that a source gets wrong.
fn ruled(directory: &Path) -> BTreeMap<Subject, Outcome> {
    let table: Table = toml::from_str(&fs::read_to_string(directory.join("rulings.toml")).unwrap()).unwrap();
    let list = table.get("ruling").and_then(toml::Value::as_array).unwrap();
    list.iter().flat_map(|ruling| answers(ruling.as_table().unwrap()).unwrap()).collect()
}

#[test]
fn every_expression_of_the_corpus_has_the_outcome_of_its_source_or_of_a_ruling() {
    let Some(directory) = directory() else { return };
    let mut vectors = stored(&directory);
    if let Some(withheld) = withheld(&directory) {
        assert_eq!(withheld.len(), WITHHELD);
        vectors.extend(withheld);
    }
    let rulings = ruled(&directory);
    let (mut used, mut faults) = (BTreeSet::new(), Vec::new());
    for vector in &vectors {
        let ruling = rulings.get(&vector.subject);
        let fault = difference(&vector.subject, ruling.unwrap_or(&vector.outcome));
        faults.extend(fault.map(|text| format!("{:?} {text}", vector.tests)));
        if ruling.is_some_and(|ruling| *ruling != vector.outcome) {
            used.insert(&vector.subject);
        }
    }
    // A withheld vector cannot be ruled on, because the ruling would hold a copy of it. So the sources are not needed here.
    let unused = rulings.keys().filter(|subject| !used.contains(subject));
    faults.extend(unused.map(|subject| format!("no test needs the ruling on {subject:?}")));
    assert!(faults.is_empty(), "{} of {} vectors\n{}", faults.len(), vectors.len(), faults.join("\n"));
}
