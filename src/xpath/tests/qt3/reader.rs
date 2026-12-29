//! Reads the W3C test suite for XPath and XQuery, the catalog and its test sets.
//!
//! This file is included by more than one crate, so it names only `std` and `roxmltree`.

use roxmltree::{Document, Node};
use std::{
    borrow::ToOwned,
    boxed::Box,
    collections::BTreeMap,
    fmt,
    format,
    fs,
    path::{Path, PathBuf},
    string::String,
    vec::Vec,
};

/// One test case with everything it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TestCase {
    /// The name of the test set.
    pub(crate) set: String,
    /// The name of the case, which is unique in its set.
    pub(crate) name: String,
    /// The expression.
    pub(crate) expression: String,
    /// The environment that the expression is evaluated in.
    pub(crate) environment: Environment,
    /// What the result has to be.
    pub(crate) expected: Assertion,
    /// The normalization form that the case is about, and whether an evaluator has to support it for the case. Which forms an
    /// evaluator supports is its own choice, so this leaves no case out.
    pub(crate) normalization: Option<(String, bool)>,
    /// Why the case is not for an evaluator of XPath 2.0 without nodes, or `None` for a case that has to run.
    pub(crate) skipped: Option<Reason>,
}

/// The parts of the static context that a case sets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Environment {
    /// The namespace names by prefix, on top of the ones that every expression has.
    pub(crate) namespaces: BTreeMap<String, String>,
    /// The variables, each with the expression for its value.
    pub(crate) variables: Vec<(String, String)>,
    /// The variables that each stand for a source document.
    pub(crate) documents: Vec<String>,
    /// The base URI.
    pub(crate) base_uri: Option<String>,
    /// The default collation.
    pub(crate) collation: Option<String>,
    /// A part of the environment that an evaluator without nodes cannot use.
    needs: Option<Reason>,
}

/// Why a case does not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Reason {
    /// It is only for XQuery or for later versions of XPath.
    OtherLanguage,
    /// It has a source document.
    SourceDocument,
    /// It imports a schema.
    Schema,
    /// It reads a collection.
    Collection,
    /// It imports a module of XQuery.
    Module,
    /// It needs a feature that a processor may leave out.
    OptionalFeature,
    /// It is only correct for XSD 1.0.
    Xsd10,
    /// It is only correct for XML 1.1.
    Xml11,
}

/// What a case expects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Assertion {
    /// The result is the boolean `true`.
    True,
    /// The result is the boolean `false`.
    False,
    /// The result is the empty sequence.
    Empty,
    /// The result is equal to the value of an expression, by the operator `eq`.
    Equal(String),
    /// The result is deep-equal to the value of an expression.
    DeepEqual(String),
    /// The result has the items of the value of an expression, in any order.
    Permutation(String),
    /// The string values of the items, joined by single spaces, are the text.
    StringValue {
        /// The text.
        text: String,
        /// Whether whitespace is normalized in both before they are compared.
        is_normalized: bool,
    },
    /// The result has a sequence type.
    Type(String),
    /// The result has a number of items.
    Count(usize),
    /// An expression over the variable `result` is true.
    Holds(String),
    /// The evaluation ends with an error of this code. `*` stands for any code.
    Error(String),
    /// Every one of several assertions holds.
    All(Vec<Self>),
    /// At least one of several assertions holds.
    Any(Vec<Self>),
    /// The assertion does not hold.
    Not(Box<Self>),
    /// An assertion about nodes or about serialized text, by the name of its element.
    OfNodes(String),
}

impl fmt::Display for Reason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::OtherLanguage => "for another language than XPath 2.0",
            Self::SourceDocument => "has a source document",
            Self::Schema => "needs a schema",
            Self::Collection => "needs a collection",
            Self::Module => "needs a module",
            Self::OptionalFeature => "needs an optional feature",
            Self::Xsd10 => "right for XSD 1.0 alone",
            Self::Xml11 => "right for XML 1.1 alone",
        })
    }
}

/// The child elements with a name, in the namespace of the catalog, which every element of these files has.
fn children<'a, 'input>(node: Node<'a, 'input>, name: &'static str) -> impl Iterator<Item = Node<'a, 'input>> {
    node.children().filter(move |child| child.tag_name().name() == name)
}

/// The text of an element, across comments and character data.
fn text_of(node: Node<'_, '_>) -> String {
    node.descendants().filter(Node::is_text).filter_map(|text| text.text()).collect()
}

/// An attribute as an owned text.
fn attribute(node: Node<'_, '_>, name: &str) -> Option<String> {
    node.attribute(name).map(str::to_owned)
}

/// Parses a file and calls `read` with the document.
fn with_document<T>(path: &Path, read: impl FnOnce(&Document<'_>) -> Result<T, String>) -> Result<T, String> {
    let fault = |fault: &dyn fmt::Display| format!("{}: {fault}", path.display());
    let text = fs::read_to_string(path).map_err(|error| fault(&error))?;
    let document = Document::parse(&text).map_err(|error| fault(&error))?;
    read(&document)
}

/// Every test case of the suite, the ones that do not run included.
pub(crate) fn read(suite: &Path) -> Result<Vec<TestCase>, String> {
    let (shared, files) = with_document(&suite.join("catalog.xml"), |document| {
        let root = document.root_element();
        let files: Option<Vec<_>> = children(root, "test-set").map(|set| Some(suite.join(set.attribute("file")?))).collect();
        Ok((environments(root), files.ok_or("a test set has no file")?))
    })?;
    let mut cases = Vec::new();
    for file in files {
        cases.extend(read_set(&file, &shared)?);
    }
    Ok(cases)
}

/// The named environments that are declared below an element.
fn environments(node: Node<'_, '_>) -> BTreeMap<String, Environment> {
    let named = children(node, "environment").filter_map(|environment| Some((attribute(environment, "name")?, Environment::read(environment))));
    named.collect()
}

/// The cases of one test set. `shared` holds the environments of the catalog.
fn read_set(file: &Path, shared: &BTreeMap<String, Environment>) -> Result<Vec<TestCase>, String> {
    with_document(file, |document| {
        let root = document.root_element();
        let set = attribute(root, "name").ok_or("a test set has no name")?;
        let own = environments(root);
        let common: Vec<_> = children(root, "dependency").collect();
        let cases = children(root, "test-case").map(|case| {
            let name = attribute(case, "name").ok_or_else(|| format!("a case of {set} has no name"))?;
            let missing = |part: &str| format!("{set}, {name}: no {part}");
            let test = children(case, "test").next().ok_or_else(|| missing("test"))?;
            let expression = match test.attribute("file") {
                Some(name) => fs::read_to_string(sibling(file, name)).map_err(|fault| format!("{name}: {fault}"))?,
                None => text_of(test),
            };
            let environment = match children(case, "environment").next() {
                None => Environment::default(),
                Some(environment) => match environment.attribute("ref") {
                    None => Environment::read(environment),
                    Some(name) => own.get(name).or_else(|| shared.get(name)).cloned().ok_or_else(|| missing(name))?,
                },
            };
            let result = children(case, "result").next().ok_or_else(|| missing("result"))?;
            let expected = result
                .first_element_child()
                .and_then(Assertion::read)
                .ok_or_else(|| missing("known assertion"))?;
            let dependencies: Vec<_> = common.iter().copied().chain(children(case, "dependency")).collect();
            let form = dependencies.iter().find(|node| node.attribute("type") == Some("unicode-normalization-form"));
            let module = children(case, "module").next().map(|_| Reason::Module);
            Ok(TestCase {
                normalization: form.and_then(|node| Some((attribute(*node, "value")?, node.attribute("satisfied") != Some("false")))),
                skipped: unmet(dependencies.into_iter()).or(environment.needs).or(module),
                set: set.clone(),
                name,
                expression,
                environment,
                expected,
            })
        });
        cases.collect()
    })
}

/// A file beside another one.
fn sibling(file: &Path, name: &str) -> PathBuf {
    file.parent().unwrap_or(file).join(name)
}

/// The first dependency that an evaluator of XPath 2.0 does not meet. Every dependency has to be met, those of the set too.
fn unmet<'a, 'input: 'a>(dependencies: impl Iterator<Item = Node<'a, 'input>>) -> Option<Reason> {
    let reasons = dependencies.filter_map(|dependency| {
        let value = dependency.attribute("value").unwrap_or_default();
        let (is_met, reason) = match dependency.attribute("type")? {
            "spec" => (
                value.split_whitespace().any(|version| ["XP20", "XP20+"].contains(&version)),
                Reason::OtherLanguage,
            ),
            "feature" => (false, Reason::OptionalFeature),
            "xsd-version" => (value != "1.0", Reason::Xsd10),
            "xml-version" => (value != "1.1", Reason::Xml11),
            // `TestCase::normalization` holds the normalization forms. The languages, the calendars and the versions of
            // Unicode are left to the assertions.
            _other => return None,
        };
        let is_wanted = dependency.attribute("satisfied") != Some("false");
        (is_met != is_wanted).then_some(reason)
    });
    reasons.min()
}

impl Environment {
    /// Reads an environment, whose parts can come in any order.
    fn read(node: Node<'_, '_>) -> Self {
        let mut environment = Self::default();
        for part in node.children().filter(Node::is_element) {
            let needs = match part.tag_name().name() {
                "source" => {
                    let variable = part.attribute("role").and_then(|role| role.strip_prefix('$'));
                    environment.documents.extend(variable.map(str::to_owned));
                    Some(Reason::SourceDocument)
                }
                "schema" => Some(Reason::Schema),
                "collection" => Some(Reason::Collection),
                "namespace" => {
                    let binding = attribute(part, "prefix").zip(attribute(part, "uri"));
                    environment.namespaces.extend(binding);
                    None
                }
                "param" => {
                    let variable = attribute(part, "name").zip(attribute(part, "select"));
                    environment.variables.extend(variable);
                    None
                }
                "static-base-uri" => {
                    environment.base_uri = attribute(part, "uri");
                    None
                }
                "collation" => {
                    let is_default = part.attribute("default") == Some("true");
                    environment.collation = attribute(part, "uri").filter(|_| is_default).or(environment.collation);
                    None
                }
                // The formats of decimals, the resources and the libraries belong to later versions of XPath.
                _other => None,
            };
            environment.needs = environment.needs.or(needs);
        }
        environment
    }
}

impl Assertion {
    /// Reads the element of an assertion. `None` for an element that the suite does not define.
    fn read(node: Node<'_, '_>) -> Option<Self> {
        let text = || text_of(node);
        let parts = || node.children().filter(Node::is_element).map(Self::read).collect::<Option<Vec<_>>>();
        Some(match node.tag_name().name() {
            "assert-true" => Self::True,
            "assert-false" => Self::False,
            "assert-empty" => Self::Empty,
            "assert-eq" => Self::Equal(text()),
            "assert-deep-eq" => Self::DeepEqual(text()),
            "assert-permutation" => Self::Permutation(text()),
            "assert-string-value" => Self::StringValue {
                text: text(),
                is_normalized: node.attribute("normalize-space") == Some("true"),
            },
            "assert-type" => Self::Type(text()),
            "assert-count" => Self::Count(text().trim().parse().ok()?),
            "assert" => Self::Holds(text()),
            "error" => Self::Error(attribute(node, "code")?),
            "all-of" => Self::All(parts()?),
            "any-of" => Self::Any(parts()?),
            "not" => Self::Not(Box::new(parts()?.pop()?)),
            name @ ("assert-xml" | "assert-serialization" | "assert-serialization-error" | "serialization-matches") => Self::OfNodes(name.to_owned()),
            _other => return None,
        })
    }
}
