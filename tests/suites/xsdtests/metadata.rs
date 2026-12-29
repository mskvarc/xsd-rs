//! The metadata of the W3C XML Schema test suite.

use roxmltree::{Document, Node};
use std::{
    fs,
    io,
    path::{Path, PathBuf},
};

/// The version tokens of this processor: XSD 1.1 over XML 1.0 (Fifth Edition), with a version of Unicode after 4.0.
const SUPPORTED: [&str; 3] = ["1.1", "XML-1.0-5e", "Unicode_6.0.0"];

/// The namespace of the attributes that point to other files.
pub(crate) const LINK: &str = "http://www.w3.org/1999/xlink";

/// A file of tests from one contributor.
#[derive(Debug)]
pub(crate) struct TestSet {
    /// The groups in the order of the file.
    pub(crate) groups: Vec<TestGroup>,
}

/// Tests that share a schema.
#[derive(Debug)]
pub(crate) struct TestGroup {
    /// The name of the group, which is unique in its set.
    pub(crate) name: String,
    /// The tests, the one of the schema first.
    pub(crate) tests: Vec<Test>,
    /// The schema documents that make up the schema.
    pub(crate) schema: Vec<PathBuf>,
}

/// One test.
#[derive(Debug)]
pub(crate) struct Test {
    /// The name of the test.
    pub(crate) name: String,
    /// The instance document, or `None` for a test of the schema itself.
    pub(crate) instance: Option<PathBuf>,
    /// The result that the suite expects of this processor.
    pub(crate) expected: Expected,
}

/// What the suite says about a test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Expected {
    /// The schema conforms, or the instance is valid.
    Valid,
    /// The schema does not conform, or the instance is not valid.
    Invalid,
    /// The suite takes no side, because the specification is unclear.
    Open,
    /// The test is for other versions alone.
    OtherVersion,
}

/// The files with the metadata of all sets, as paths in the suite.
///
/// 96 files of the suite have the root `testSet`, with 45,880 tests. Two of them are left out. `msMeta/.#Regex_w3c.xml.1.22` is
/// an old copy of a file beside it with 4,022 tests, and `common/introspection.testSet` has 92 tests of the metadata itself.
/// The 94 others have 41,766 tests.
///
/// The index `suite.xml` gives other numbers. It names 93 sets with 41,735 tests, which are the 94 with the tests of the
/// metadata and without `ibmMeta/precisionDecimal.testSet` and `saxonMeta/PDecimal.testSet`. `extra-suite.xml` alone names these
/// two, which have 52 and 71 tests of a datatype that a processor may leave out.
pub(crate) fn files(suite: &Path) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(suite)? {
        let contributor = entry?.file_name().to_string_lossy().into_owned();
        if !contributor.ends_with("Meta") {
            continue;
        }
        for file in fs::read_dir(suite.join(&contributor))? {
            let name = file?.file_name().to_string_lossy().into_owned();
            if name.ends_with(".testSet") || (contributor == "msMeta" && name.ends_with("_w3c.xml")) {
                files.push(format!("{contributor}/{name}"));
            }
        }
    }
    files.sort();
    Ok(files)
}

/// The child elements with a name. The metadata has one namespace.
fn children<'a, 'input>(node: Node<'a, 'input>, name: &'static str) -> impl Iterator<Item = Node<'a, 'input>> {
    node.children().filter(move |child| child.tag_name().name() == name)
}

/// Whether tests with this list of versions are for this processor. One supported version is enough.
fn is_applicable(node: Node<'_, '_>) -> bool {
    node.attribute("version")
        .is_none_or(|versions| versions.split_whitespace().any(|version| SUPPORTED.contains(&version)))
}

impl Expected {
    /// The expectation for this processor. An expectation is for processors that support all versions in its list.
    fn read(test: Node<'_, '_>) -> Self {
        let is_for_us = |node: &Node<'_, '_>| {
            let versions = node.attribute("version").unwrap_or_default();
            versions.split_whitespace().all(|version| SUPPORTED.contains(&version))
        };
        match children(test, "expected").find(is_for_us).and_then(|node| node.attribute("validity")) {
            Some("valid") => Self::Valid,
            Some("invalid") => Self::Invalid,
            Some(_) => Self::Open,
            None => Self::OtherVersion,
        }
    }
}

impl TestSet {
    /// Reads one file, given by its path in the suite.
    pub(crate) fn read(suite: &Path, file: &str) -> Result<Self, String> {
        let path = suite.join(file);
        let text = fs::read_to_string(&path).map_err(|fault| format!("{file}: {fault}"))?;
        let document = Document::parse(&text).map_err(|fault| format!("{file}: {fault}"))?;
        let set = document.root_element();
        let directory = path.parent().unwrap_or(suite);
        let groups = children(set, "testGroup").map(|group| {
            let is_ours = is_applicable(set) && is_applicable(group);
            TestGroup::read(group, directory, is_ours).ok_or_else(|| format!("{file}: a name or a link is missing in {:?}", group.attribute("name")))
        });
        Ok(Self {
            groups: groups.collect::<Result<_, _>>()?,
        })
    }
}

impl TestGroup {
    /// Reads one group. `is_ours` says whether the set and the group are for this processor.
    fn read(group: Node<'_, '_>, directory: &Path, is_ours: bool) -> Option<Self> {
        let link = |node: Node<'_, '_>| Some(directory.join(node.attribute((LINK, "href"))?));
        let mut schema = Vec::new();
        let mut tests = Vec::new();
        for node in children(group, "schemaTest").chain(children(group, "instanceTest")) {
            let instance = if node.tag_name().name() == "schemaTest" {
                for document in children(node, "schemaDocument") {
                    schema.push(link(document)?);
                }
                None
            } else {
                Some(link(children(node, "instanceDocument").next()?)?)
            };
            tests.push(Test {
                name: node.attribute("name")?.to_owned(),
                instance,
                expected: if is_ours && is_applicable(node) {
                    Expected::read(node)
                } else {
                    Expected::OtherVersion
                },
            });
        }
        Some(Self {
            name: group.attribute("name")?.to_owned(),
            tests,
            schema,
        })
    }
}
