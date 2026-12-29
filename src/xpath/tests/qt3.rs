//! The cases of the W3C XPath test suite that an evaluator of XPath 2.0 without nodes has to pass.
//!
//! Every case passes or is listed in `qt3/expected-differences.md`.

mod check;
mod reader;

use crate::regular_expression::tests::source;
use check::{Verdict, asks_for_a_document, verdict};
use reader::{Reason, read};
use std::{collections::BTreeSet, format, vec::Vec};

/// The table of the cases with another result, with the reason for each group above it.
const DIFFERENCES: &str = include_str!("qt3/expected-differences.md");

/// The number of cases that pass. Together with the 30 cases of the table these are all 14,074 that run.
const PASSING: usize = 14_044;

/// The set and the name of each case in the table.
fn differences() -> impl Iterator<Item = (&'static str, &'static str)> {
    let rows = DIFFERENCES.lines().filter_map(|line| line.strip_prefix("| `"));
    rows.map(|row| {
        let (set, rest) = row.split_once("` | `").unwrap();
        (set, rest.split_once('`').unwrap().0)
    })
}

#[test]
fn every_case_passes_or_is_listed_as_a_difference() {
    let Some(suite) = source("qt3tests") else { return };
    let cases = read(&suite).unwrap();
    let mut others = differences().collect::<BTreeSet<_>>();
    let (mut passed, mut failed) = (0, Vec::new());
    for case in cases.iter().filter(|case| case.skipped.is_none()) {
        match verdict(case) {
            Verdict::Passed => passed += 1,
            // Every listed case has to run and to fail, so none is left over at the end.
            Verdict::Failed(_) if others.remove(&(&*case.set, &*case.name)) => {}
            Verdict::Failed(description) => failed.push(format!("{} {}: {}\n    {description}", case.set, case.name, case.expression.trim())),
        }
    }
    assert!(failed.is_empty(), "{} cases fail\n{}", failed.len(), failed.join("\n"));
    assert!(others.is_empty(), "these pass and stand in a list, or do not run: {others:?}");
    assert_eq!(passed, PASSING);
}

#[test]
fn a_case_with_a_source_document_passes_or_needs_the_document() {
    let Some(suite) = source("qt3tests") else { return };
    let cases = read(&suite).unwrap();
    let (mut passed, mut failed) = (0, Vec::new());
    for case in cases.iter().filter(|case| case.skipped == Some(Reason::SourceDocument)) {
        match verdict(case) {
            Verdict::Passed => passed += 1,
            Verdict::Failed(_) if asks_for_a_document(case) => {}
            Verdict::Failed(description) => failed.push(format!("{} {}: {}\n    {description}", case.set, case.name, case.expression.trim())),
        }
    }
    assert!(failed.is_empty(), "{} cases fail\n{}", failed.len(), failed.join("\n"));
    // The cases that pass never use the document. They have a static error, or the part with the document is never evaluated.
    assert_eq!(passed, 33);
}
