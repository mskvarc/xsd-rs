//! The tests of the suite whose expected result does not follow from XSD 1.1.

use super::{
    cases::{Case, Content, cases},
    metadata::TestSet,
};
use crate::{identifiers::is_rule, plain, suite};
use std::{collections::BTreeSet, fs};

/// The table, with the reason for each group of tests above it.
const TABLE: &str = include_str!("expected-differences.md");

/// One row of the table.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Difference {
    /// The file with the metadata of the test.
    pub(crate) set: &'static str,
    /// The group and the name of the test, as in [`Case::name`].
    pub(crate) test: &'static str,
    /// What the suite expects, against the standard.
    pub(crate) is_valid: bool,
    /// The identifier of the rule that decides.
    pub(crate) rule: &'static str,
    /// The text of XSD 1.1 Part 2 behind the rule.
    pub(crate) text: &'static str,
    /// The address of the report about the test.
    pub(crate) report: &'static str,
}

/// Every row of the table. A row that cannot be read is a panic, so none is lost.
pub(crate) fn differences() -> Vec<Difference> {
    let rows = TABLE.lines().filter(|line| line.starts_with("| `"));
    rows.map(|row| {
        let cells: Vec<_> = row.trim_matches('|').split(" | ").map(str::trim).collect();
        let [set, name, expected, rule, quotation, report] = cells.as_slice() else {
            panic!("{row} has not six cells");
        };
        Difference {
            set: set.trim_matches('`'),
            test: name.trim_matches('`'),
            is_valid: match *expected {
                "valid" => true,
                "invalid" => false,
                other => panic!("{name} expects {other}"),
            },
            rule,
            text: quotation,
            report: report.trim_matches(['<', '>']),
        }
    })
    .collect()
}

#[test]
fn a_difference_names_a_rule_and_a_report_and_stands_once() {
    let differences = differences();
    assert_eq!(differences.len(), 26);
    let names: BTreeSet<_> = differences.iter().map(|row| (row.set, row.test)).collect();
    assert_eq!(names.len(), differences.len(), "a test stands twice");
    for row in differences {
        assert!(is_rule(row.rule), "{row:?} names no rule");
        assert!(row.report.starts_with("https://www.w3.org/Bugs/"), "{row:?} names no report");
    }
}

#[test]
fn a_difference_is_a_test_that_runs_and_quotes_the_standard() {
    let (Some(xsdtests), Some(spec)) = (suite("xsdtests"), suite("spec")) else {
        return;
    };
    let standard = plain(&fs::read_to_string(spec.join("xmlschema11-2.html")).unwrap());
    let differences = differences();
    let files: BTreeSet<_> = differences.iter().map(|row| row.set).collect();
    for file in files {
        let set = TestSet::read(&xsdtests, file).unwrap();
        let metadata = fs::read_to_string(xsdtests.join(file)).unwrap();
        let cases = cases(&set);
        for row in differences.iter().filter(|row| row.set == file) {
            let case = cases.iter().find(|case| case.name == row.test).unwrap_or_else(|| panic!("{row:?} is no test"));
            assert_eq!(case.is_valid, row.is_valid, "{row:?}");
            assert!(!matches!(case.content, Content::NotRun(_)), "{row:?} does not run");
            assert!(standard.contains(row.text), "{row:?} quotes a text that the standard does not have");
            let (_, report) = row.report.split_once("//").unwrap();
            assert!(metadata.contains(report), "{row:?} has a report that the suite does not name");
        }
    }
    let beyond: Vec<_> = differences.iter().filter(|row| row.report.ends_with("=4113")).collect();
    let set = TestSet::read(&xsdtests, "msMeta/Regex_w3c.xml").unwrap();
    let named = cases(&set).into_iter().filter(|case| beyond.iter().any(|row| row.test == case.name));
    let has_high =
        |case: &Case| matches!(&case.content, Content::Values { texts, .. } if texts.iter().any(|text| text.text.contains(|character| character > '\u{FFFF}')));
    assert_eq!(named.filter(has_high).count(), 22, "the texts with a character above U+FFFF");
    let metadata = fs::read_to_string(xsdtests.join("msMeta/Regex_w3c.xml")).unwrap();
    assert_eq!(metadata.matches("show_bug.cgi?id=4113").count(), beyond.len());
}
