//! Turns the tests of a set into definitions and typed texts with the expected result.

use super::{
    document::{self, parsed},
    instance::{self, TypedText},
    metadata::{Expected, Test, TestGroup, TestSet},
    schema::{self, Fault, Schema},
};
use crate::definition::{Definition, ExpandedName};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    thread,
};

/// The tests that expect a fault which no simple type and no text shows, each with the rule that is broken. The reader keeps
/// the simple types of a schema and not the rules on the other parts, so these would ask for a fault that is not there.
pub(crate) const OTHER_RULES: [(&str, &str); 8] = [
    (
        "simple011/simple011.xsd",
        "a complex type restricts the type of a child element to a union with fewer members",
    ),
    (
        "simple014/simple014.xsd",
        "a complex type restricts the type of a child element to a member of a union with a facet",
    ),
    (
        "simple015/simple015.xsd",
        "a complex type restricts the type of a child element to a member of a union with a facet",
    ),
    ("errA002/errA002.i", "an element stands where a wildcard does not take its namespace"),
    ("reDH7a/reDH7a.i", "an IDREF has no ID in the document"),
    (
        "simple016/simple016.n01.xml",
        "xsi:type names no member of a union, since the member has a facet",
    ),
    ("stZ051/stZ051.i", "an element does not let others stand for it"),
    ("stZ073ba/stZ073b.i", "xsi:type names no type that is derived from the declared one"),
];

/// One test in a form that needs no XML.
#[derive(Debug)]
pub(crate) struct Case {
    /// The group and the name of the test.
    pub(crate) name: String,
    /// Whether the suite expects the schema to conform, or the instance to be valid.
    pub(crate) is_valid: bool,
    /// What the test is about.
    pub(crate) content: Content,
}

/// What a test is about.
#[derive(Debug)]
pub(crate) enum Content {
    /// The simple types of a schema. The schema conforms when every one of them can be made, and every value that it fixes or
    /// gives as a default is valid.
    Definitions {
        /// The simple types.
        definitions: Vec<Definition>,
        /// The fixed and the default values.
        constraints: Vec<TypedText>,
        /// The notations of the schema.
        notations: BTreeSet<ExpandedName>,
    },
    /// The texts of an instance. It is valid when every one of them is, and has the value that its declaration fixes.
    Values {
        /// The texts.
        texts: Vec<TypedText>,
        /// The notations of the schema.
        notations: BTreeSet<ExpandedName>,
    },
    /// The schema breaks a rule on the form of a schema document, so it does not conform and no definition is needed to see it.
    Refused(String),
    /// The test is for another version, or needs more than simple types.
    NotRun(String),
}

/// Adds the text of a schema document and of those that it includes or imports.
fn collect(path: &Path, texts: &mut BTreeMap<PathBuf, String>) -> Result<(), String> {
    if texts.contains_key(path) {
        return Ok(());
    }
    let text = document::read(path)?;
    let links = {
        let document = parsed(&text)?;
        let parts = document
            .root_element()
            .children()
            .filter(|part| ["include", "import"].contains(&part.tag_name().name()));
        parts
            .filter_map(|part| Some(path.parent()?.join(part.attribute("schemaLocation")?)))
            // A location is a hint, so a document that is not there is no fault. One document can have several paths.
            .filter_map(|link| link.canonicalize().ok().filter(|link| link.is_file()))
            .collect::<Vec<_>>()
    };
    texts.insert(path.to_owned(), text);
    links.iter().try_for_each(|link| collect(link, texts))
}

/// The schema that the documents make up together.
fn schema_of<'a>(paths: impl Iterator<Item = &'a PathBuf>) -> Result<Schema, Fault> {
    let mut texts = BTreeMap::new();
    for path in paths {
        let path = path
            .canonicalize()
            .map_err(|fault| Fault::Unsupported(format!("a document is not there, {fault}")))?;
        collect(&path, &mut texts).map_err(Fault::Unsupported)?;
    }
    let documents: Result<Vec<_>, _> = texts.values().map(|text| parsed(text)).collect();
    schema::read(&documents.map_err(Fault::Unsupported)?)
}

/// The content of an instance. Some groups give no schema, or not all of it, and the instance names the documents itself. They
/// are read when the schema of the group is not enough.
fn values_of(path: &Path, group: &TestGroup, schema: &Schema) -> Result<Content, String> {
    let text = document::read(path)?;
    let document = parsed(&text)?;
    let content = |schema: &Schema| {
        let texts = instance::read(&document, schema)?;
        Ok(Content::Values {
            texts,
            notations: schema.notations.clone(),
        })
    };
    content(schema).or_else(|reason: String| {
        let locations = instance::schema_locations(&document);
        let named: Vec<_> = locations.iter().filter_map(|location| Some(path.parent()?.join(location))).collect();
        let is_new = |path: &&PathBuf| path.is_file() && !group.schema.iter().any(|own| own.file_name() == path.file_name());
        if !named.iter().any(|path| is_new(&path)) {
            return Err(reason);
        }
        let whole = schema_of(group.schema.iter().chain(named.iter().filter(is_new)));
        whole.map_or_else(
            |fault| match fault {
                Fault::Form(reason) | Fault::Unsupported(reason) => Err(format!("with the schema that the instance names, {reason}")),
            },
            |schema| content(&schema),
        )
    })
}

/// Every test of a set, in the order of the file. The groups are read by four threads.
pub(crate) fn cases(set: &TestSet) -> Vec<Case> {
    let part = set.groups.len().div_ceil(4).max(1);
    let mut parts: Vec<Vec<Case>> = Vec::new();
    parts.resize_with(set.groups.len().div_ceil(part), Vec::new);
    thread::scope(|scope| {
        for (groups, cases) in set.groups.chunks(part).zip(&mut parts) {
            scope.spawn(|| cases.extend(groups.iter().flat_map(cases_of)));
        }
    });
    parts.into_iter().flatten().collect()
}

/// Every test of a group.
fn cases_of(group: &TestGroup) -> Vec<Case> {
    let schema = schema_of(group.schema.iter());
    let name = |test: &Test| format!("{}/{}", group.name, test.name);
    let content = |test: &Test| match (&schema, test.expected, &test.instance) {
        (_, Expected::OtherVersion, _) => Content::NotRun("for another version".to_owned()),
        (_, Expected::Open, _) => Content::NotRun("without an expected result".to_owned()),
        (Err(Fault::Unsupported(reason)), Expected::Valid | Expected::Invalid, _) => Content::NotRun(reason.clone()),
        (Err(Fault::Form(reason)), Expected::Valid | Expected::Invalid, None) => Content::Refused(reason.clone()),
        (Err(Fault::Form(reason)), Expected::Valid | Expected::Invalid, Some(_)) => Content::NotRun(format!("the schema does not conform, {reason}")),
        // Without a simple type nothing about a datatype can make a schema wrong.
        (Ok(schema), Expected::Invalid, None) if schema.definitions.is_empty() && schema.constraints.is_empty() => {
            Content::NotRun("the schema has no simple type".to_owned())
        }
        (Ok(schema), Expected::Valid | Expected::Invalid, None) => Content::Definitions {
            definitions: schema.definitions.clone(),
            constraints: schema.constraints.clone(),
            notations: schema.notations.clone(),
        },
        (Ok(schema), Expected::Valid | Expected::Invalid, Some(path)) => match values_of(path, group, schema) {
            // Without a text nothing about a datatype can make an instance invalid.
            Ok(Content::Values { texts, .. }) if texts.is_empty() && test.expected == Expected::Invalid => {
                Content::NotRun("no text has a simple type".to_owned())
            }
            Ok(content) => content,
            Err(reason) => Content::NotRun(reason),
        },
    };
    let cases = group.tests.iter().map(|test| Case {
        name: name(test),
        is_valid: test.expected == Expected::Valid,
        content: OTHER_RULES
            .iter()
            .find(|(other, _)| *other == name(test))
            .map_or_else(|| content(test), |(_, rule)| Content::NotRun((*rule).to_owned())),
    });
    cases.collect()
}
