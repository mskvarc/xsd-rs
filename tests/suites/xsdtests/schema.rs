//! Reads a schema document as far as it carries simple types.
//!
//! Simple types become definitions. Complex types are kept as the attributes and the child elements that they declare, since
//! many schemas of the suite put the simple type of interest inside one. The order and the number of child elements are not
//! kept, because no test about a datatype depends on them. The names of types and of global elements are kept as names where
//! something refers to them, so a schema that contains itself is read once and not without end.
//!
//! The reader applies the rules on the form of a simple type in XSD 1.1 Part 1 section 3.16.2 and 3.16.3, which a builder of
//! definitions cannot see: a `union` without members, a `restriction` with two bases, or a facet without a value.

mod complex_type;
mod simple_type;

use super::{document::namespaces, instance::TypedText};
use crate::definition::{Definition, ExpandedName};
use roxmltree::{Document, NS_XML_URI, Node};
pub(crate) use simple_type::is_built_in;
use std::collections::{BTreeMap, BTreeSet};

/// The namespace of schema documents and of the built-in datatypes.
pub(crate) const XS: &str = "http://www.w3.org/2001/XMLSchema";

/// The namespace of the attributes that leave a part of a schema document out for some processors.
const VERSIONING: &str = "http://www.w3.org/2007/XMLSchema-versioning";

/// The characters that can start an `NCName` of XML 1.0 (Fifth Edition), as ranges.
const NAME_STARTS: [(char, char); 15] = [
    ('A', 'Z'),
    ('_', '_'),
    ('a', 'z'),
    ('\u{C0}', '\u{D6}'),
    ('\u{D8}', '\u{F6}'),
    ('\u{F8}', '\u{2FF}'),
    ('\u{370}', '\u{37D}'),
    ('\u{37F}', '\u{1FFF}'),
    ('\u{200C}', '\u{200D}'),
    ('\u{2070}', '\u{218F}'),
    ('\u{2C00}', '\u{2FEF}'),
    ('\u{3001}', '\u{D7FF}'),
    ('\u{F900}', '\u{FDCF}'),
    ('\u{FDF0}', '\u{FFFD}'),
    ('\u{10000}', '\u{EFFFF}'),
];

/// The characters that an `NCName` can have besides, behind its first one.
const NAME_PARTS: [(char, char); 5] = [('-', '.'), ('0', '9'), ('\u{B7}', '\u{B7}'), ('\u{300}', '\u{36F}'), ('\u{203F}', '\u{2040}')];

/// Why a schema has no definitions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    /// The document breaks a rule on its form, so the schema does not conform.
    Form(String),
    /// The document uses more than this reader reads.
    Unsupported(String),
}

/// The simple types of a schema, and where they are used.
#[derive(Debug, Default)]
pub(crate) struct Schema {
    /// Every simple type in the order of the document, the ones without a name included.
    pub(crate) definitions: Vec<Definition>,
    /// The fixed and the default values, each with the simple type that it has to be valid for.
    pub(crate) constraints: Vec<TypedText>,
    /// The global elements by local name.
    pub(crate) elements: BTreeMap<String, Declaration>,
    /// The global attributes by local name.
    pub(crate) attributes: BTreeMap<String, Declaration>,
    /// The named types by local name.
    pub(crate) types: BTreeMap<String, Content>,
    /// The namespaces that the documents declare names in.
    pub(crate) targets: BTreeSet<Option<String>>,
    /// The names of the notations.
    pub(crate) notations: BTreeSet<ExpandedName>,
}

/// An element or an attribute.
#[derive(Clone, Debug)]
pub(crate) struct Declaration {
    /// What it can hold.
    pub(crate) content: Content,
    /// The value that it must have.
    pub(crate) fixed: Option<String>,
    /// The value that an empty element has.
    pub(crate) default: Option<String>,
    /// Whether an attribute has to be there.
    pub(crate) is_required: bool,
    /// The local names of the global elements that a global element can stand for.
    pub(crate) heads: Vec<String>,
    /// Whether only the elements that stand for an element can be in an instance.
    pub(crate) is_abstract: bool,
}

/// The type of an element or an attribute.
#[derive(Clone, Debug)]
pub(crate) enum Content {
    /// Text of a simple type.
    Simple(Definition),
    /// Attributes and child elements.
    Complex(Box<Complex>),
    /// Anything, which `anyType` allows.
    Any,
    /// The complex type with a name.
    Type(String),
    /// What the global element with a name can hold.
    Element(String),
}

/// What a complex type declares.
#[derive(Clone, Debug, Default)]
pub(crate) struct Complex {
    /// The simple type of its text, if it has simple content.
    pub(crate) text: Option<Definition>,
    /// The attributes by local name.
    pub(crate) attributes: BTreeMap<String, Declaration>,
    /// The child elements by local name.
    pub(crate) elements: BTreeMap<String, Declaration>,
    /// Whether every global element can be a child too.
    pub(crate) takes_any_element: bool,
    /// Whether every global attribute can be there too.
    pub(crate) takes_any_attribute: bool,
}

/// Reads the documents of one schema together.
struct Reader<'a, 'input> {
    /// The named simple types.
    simple: BTreeMap<&'a str, Node<'a, 'input>>,
    /// The named complex types.
    complex: BTreeMap<&'a str, Node<'a, 'input>>,
    /// The global elements.
    elements: BTreeMap<&'a str, Node<'a, 'input>>,
    /// The global attributes.
    attributes: BTreeMap<&'a str, Node<'a, 'input>>,
    /// The namespaces that the documents declare names in.
    targets: BTreeSet<Option<&'a str>>,
    /// The names of the simple types that are being read, to find one that is made from itself.
    open: Vec<&'a str>,
    /// The names of the complex types that are being read, to find one that is derived from itself.
    open_complex: Vec<&'a str>,
    /// The elements and attributes with a fixed or a default value, each with its content.
    constraints: Vec<(Content, Node<'a, 'input>)>,
}

/// A name in a namespace.
struct Name<'a> {
    /// The namespace name.
    namespace: Option<&'a str>,
    /// The local name.
    local: &'a str,
}

/// The fault of a document that breaks a rule.
fn form<T>(text: impl Into<String>) -> Result<T, Fault> {
    Err(Fault::Form(text.into()))
}

/// The fault of a document that this reader does not cover.
fn unsupported<T>(text: impl Into<String>) -> Result<T, Fault> {
    Err(Fault::Unsupported(text.into()))
}

/// The child elements of a schema element, without annotations. Another namespace is allowed only inside an annotation.
fn parts<'a, 'input>(node: Node<'a, 'input>) -> Result<Vec<Node<'a, 'input>>, Fault> {
    let mut parts = Vec::new();
    for (at, child) in node.children().filter(Node::is_element).enumerate() {
        if child.tag_name().namespace() != Some(XS) {
            return form(format!("{} stands in {}", child.tag_name().name(), node.tag_name().name()));
        }
        if child.tag_name().name() == "annotation" {
            if at > 0 && node.tag_name().name() != "schema" {
                return form("an annotation stands after another part");
            }
        } else {
            parts.push(child);
        }
    }
    if node
        .children()
        .filter(Node::is_text)
        .any(|text| !text.text().unwrap_or_default().trim().is_empty())
    {
        return form(format!("{} holds text", node.tag_name().name()));
    }
    Ok(parts)
}

/// Whether a text is an `NCName`.
fn is_name(text: &str) -> bool {
    let is_in = |ranges: &[(char, char)], character| ranges.iter().any(|(first, last)| (*first..=*last).contains(&character));
    text.starts_with(|first| is_in(&NAME_STARTS, first)) && text.chars().all(|character| is_in(&NAME_STARTS, character) || is_in(&NAME_PARTS, character))
}

/// The schema of several documents.
pub(crate) fn read(documents: &[Document<'_>]) -> Result<Schema, Fault> {
    let mut reader = Reader {
        simple: BTreeMap::new(),
        complex: BTreeMap::new(),
        elements: BTreeMap::new(),
        attributes: BTreeMap::new(),
        targets: BTreeSet::new(),
        open: Vec::new(),
        open_complex: Vec::new(),
        constraints: Vec::new(),
    };
    let mut schema = Schema::default();
    for document in documents {
        let mut ids = BTreeSet::new();
        let root = document.root_element();
        if !root.has_tag_name((XS, "schema")) {
            return unsupported("the document is no schema");
        }
        for id in root
            .descendants()
            .filter(|node| node.tag_name().namespace() == Some(XS))
            .filter_map(|node| node.attribute("id"))
        {
            if !is_name(id.trim()) || !ids.insert(id.trim()) {
                return form(format!("the id {id:?} is no name or stands twice"));
            }
        }
        let has_condition = |node: Node<'_, '_>| node.attributes().any(|attribute| attribute.namespace() == Some(VERSIONING));
        if root.descendants().any(has_condition) {
            return unsupported("a part of the document is for some processors alone");
        }
        schema.targets.insert(root.attribute("targetNamespace").map(str::to_owned));
        reader.targets.insert(root.attribute("targetNamespace"));
        for part in parts(root)? {
            reader.declare(part, root.attribute("targetNamespace"), &mut schema)?;
        }
    }
    reader.finish(&mut schema)?;
    Ok(schema)
}

/// Resolves the prefix of a name. A name without one is in the default namespace.
fn name_of<'a>(node: Node<'a, '_>, text: &'a str) -> Result<Name<'a>, Fault> {
    let text = text.trim();
    let (prefix, local) = text.split_once(':').map_or((None, text), |(prefix, local)| (Some(prefix), local));
    if !is_name(local) || !prefix.is_none_or(is_name) {
        return form(format!("{text:?} is no name"));
    }
    // This prefix is bound without a declaration.
    let namespace = node.lookup_namespace_uri(prefix).or_else(|| (prefix == Some("xml")).then_some(NS_XML_URI));
    if prefix.is_some() && namespace.is_none() {
        return form(format!("the prefix of {text} is not declared"));
    }
    Ok(Name { namespace, local })
}

impl Schema {
    /// What a content stands for, behind every name. Each step goes to another name, so more steps than names are a circle.
    pub(crate) fn resolved<'a>(&'a self, content: &'a Content) -> Result<&'a Content, String> {
        let mut content = content;
        for _ in 0..=self.types.len() + self.elements.len() {
            let (next, name) = match content {
                Content::Type(name) => (self.types.get(name), name),
                Content::Element(name) => (self.elements.get(name).map(|declaration| &declaration.content), name),
                Content::Simple(_) | Content::Complex(_) | Content::Any => return Ok(content),
            };
            content = next.ok_or_else(|| format!("{name} is not declared"))?;
        }
        Err("a declaration stands for itself".to_owned())
    }

    /// Whether a global element can stand where one of the declared elements is, through any number of others.
    pub(crate) fn is_substitute(&self, name: &str, declared: &BTreeMap<String, Declaration>) -> bool {
        let mut names = vec![name];
        let mut seen = BTreeSet::new();
        while let Some(name) = names.pop() {
            // Only a reference to a global element takes the ones that stand for it.
            if matches!(declared.get(name), Some(Declaration { content: Content::Element(head), .. }) if head == name) {
                return true;
            }
            if seen.insert(name) {
                let heads = self.elements.get(name).map(|declaration| &declaration.heads);
                names.extend(heads.into_iter().flatten().map(String::as_str));
            }
        }
        false
    }
}

impl<'a, 'input> Reader<'a, 'input> {
    /// Notes a global declaration by its name.
    fn declare(&mut self, part: Node<'a, 'input>, target: Option<&str>, schema: &mut Schema) -> Result<(), Fault> {
        let kind = part.tag_name().name();
        let table = match kind {
            "simpleType" => &mut self.simple,
            "complexType" => &mut self.complex,
            "element" => &mut self.elements,
            "attribute" => &mut self.attributes,
            "notation" => {
                let Some(name) = part.attribute("name") else {
                    return form("a notation has no name");
                };
                schema.notations.insert(ExpandedName {
                    namespace: target.map(str::to_owned),
                    local: name.trim().to_owned(),
                });
                return Ok(());
            }
            // The documents that these name are among the ones that are read together.
            "include" | "import" => return Ok(()),
            other => return unsupported(format!("the schema has the part {other}")),
        };
        match part.attribute("name").map(str::trim) {
            Some(name) if is_name(name) => {
                let other = table
                    .insert(name, part)
                    .or_else(|| self.complex.get(name).copied().filter(|_| kind == "simpleType"));
                let other_target = other.map(|other| other.parent_element().and_then(|schema| schema.attribute("targetNamespace")));
                match other_target {
                    None => Ok(()),
                    Some(other) if other == target => form(format!("{name} is declared twice")),
                    // The tables have local names, which is enough for all but a few schemas.
                    Some(_) => unsupported(format!("{name} is declared in two namespaces")),
                }
            }
            _other => form(format!("a global {kind} has no name")),
        }
    }

    /// Reads every global declaration.
    fn finish(&mut self, schema: &mut Schema) -> Result<(), Fault> {
        for name in self.simple.clone().into_keys() {
            let definition = self.named(name)?;
            schema.definitions.push(definition.clone());
            schema.types.insert(name.to_owned(), Content::Simple(definition));
        }
        for name in self.complex.clone().into_keys() {
            let content = self.named_complex(name, schema)?;
            schema.types.insert(name.to_owned(), content);
        }
        for (name, node) in self.elements.clone() {
            let declaration = self.declaration(node, schema)?;
            schema.elements.insert(name.to_owned(), declaration);
        }
        for (name, node) in self.attributes.clone() {
            let declaration = self.declaration(node, schema)?;
            schema.attributes.insert(name.to_owned(), declaration);
        }
        for (content, node) in &self.constraints {
            let content = schema.resolved(content).map_err(Fault::Form)?;
            let definition = match content {
                Content::Simple(definition) => Some(definition),
                Content::Complex(complex) => complex.text.as_ref(),
                Content::Any | Content::Type(_) | Content::Element(_) => None,
            };
            let constraint = definition.cloned().zip(node.attribute("fixed").or_else(|| node.attribute("default")));
            schema.constraints.extend(constraint.map(|(definition, text)| TypedText {
                definition,
                text: text.to_owned(),
                fixed: None,
                namespaces: namespaces(*node),
                entities: None,
            }));
        }
        Ok(())
    }
}
