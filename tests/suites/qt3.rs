//! The number of test cases that the reader finds in the W3C test suite for XPath and XQuery.

#[path = "../../src/xpath/tests/qt3/reader.rs"]
mod reader;

use crate::{identifiers::is_rule, plain, suite};
use reader::{Assertion, Reason, TestCase, read};
use std::{collections::BTreeMap, fs, path::Path, sync::OnceLock};

/// All cases of the suite, read once, or `None` without the suite.
fn cases() -> Option<&'static [TestCase]> {
    static CASES: OnceLock<Option<Vec<TestCase>>> = OnceLock::new();
    CASES.get_or_init(|| Some(read(&suite("qt3tests")?).unwrap())).as_deref()
}

/// The names of the assertions in an assertion, itself included.
fn count(assertion: &Assertion, counts: &mut BTreeMap<&'static str, usize>) {
    let name = match assertion {
        Assertion::True => "true",
        Assertion::False => "false",
        Assertion::Empty => "empty",
        Assertion::Equal(_) => "equal",
        Assertion::DeepEqual(_) => "deep equal",
        Assertion::Permutation(_) => "permutation",
        Assertion::StringValue { .. } => "string value",
        Assertion::Type(_) => "type",
        Assertion::Count(_) => "count",
        Assertion::Holds(_) => "holds",
        Assertion::Error(_) => "error",
        Assertion::All(parts) => {
            for part in parts {
                count(part, counts);
            }
            "all"
        }
        Assertion::Any(parts) => {
            for part in parts {
                count(part, counts);
            }
            "any"
        }
        Assertion::Not(part) => {
            count(part, counts);
            "not"
        }
        Assertion::OfNodes(_) => "of nodes",
    };
    *counts.entry(name).or_default() += 1;
}

#[test]
fn cor_10_every_case_of_the_xpath_suite_is_read() {
    let Some(cases) = cases() else { return };
    assert_eq!(cases.len(), 31_821);
    let for_xpath_20 = cases.iter().filter(|case| case.skipped != Some(Reason::OtherLanguage));
    assert_eq!(for_xpath_20.count(), 15_370);
    assert_eq!(cases.iter().filter(|case| case.skipped.is_none()).count(), 14_074);
}

/// The cells of each row in the table of the cases that the evaluator does not pass, without the marks of code.
fn differences() -> Vec<[&'static str; 6]> {
    let table = include_str!("../../src/xpath/tests/qt3/expected-differences.md");
    let rows = table.lines().filter(|line| line.starts_with("| `"));
    rows.map(|row| {
        let cells: Vec<_> = row.trim_matches('|').split(" | ").map(|cell| cell.trim().trim_matches('`')).collect();
        cells.try_into().unwrap()
    })
    .collect()
}

#[test]
fn a_difference_is_a_case_that_runs_names_a_rule_and_quotes_the_standard() {
    let differences = differences();
    assert_eq!(differences.len(), 30);
    let Some(cases) = cases() else { return };
    let directory = suite("spec").unwrap();
    let standards = ["xpath-functions-20101214.html", "xpath20.html", "xmlschema11-1.html", "xmlschema11-2.html"];
    let standards = standards.map(|name| plain(&fs::read_to_string(directory.join(name)).unwrap()));
    for [set, name, expected, _found, rule, text] in differences {
        let case = cases.iter().find(|case| (case.set.as_str(), case.name.as_str()) == (set, name)).unwrap();
        let expects_false = case.expected == Assertion::False;
        assert_eq!((case.skipped, expects_false), (None, expected == "false"), "{name}");
        assert!(is_rule(rule), "{name} names no rule");
        assert!(
            standards.iter().any(|standard| standard.contains(text)),
            "{name} quotes a text that no standard has"
        );
    }
}

#[test]
fn of_two_cases_that_contradict_each_other_one_is_a_difference() {
    let Some(cases) = cases() else { return };
    let running = || cases.iter().filter(|case| case.skipped.is_none());
    let mut contradicting = Vec::new();
    for without in running().filter(|case| case.normalization.as_ref().is_some_and(|(_, is_needed)| !is_needed)) {
        let form = without.normalization.clone().map(|(form, _)| (form, true));
        let with = running().find(|case| (&case.set, &case.expression, &case.normalization) == (&without.set, &without.expression, &form));
        assert_eq!(without.expected, Assertion::Error("FOCH0003".to_owned()));
        let with = with.unwrap();
        assert_ne!(without.expected, with.expected);
        contradicting.push((with.set.as_str(), with.name.as_str()));
    }
    let listed: Vec<_> = differences().into_iter().filter(|[set, ..]| *set == "fn-normalize-unicode").collect();
    assert_eq!(contradicting, listed.iter().map(|[set, name, ..]| (*set, *name)).collect::<Vec<_>>());
}

#[test]
fn the_cases_that_do_not_run_have_a_reason() {
    let Some(cases) = cases() else { return };
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    for reason in cases.iter().filter_map(|case| case.skipped) {
        *reasons.entry(reason.to_string()).or_default() += 1;
    }
    let expected = [
        ("for another language than XPath 2.0", 16_451),
        ("has a source document", 1_114),
        ("needs a collection", 7),
        ("needs a schema", 64),
        ("needs an optional feature", 91),
        ("right for XML 1.1 alone", 7),
        ("right for XSD 1.0 alone", 13),
    ];
    assert_eq!(reasons.iter().map(|(reason, count)| (reason.as_str(), *count)).collect::<Vec<_>>(), expected);
}

#[test]
fn the_cases_that_run_assert_what_an_evaluator_without_nodes_can_check() {
    let Some(cases) = cases() else { return };
    let mut counts = BTreeMap::new();
    cases
        .iter()
        .filter(|case| case.skipped.is_none())
        .for_each(|case| count(&case.expected, &mut counts));
    let expected = [
        ("all", 247),
        ("any", 410),
        ("count", 50),
        ("deep equal", 165),
        ("empty", 41),
        ("equal", 2_107),
        ("error", 3_155),
        ("false", 1_795),
        ("holds", 12),
        ("permutation", 31),
        ("string value", 2_353),
        ("true", 4_830),
        ("type", 241),
    ];
    assert_eq!(counts.into_iter().collect::<Vec<_>>(), expected);
}

/// Reads a suite with one test set, whose cases are given as XML.
fn read_cases(name: &str, set: &str) -> Result<Vec<TestCase>, String> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&directory).unwrap();
    let root = r#"xmlns="http://www.w3.org/2010/09/qt-fots-catalog""#;
    let shared = r#"<environment name="shared"><source role="." file="a.xml"/></environment>"#;
    let catalog = format!(r#"<catalog {root}>{shared}<test-set name="set" file="set.xml"/></catalog>"#);
    fs::write(directory.join("catalog.xml"), catalog).unwrap();
    fs::write(directory.join("set.xml"), format!(r#"<test-set {root} name="set">{set}</test-set>"#)).unwrap();
    fs::write(directory.join("outside.xq"), "1 + 1").unwrap();
    read(&directory)
}

#[test]
fn a_case_is_read_with_its_environment_and_its_assertions() {
    let cases = read_cases(
        "qt3-case",
        r#"<environment name="own"><namespace prefix="p" uri="urn:p"/><param name="v" select="1, 2"/></environment>
        <test-case name="named"><environment ref="own"/><test>p:f($v) <!-- -->lt <![CDATA[<]]></test><result><any-of>
            <assert-string-value normalize-space="true">a  b</assert-string-value><assert-string-value>c</assert-string-value>
            <error code="XPTY0004"/><not><assert-count> 2 </assert-count></not><assert-xml>x</assert-xml></any-of></result></test-case>
        <test-case name="local"><environment><static-base-uri uri="urn:b"/><collation uri="urn:c"/><collation uri="urn:d" default="true"/></environment>
            <test file="outside.xq"/><result><assert-eq>2</assert-eq></result></test-case>"#,
    )
    .unwrap();
    let string_value = |text: &str, is_normalized| Assertion::StringValue {
        text: text.to_owned(),
        is_normalized,
    };
    let [named, local] = cases.as_slice() else {
        panic!("{cases:?}");
    };
    assert_eq!(
        (named.set.as_str(), named.name.as_str(), named.expression.as_str()),
        ("set", "named", "p:f($v) lt <")
    );
    assert_eq!(named.environment.namespaces, BTreeMap::from([("p".to_owned(), "urn:p".to_owned())]));
    assert_eq!(named.environment.variables, [("v".to_owned(), "1, 2".to_owned())]);
    assert_eq!(named.skipped, None);
    let expected = Assertion::Any(vec![
        string_value("a  b", true),
        string_value("c", false),
        Assertion::Error("XPTY0004".to_owned()),
        Assertion::Not(Box::new(Assertion::Count(2))),
        Assertion::OfNodes("assert-xml".to_owned()),
    ]);
    assert_eq!(named.expected, expected);
    assert_eq!((local.expression.as_str(), &local.expected), ("1 + 1", &Assertion::Equal("2".to_owned())));
    assert_eq!(
        (local.environment.base_uri.as_deref(), local.environment.collation.as_deref()),
        (Some("urn:b"), Some("urn:d"))
    );
}

#[test]
fn a_dependency_of_the_set_or_of_the_case_can_rule_a_case_out() {
    let case = |inner: &str| format!(r#"<test-case name="a">{inner}<test>1</test><result><assert-true/></result></test-case>"#);
    let skipped = |name: &str, set: &str, inner: &str| read_cases(name, &format!("{set}{}", case(inner))).unwrap()[0].skipped;
    let later = r#"<dependency type="spec" value="XP30+ XQ10+"/>"#;
    let any = r#"<dependency type="spec" value="XQ10+ XP20+"/>"#;
    assert_eq!(skipped("qt3-none", "", ""), None);
    assert_eq!(skipped("qt3-any", any, any), None);
    assert_eq!(skipped("qt3-set", later, any), Some(Reason::OtherLanguage));
    assert_eq!(skipped("qt3-later", any, later), Some(Reason::OtherLanguage));
    assert_eq!(skipped("qt3-xsd", "", r#"<dependency type="xsd-version" value="1.0"/>"#), Some(Reason::Xsd10));
    assert_eq!(skipped("qt3-xsd-11", "", r#"<dependency type="xsd-version" value="1.1"/>"#), None);
    assert_eq!(skipped("qt3-xml", "", r#"<dependency type="xml-version" value="1.1"/>"#), Some(Reason::Xml11));
    assert_eq!(
        skipped("qt3-feature", "", r#"<dependency type="feature" value="staticTyping"/>"#),
        Some(Reason::OptionalFeature)
    );
    assert_eq!(
        skipped("qt3-no-feature", "", r#"<dependency type="feature" value="staticTyping" satisfied="false"/>"#),
        None
    );
    let form = r#"<dependency type="unicode-normalization-form" value="NFD" satisfied="false"/>"#;
    assert_eq!(skipped("qt3-form", "", form), None);
    assert_eq!(skipped("qt3-source", "", r#"<environment ref="shared"/>"#), Some(Reason::SourceDocument));
    let variable = r#"<environment><source role="$works" file="works.xml"/></environment>"#;
    assert_eq!(read_cases("qt3-variable", &case(variable)).unwrap()[0].environment.documents, ["works"]);
    assert_eq!(skipped("qt3-module", "", r#"<module uri="urn:m" file="m.xq"/>"#), Some(Reason::Module));
}

#[test]
fn a_case_that_cannot_be_read_is_an_error() {
    let faults = [
        r#"<test-case name="a"><test>1</test></test-case>"#,
        r#"<test-case name="a"><test>1</test><result><assert-magic/></result></test-case>"#,
        r#"<test-case name="a"><test>1</test><result><all-of><assert-magic/></all-of></result></test-case>"#,
        r#"<test-case name="a"><environment ref="missing"/><test>1</test><result><assert-true/></result></test-case>"#,
        "<test-case><test>1</test><result><assert-true/></result></test-case>",
    ];
    for (at, fault) in faults.iter().enumerate() {
        assert!(read_cases(&format!("qt3-fault-{at}"), fault).is_err(), "{fault}");
    }
}
