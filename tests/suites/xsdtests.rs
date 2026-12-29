//! The number of tests that the reader finds in the W3C XML Schema test suite, and what it makes of them.

#[cfg(feature = "assertions")]
mod answers;
pub(crate) mod cases;
pub(crate) mod document;
pub(crate) mod expected_differences;
pub(crate) mod instance;
pub(crate) mod metadata;
pub(crate) mod schema;

use crate::{definition::Definition, suite};
use cases::{Case, Content, OTHER_RULES, cases};
use expected_differences::differences;
use metadata::{Expected, TestGroup, TestSet, files};
use roxmltree::Document;
use std::{
    collections::BTreeSet,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

/// How the reader sorts the tests of a set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Counts {
    /// The schemas that conform.
    conforming: usize,
    /// The schemas with a definition that cannot be made.
    broken: usize,
    /// The schemas that break a rule on the form of a schema document.
    refused: usize,
    /// The valid instances.
    valid: usize,
    /// The invalid instances.
    invalid: usize,
    /// The tests that do not run.
    not_run: usize,
}

/// The sets that are about datatypes, with their tests as the reader sorts them, in the order of the fields of `Counts`.
///
/// The three sets about assertions are here for the facet. Their many complex types with an `assert` do not run.
///
/// The sums are the sizes of the sets. How the tests fall into the fields is what the reader found, so these numbers show a
/// change of the reader and do not prove it right.
const DATATYPE_SETS: [(&str, [usize; 6]); 34] = [
    ("nistMeta/NISTXMLSchemaDatatypes.testSet", [3_953, 0, 0, 10_609, 8_608, 0]),
    ("msMeta/DataTypes_w3c.xml", [1_495, 748, 0, 721, 456, 14]),
    ("msMeta/Regex_w3c.xml", [1_989, 601, 0, 587, 842, 3]),
    ("msMeta/SimpleType_w3c.xml", [184, 43, 97, 59, 35, 25]),
    ("msMeta/Errata10_w3c.xml", [14, 0, 2, 8, 2, 5]),
    ("sunMeta/SType.testSet", [131, 2, 5, 135, 62, 3]),
    ("saxonMeta/Simple.testSet", [17, 9, 31, 19, 19, 13]),
    ("saxonMeta/Zone.testSet", [12, 5, 0, 27, 19, 11]),
    ("saxonMeta/XmlVersions.testSet", [12, 0, 0, 12, 21, 6]),
    ("oracleMeta/Zone.testSet", [5, 4, 0, 10, 7, 0]),
    ("wgMeta/IRI.testSet", [1, 0, 0, 6, 6, 0]),
    ("ibmMeta/date.testSet", [1, 0, 0, 1, 0, 0]),
    ("ibmMeta/time.testSet", [1, 0, 0, 4, 0, 0]),
    ("ibmMeta/dateTimeStamp.testSet", [11, 17, 0, 10, 5, 0]),
    ("ibmMeta/dayTimeDuration.testSet", [12, 12, 0, 5, 6, 1]),
    ("ibmMeta/yearMonthDuration.testSet", [13, 12, 0, 6, 6, 1]),
    ("ibmMeta/gDay.testSet", [1, 0, 0, 1, 0, 0]),
    ("ibmMeta/gMonth.testSet", [0, 1, 0, 0, 0, 0]),
    ("ibmMeta/gMonthDay.testSet", [1, 0, 0, 1, 0, 0]),
    ("ibmMeta/gYear.testSet", [1, 0, 0, 1, 0, 0]),
    ("ibmMeta/gYearMonth.testSet", [1, 0, 0, 1, 0, 0]),
    ("ibmMeta/float.testSet", [2, 0, 0, 2, 0, 0]),
    ("ibmMeta/double.testSet", [2, 0, 0, 2, 0, 0]),
    ("ibmMeta/unsignedInteger.testSet", [8, 0, 0, 4, 4, 0]),
    ("ibmMeta/assertion.testSet", [10, 0, 0, 7, 3, 81]),
    ("ibmMeta/assert.testSet", [14, 0, 0, 12, 7, 46]),
    ("saxonMeta/Assert.testSet", [9, 0, 0, 5, 9, 78]),
    ("ibmMeta/explicitTimezone.testSet", [14, 3, 1, 7, 7, 0]),
    ("ibmMeta/list.testSet", [1, 1, 0, 1, 0, 0]),
    ("ibmMeta/union.testSet", [14, 0, 5, 7, 7, 0]),
    ("ibmMeta/unitsLength.testSet", [6, 0, 2, 2, 4, 0]),
    ("ibmMeta/regularExpression.testSet", [8, 0, 0, 4, 4, 0]),
    ("ibmMeta/rf_whiteSpace.testSet", [2, 0, 0, 1, 1, 0]),
    ("ibmMeta/xml11Support.testSet", [11, 0, 0, 7, 4, 0]),
];

/// The cases of a set that is about datatypes.
fn cases_of_set(file: &str) -> Option<Vec<Case>> {
    Some(cases(&TestSet::read(&suite("xsdtests")?, file).unwrap()))
}

/// Sorts the cases of a set.
fn counts(cases: &[Case]) -> Counts {
    let mut counts = Counts::default();
    for case in cases {
        let place = match (&case.content, case.is_valid) {
            (Content::Definitions { .. }, true) => &mut counts.conforming,
            (Content::Definitions { .. }, false) => &mut counts.broken,
            (Content::Refused(_), _) => &mut counts.refused,
            (Content::Values { .. }, true) => &mut counts.valid,
            (Content::Values { .. }, false) => &mut counts.invalid,
            (Content::NotRun(_), _) => &mut counts.not_run,
        };
        *place += 1;
    }
    counts
}

#[test]
fn cor_10_every_test_of_the_schema_suite_is_read() {
    let Some(suite) = suite("xsdtests") else { return };
    let files = files(&suite).unwrap();
    assert_eq!(files.len(), 94);
    let differences = differences();
    let mut tests = 0;
    let mut named = BTreeSet::<&(&str, &str)>::new();
    for file in files {
        for case in cases(&TestSet::read(&suite, &file).unwrap()) {
            tests += 1;
            named.extend(OTHER_RULES.iter().filter(|(name, _)| *name == case.name));
            match &case.content {
                Content::Refused(reason) => assert!(
                    !case.is_valid || differences.iter().any(|row| (row.set, row.test) == (file.as_str(), case.name.as_str())),
                    "{file}: {} is refused, {reason}",
                    case.name
                ),
                Content::Definitions { definitions, constraints, .. } => assert!(
                    case.is_valid || !definitions.is_empty() || !constraints.is_empty(),
                    "{file}: nothing in {} can be wrong",
                    case.name
                ),
                Content::Values { texts, .. } => assert!(case.is_valid || !texts.is_empty(), "{file}: nothing in {} can be wrong", case.name),
                Content::NotRun(_) => {}
            }
        }
    }
    assert_eq!(tests, 41_766);
    assert_eq!(named.len(), OTHER_RULES.len(), "a test with a rule of another part is not there");
}

#[test]
fn the_sets_are_those_of_the_two_indexes_of_the_suite() {
    let Some(suite) = suite("xsdtests") else { return };
    let named = |index: &str| -> BTreeSet<String> {
        let text = fs::read_to_string(suite.join(index)).unwrap();
        let document = Document::parse(&text).unwrap();
        let links = document.descendants().filter(|node| node.tag_name().name() == "testSetRef");
        links
            .map(|node| node.attribute((metadata::LINK, "href")).unwrap().trim_start_matches("./").to_owned())
            .collect()
    };
    let (main, extra) = (named("suite.xml"), named("extra-suite.xml"));
    assert_eq!((main.len(), extra.len()), (93, 3));
    let mut all = &main | &extra;
    assert!(all.remove("common/introspection.testSet"));
    assert_eq!(files(&suite).unwrap(), all.into_iter().collect::<Vec<_>>());
    let of_main = main.iter().flat_map(|file| TestSet::read(&suite, file).unwrap().groups);
    assert_eq!(of_main.map(|group| group.tests.len()).sum::<usize>(), 41_735);
}

#[test]
fn the_names_in_an_enumeration_have_the_declarations_of_their_schema() {
    let Some(suite) = suite("xsdtests") else { return };
    let set = TestSet::read(&suite, "nistMeta/NISTXMLSchemaDatatypes.testSet").unwrap();
    let name = "NISTSchema-SV-IV-atomic-QName-enumeration-1";
    let has_test = |group: &TestGroup| group.tests.iter().any(|test| test.name == name);
    let groups = set.groups.into_iter().filter(has_test).collect();
    let cases = cases(&TestSet { groups });
    let Content::Definitions { definitions, .. } = &cases[0].content else {
        panic!("{cases:?}");
    };
    let facets = definitions.iter().find_map(|definition| match definition {
        Definition::Restriction { facets, .. } => Some(facets),
        Definition::BuiltIn(_) | Definition::List(_) | Definition::Union(_) => None,
    });
    let facet = facets.unwrap().iter().find(|facet| facet.value == "_:cengine").unwrap();
    let namespaces = &facet.scope.as_ref().unwrap().namespaces;
    assert_eq!(namespaces.get("_").map(String::as_str), Some("http://www.nist.gov/xsdNS"));
}

#[test]
fn cor_10_the_sets_about_datatypes_become_definitions_and_literals() {
    for (file, [conforming, broken, refused, valid, invalid, not_run]) in DATATYPE_SETS {
        let Some(cases) = cases_of_set(file) else { return };
        let expected = Counts {
            conforming,
            broken,
            refused,
            valid,
            invalid,
            not_run,
        };
        assert_eq!(counts(&cases), expected, "{file}");
    }
}

/// Writes documents into a directory of their own and gives the group that they make up.
fn group(name: &str, schema: &str, instances: &[&str]) -> TestSet {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("xsdtests").join(name);
    fs::create_dir_all(directory.join("setMeta")).unwrap();
    let schema = format!(r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">{schema}</xs:schema>"#);
    fs::write(directory.join("schema.xsd"), schema).unwrap();
    let link = |file: &str| format!(r#"xlink:href="../{file}""#);
    let mut tests = format!(
        r#"<schemaTest name="s"><schemaDocument {}/><expected validity="valid"/></schemaTest>"#,
        link("schema.xsd")
    );
    for (at, instance) in instances.iter().enumerate() {
        let file = format!("{at}.xml");
        fs::write(directory.join(&file), instance).unwrap();
        write!(
            tests,
            r#"<instanceTest name="{at}"><instanceDocument {}/><expected validity="invalid"/></instanceTest>"#,
            link(&file)
        )
        .unwrap();
    }
    let root = r#"xmlns="http://www.w3.org/XML/2004/xml-schema-test-suite/" xmlns:xlink="http://www.w3.org/1999/xlink""#;
    fs::write(
        directory.join("setMeta/a.testSet"),
        format!(r#"<testSet {root}><testGroup name="g">{tests}</testGroup></testSet>"#),
    )
    .unwrap();
    assert_eq!(files(&directory).unwrap(), ["setMeta/a.testSet"]);
    TestSet::read(&directory, "setMeta/a.testSet").unwrap()
}

#[test]
fn a_schema_that_contains_itself_is_read_and_its_instances_too() {
    let schema = r#"
        <xs:element name="a"><xs:complexType><xs:sequence>
            <xs:element ref="a" minOccurs="0"/><xs:element ref="b" minOccurs="0"/>
        </xs:sequence><xs:attribute name="n" type="xs:int"/></xs:complexType></xs:element>
        <xs:element name="b" type="tree"/>
        <xs:complexType name="tree"><xs:sequence><xs:element name="b" type="tree"/><xs:element ref="a"/></xs:sequence></xs:complexType>
        <xs:element name="c" substitutionGroup="d"/><xs:element name="d" substitutionGroup="c"/>"#;
    let cases = cases(&group("circle", schema, &[r#"<a n="1"><a n="2"/><b><b><a n="x"/></b></b></a>"#, "<c>1</c>"]));
    assert!(
        matches!(&cases[0].content, Content::Definitions { definitions, .. } if definitions.is_empty()),
        "{cases:?}"
    );
    let Content::Values { texts, .. } = &cases[1].content else {
        panic!("{cases:?}");
    };
    assert_eq!(texts.iter().map(|text| text.text.as_str()).collect::<Vec<_>>(), ["1", "2", "x"]);
    assert!(
        matches!(&cases[2].content, Content::NotRun(reason) if reason == "a declaration stands for itself"),
        "{cases:?}"
    );
}

#[test]
fn an_element_takes_its_type_from_the_instance_or_from_the_one_that_it_stands_for() {
    let schema = r#"
        <xs:element name="root"><xs:complexType><xs:sequence><xs:element ref="head" maxOccurs="9"/></xs:sequence></xs:complexType></xs:element>
        <xs:element name="head" type="either"/>
        <xs:element name="same" substitutionGroup="head"/>
        <xs:element name="other" type="xs:date" substitutionGroup="same"/>
        <xs:element name="apart" type="xs:date"/>
        <xs:simpleType name="either"><xs:union memberTypes="xs:date xs:int"/></xs:simpleType>"#;
    let declared = r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xs="http://www.w3.org/2001/XMLSchema""#;
    let instances = [
        format!(r#"<root {declared}><head xsi:type="xs:int">1</head><same>2</same><other>3</other></root>"#),
        format!(r#"<unknown {declared} xsi:type="either">4</unknown>"#),
        "<root><apart>5</apart></root>".to_owned(),
        format!(r#"<root {declared}><head xsi:type="xs:number">6</head></root>"#),
    ];
    let instances: Vec<_> = instances.iter().map(String::as_str).collect();
    let cases = cases(&group("types", schema, &instances));
    let shown = cases[1..].iter().map(|case| match &case.content {
        Content::Values { texts, .. } => texts.iter().map(|text| format!("{} {}", text.definition, text.text)).collect::<Vec<_>>(),
        Content::NotRun(reason) => vec![reason.clone()],
        Content::Definitions { .. } | Content::Refused(_) => Vec::new(),
    });
    let either = "union of (date, int)";
    assert_eq!(
        shown.collect::<Vec<_>>(),
        [
            vec!["int 1".to_owned(), format!("{either} 2"), "date 3".to_owned()],
            vec![format!("{either} 4")],
            vec!["the element apart is not declared".to_owned()],
            vec!["xsi:type names xs:number".to_owned()],
        ]
    );
}

#[test]
fn a_schema_gives_its_fixed_and_default_values_and_what_names_refer_to() {
    let schema = r###"
        <xs:notation name="gif" public="image/gif"/>
        <xs:element name="a" type="xs:int" fixed="x"/>
        <xs:element name="b" type="text" default="y"/>
        <xs:complexType name="text"><xs:simpleContent><xs:extension base="xs:date"><xs:attribute ref="c" fixed="z"/></xs:extension></xs:simpleContent></xs:complexType>
        <xs:attribute name="c" type="xs:time"/>
        <xs:simpleType name="s"><xs:restriction base="xs:int">
            <xs:enumeration value="1"/>
            <xs:assertion test="$value = p" xmlns:p="urn:p" xmlns="urn:d" xpathDefaultNamespace="##defaultNamespace"/>
            <xs:assertion test="p" xpathDefaultNamespace=" urn:x "/>
            <xs:assertion test="p" xpathDefaultNamespace="##targetNamespace"/>
        </xs:restriction></xs:simpleType>
        <xs:simpleType name="t"><xs:restriction><xs:simpleType><xs:list itemType="xs:QName"/></xs:simpleType>
            <xs:enumeration value="p:a" xmlns:p="urn:p"/>
        </xs:restriction></xs:simpleType>"###;
    let Content::Definitions {
        definitions,
        constraints,
        notations,
    } = content("values", schema)
    else {
        panic!()
    };
    let mut values: Vec<_> = constraints.iter().map(|text| format!("{} {}", text.definition, text.text)).collect();
    values.sort();
    values.dedup();
    assert_eq!(values, ["date y", "int x", "time z"]);
    // A schema document declares no unparsed entities, so nothing says which ones there are.
    assert!(constraints.iter().all(|constraint| constraint.entities.is_none()));
    assert_eq!(notations.iter().map(ToString::to_string).collect::<Vec<_>>(), ["gif"]);
    let mut scopes = Vec::new();
    for definition in &definitions {
        if let Definition::Restriction { facets, .. } = definition {
            scopes.extend(facets.iter().map(|facet| facet.scope.as_ref()));
        }
    }
    let shown = scopes
        .into_iter()
        .map(|scope| scope.map(|scope| (scope.namespaces.get("p").map(String::as_str), scope.xpath_default_namespace.as_deref())));
    assert_eq!(
        shown.collect::<Vec<_>>(),
        [
            None,
            Some((Some("urn:p"), Some("urn:d"))),
            Some((None, Some("urn:x"))),
            Some((None, None)),
            Some((Some("urn:p"), None))
        ]
    );
}

/// What the reader makes of a schema.
fn content(name: &str, schema: &str) -> Content {
    cases(&group(name, schema, &[])).pop().unwrap().content
}

#[test]
fn a_schema_gives_its_definitions_and_an_instance_its_texts() {
    let schema = r#"
        <xs:simpleType name="small"><xs:restriction base="xs:int"><xs:maxInclusive value="9" fixed="true"/></xs:restriction></xs:simpleType>
        <xs:simpleType name="many"><xs:list itemType="small"/></xs:simpleType>
        <xs:notation name="gif" public="image/gif"/>
        <xs:element name="root"><xs:complexType><xs:sequence>
            <xs:element name="one" type="small" fixed="1"/>
            <xs:element name="either"><xs:simpleType><xs:union memberTypes="many xs:QName"/></xs:simpleType></xs:element>
        </xs:sequence><xs:attribute name="when" type="xs:date" use="required"/></xs:complexType></xs:element>"#;
    let instances = [
        r#"<!DOCTYPE root [<!ENTITY e SYSTEM "e.gif" NDATA gif>]><root when=" 2000-01-01"><one/><either xmlns:p="urn:p">p:a</either></root>"#,
        "<root><one>1</one></root>",
        r#"<root when="2000-01-01"><two/></root>"#,
    ];
    let mut cases = cases(&group("texts", schema, &instances)).into_iter().map(|case| case.content);

    let Some(Content::Definitions { definitions, .. }) = cases.next() else {
        panic!()
    };
    let shown: Vec<_> = definitions.iter().map(ToString::to_string).collect();
    let small = r#"int[maxInclusive "9"]"#;
    assert_eq!(
        shown,
        [format!("list of {small}"), small.to_owned(), format!("union of (list of {small}, QName)")]
    );

    let Some(Content::Values { texts, notations }) = cases.next() else { panic!() };
    let shown: Vec<_> = texts
        .iter()
        .map(|text| (text.definition.to_string(), text.text.as_str(), text.fixed.as_deref()))
        .collect();
    let either = format!("union of (list of {small}, QName)");
    assert_eq!(
        shown,
        [
            ("date".to_owned(), " 2000-01-01", None),
            (small.to_owned(), "1", Some("1")),
            (either, "p:a", None)
        ]
    );
    assert_eq!(texts[2].namespaces.get("p").map(String::as_str), Some("urn:p"));
    assert_eq!(texts[0].entities.as_deref().unwrap(), ["e"]);
    assert_eq!(notations.iter().map(ToString::to_string).collect::<Vec<_>>(), ["gif"]);

    assert!(matches!(cases.next(), Some(Content::NotRun(reason)) if reason == "the attribute when is missing"));
    assert!(matches!(cases.next(), Some(Content::NotRun(reason)) if reason == "the element two is not declared"));
}

#[test]
fn a_schema_document_that_breaks_a_rule_on_its_form_is_refused() {
    let faults = [
        r#"<xs:simpleType name="a"><xs:union/></xs:simpleType>"#,
        r#"<xs:simpleType name="a"><xs:list/></xs:simpleType>"#,
        r#"<xs:simpleType name="a"><xs:restriction/></xs:simpleType>"#,
        r#"<xs:simpleType name="a"><xs:restriction base="xs:int"><xs:length/></xs:restriction></xs:simpleType>"#,
        r#"<xs:simpleType name="a"><xs:restriction base="xs:int"><xs:size value="1"/></xs:restriction></xs:simpleType>"#,
        r#"<xs:simpleType name="a"><xs:restriction base="xs:int"><xs:length value="1"/><xs:length value="1"/></xs:restriction></xs:simpleType>"#,
        r#"<xs:simpleType name="a"><xs:restriction base="xs:number"/></xs:simpleType>"#,
        r#"<xs:simpleType name="a"><xs:restriction base="b"/></xs:simpleType>"#,
        r#"<xs:simpleType name="a"><xs:list itemType="a"/></xs:simpleType>"#,
        r#"<xs:simpleType name="a" final="list"><xs:restriction base="xs:int"/></xs:simpleType><xs:simpleType name="b"><xs:list itemType="a"/></xs:simpleType>"#,
        r#"<xs:simpleType><xs:restriction base="xs:int"/></xs:simpleType>"#,
        r#"<xs:element name="a" type="xs:int"><xs:simpleType><xs:restriction base="xs:int"/></xs:simpleType></xs:element>"#,
        r#"<xs:element name="a" type="xs:int" fixed="1" default="1"/>"#,
        r#"<xs:element name="a" type="xs:NOTATION"/>"#,
        r#"<xs:complexType name="a"><xs:sequence><xs:element name="b" abstract="false"/></xs:sequence></xs:complexType>"#,
        r#"<xs:complexType name="a"><xs:simpleContent><xs:restriction base="xs:int"/></xs:simpleContent></xs:complexType>"#,
        r#"<xs:simpleType name="a" final="extension"><xs:restriction base="xs:int"/></xs:simpleType><xs:complexType name="b"><xs:simpleContent><xs:extension base="a"/></xs:simpleContent></xs:complexType>"#,
    ];
    for (at, fault) in faults.iter().enumerate() {
        assert!(matches!(content(&format!("fault-{at}"), fault), Content::Refused(_)), "{fault}");
    }
    let redefined = content("redefined", r#"<xs:redefine schemaLocation="a.xsd"/>"#);
    assert!(matches!(redefined, Content::NotRun(_)), "{redefined:?}");
}

#[test]
fn an_instance_names_a_schema_that_its_group_leaves_out() {
    let Some(suite) = suite("xsdtests") else { return };
    let set = TestSet::read(&suite, "msMeta/SimpleType_w3c.xml").unwrap();
    let groups: Vec<_> = set.groups.into_iter().filter(|group| group.name == "stZ058").collect();
    assert_eq!(groups[0].schema, [] as [PathBuf; 0]);
    let content = cases(&TestSet { groups }).pop().unwrap().content;
    assert!(matches!(&content, Content::Values { texts, .. } if !texts.is_empty()), "{content:?}");
}

#[test]
fn the_versions_of_a_test_decide_what_is_expected() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("xsdtests/versions");
    fs::create_dir_all(&directory).unwrap();
    let test = |attributes: &str, expected: &str| {
        format!(r#"<testGroup name="g" {attributes}><instanceTest name="t"><instanceDocument xlink:href="a"/>{expected}</instanceTest></testGroup>"#)
    };
    let both = r#"<expected validity="valid" version="1.0"/><expected validity="invalid" version="1.1"/>"#;
    let groups = [
        (test("", r#"<expected validity="valid"/>"#), Expected::Valid),
        (test("", both), Expected::Invalid),
        (test("", r#"<expected validity="valid" version="1.1 Unicode_4.0.0"/>"#), Expected::OtherVersion),
        (test("", r#"<expected validity="indeterminate"/>"#), Expected::Open),
        (test(r#"version="1.0""#, both), Expected::OtherVersion),
        (test(r#"version="1.0 1.1""#, both), Expected::Invalid),
    ];
    let written: String = groups.iter().map(|(group, _)| group.as_str()).collect();
    fs::write(
        directory.join("a.testSet"),
        format!(r#"<testSet xmlns:xlink="http://www.w3.org/1999/xlink">{written}</testSet>"#),
    )
    .unwrap();
    let set = TestSet::read(&directory, "a.testSet").unwrap();
    let found: Vec<_> = set.groups.iter().map(|group| group.tests[0].expected).collect();
    assert_eq!(found, groups.map(|(_, expected)| expected));
}
