//! Compares the rules of `identifiers.txt` with the names of the tests, so that no rule goes without one.

use crate::module_tree::sources;
use std::{collections::BTreeSet, fs, path::Path};

/// What the lines of a list of rules say.
#[derive(Debug, Default, PartialEq)]
struct List {
    /// The identifiers, such as `DEC-7`.
    rules: BTreeSet<String>,
    /// One sentence for each identifier that stands a second time, and for each line that is none.
    faults: Vec<String>,
}

/// Reads a list with one identifier on each line, among empty lines and headings that start with `#`.
fn read(list: &str) -> List {
    let mut read = List::default();
    for line in list.lines().filter(|line| !line.is_empty() && !line.starts_with('#')) {
        if !is_identifier(line) {
            read.faults.push(format!("this line is no identifier of a rule: {line}"));
        } else if !read.rules.insert(line.to_owned()) {
            read.faults.push(format!("{line} stands more than once"));
        }
    }
    read
}

/// Whether the text has the form of `DEC-7` or `B64-11`.
fn is_identifier(text: &str) -> bool {
    text.split_once('-').is_some_and(|(prefix, number)| {
        !prefix.is_empty()
            && prefix.bytes().all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
            && !number.is_empty()
            && number.bytes().all(|byte| byte.is_ascii_digit())
    })
}

/// A function that carries `#[test]`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Test<'a> {
    /// The name of the function.
    name: &'a str,
    /// Whether it carries `ignore`, with a condition or without one.
    ignored: bool,
}

impl Test<'_> {
    /// The rule that the test is named after: `DEC-7` for `dec_7_canonical_integer_has_no_point`.
    fn rule(&self) -> Option<String> {
        let mut words = self.name.splitn(3, '_');
        let (prefix, number, _scenario) = (words.next()?, words.next()?, words.next()?);
        Some(format!("{}-{number}", prefix.to_uppercase())).filter(|identifier| is_identifier(identifier))
    }
}

/// The tests of a source file.
fn tests(source: &str) -> Vec<Test<'_>> {
    let mut tests = Vec::new();
    let (mut is_test, mut ignored) = (false, false);
    for line in source.lines().map(str::trim_start) {
        if let Some(attribute) = line.strip_prefix("#[") {
            is_test |= attribute == "test]";
            ignored |= attribute.starts_with("ignore") || attribute.starts_with("cfg_attr(") && attribute.contains("ignore");
        } else if let Some(signature) = line.strip_prefix("fn ") {
            if is_test {
                tests.extend(signature.split(['(', '<']).next().map(|name| Test { name, ignored }));
            }
            (is_test, ignored) = (false, false);
        }
    }
    tests
}

/// One sentence for each rule whose test is missing, for each test that does not run or names a rule that does not
/// exist, and for each entry of `pending` that does not belong there.
fn faults(rules: &BTreeSet<String>, pending: &BTreeSet<String>, tests: &[Test<'_>]) -> Vec<String> {
    let prefix = |identifier: &str| identifier.split_once('-').map(|(prefix, _)| prefix.to_owned());
    let prefixes = rules.iter().filter_map(|rule| prefix(rule)).collect::<BTreeSet<_>>();
    let mut tested = BTreeSet::new();
    let mut faults = Vec::new();
    for test in tests {
        let Some(rule) = test.rule().filter(|rule| prefix(rule).is_some_and(|prefix| prefixes.contains(&prefix))) else {
            continue;
        };
        if !rules.contains(&rule) {
            faults.push(format!("{} is named after {rule}, which is no rule", test.name));
        } else if test.ignored {
            faults.push(format!("{} is ignored", test.name));
        } else {
            tested.insert(rule);
        }
    }
    let missing = rules.difference(&tested).filter(|rule| !pending.contains(*rule));
    faults.extend(missing.map(|rule| format!("{rule} has no test")));
    faults.extend(pending.intersection(&tested).map(|rule| format!("{rule} has a test and is still pending")));
    faults.extend(pending.difference(rules).map(|rule| format!("{rule} is pending and is no rule")));
    faults
}

#[test]
fn every_rule_has_a_test_or_is_pending() {
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    let list = |name| read(&fs::read_to_string(package.join("tests/rules").join(name)).unwrap());
    let (all, pending) = (list("identifiers.txt"), list("pending.txt"));
    assert_eq!((all.faults, pending.faults), (vec![], vec![]));
    assert!(!all.rules.is_empty(), "identifiers.txt holds no rule");
    let sources = sources(package).unwrap();
    let tests = sources.iter().flat_map(|source| tests(source)).collect::<Vec<_>>();
    let faults = faults(&all.rules, &pending.rules, &tests);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn a_list_has_one_identifier_on_each_line() {
    let list = read("# DEC-9 in a heading\n\nDEC-7\nB64-1\nDEC-7\nDEC-8 with words\nDec-9\n");
    assert_eq!(list.rules.into_iter().collect::<Vec<_>>(), ["B64-1", "DEC-7"]);
    assert_eq!(
        list.faults,
        [
            "DEC-7 stands more than once",
            "this line is no identifier of a rule: DEC-8 with words",
            "this line is no identifier of a rule: Dec-9",
        ]
    );
}

#[test]
fn only_a_test_function_covers_a_rule() {
    let source = "fn dec_1_a_helper() {}\n    #[test]\n    #[expect(lint)]\n    fn dec_2_a_test() {}\nfn dec_3_after_a_test() {}\n// fn dec_4_a_comment() {}\n";
    assert_eq!(
        tests(source),
        [Test {
            name: "dec_2_a_test",
            ignored: false
        }]
    );
}

#[test]
fn an_ignored_test_is_known_as_one() {
    for attribute in ["ignore", "ignore = \"later\"", "cfg_attr(windows, ignore)"] {
        for source in [
            format!("#[test]\n#[{attribute}]\nfn a() {{}}\n"),
            format!("#[{attribute}]\n#[test]\nfn a() {{}}\n"),
        ] {
            let source = format!("{source}#[test]\nfn b() {{}}\n");
            let expected = [Test { name: "a", ignored: true }, Test { name: "b", ignored: false }];
            assert_eq!(tests(&source), expected, "{source}");
        }
    }
}

#[test]
fn a_test_name_gives_its_rule() {
    let cases = [
        ("dec_7_canonical_integer_has_no_point", Some("DEC-7")),
        ("b64_11_facets", Some("B64-11")),
        ("dec_7", None),
        ("dec_seven_words", None),
        ("dec__words", None),
        ("plain", None),
    ];
    for (name, rule) in cases {
        assert_eq!(Test { name, ignored: false }.rule().as_deref(), rule, "{name}");
    }
}

#[test]
fn each_kind_of_fault_is_reported() {
    let set = |identifiers: &[&str]| identifiers.iter().map(|identifier| (*identifier).to_owned()).collect::<BTreeSet<_>>();
    let tests = [
        ("a_1_runs", false),
        ("a_3_runs", false),
        ("a_4_waits", true),
        ("a_7_typo", false),
        ("utf_8_is_no_rule", false),
    ]
    .map(|(name, ignored)| Test { name, ignored });
    let found = faults(&set(&["A-1", "A-2", "A-3", "A-4"]), &set(&["A-2", "A-3", "A-9"]), &tests);
    assert_eq!(
        found,
        [
            "a_4_waits is ignored",
            "a_7_typo is named after A-7, which is no rule",
            "A-4 has no test",
            "A-3 has a test and is still pending",
            "A-9 is pending and is no rule",
        ]
    );
}
