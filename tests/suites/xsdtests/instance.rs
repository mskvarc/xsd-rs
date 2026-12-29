//! Reads the texts of an instance document that have a simple type.

use super::{
    document::namespaces,
    schema::{Complex, Content, Declaration, Schema, XS, is_built_in},
};
use crate::definition::Definition;
use roxmltree::{Document, Node};
use std::collections::BTreeMap;

/// The namespace of `xsi:type` and of the hints to a schema.
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// An element that the schema does not declare. It can be read when it names its type itself.
static UNDECLARED: Declaration = Declaration {
    content: Content::Any,
    fixed: None,
    default: None,
    is_required: false,
    heads: Vec::new(),
    is_abstract: false,
};

/// The content of an element or an attribute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TypedText {
    /// The simple type that the schema gives it.
    pub(crate) definition: Definition,
    /// The text as the document has it, before any whitespace processing.
    pub(crate) text: String,
    /// The value that the schema fixes, which the text must be another literal for.
    pub(crate) fixed: Option<String>,
    /// The namespace names in scope by prefix, with an empty prefix for the default namespace.
    pub(crate) namespaces: BTreeMap<String, String>,
    /// The unparsed entities that the document declares. It is absent for a value in a schema, which says nothing about them.
    pub(crate) entities: Option<Vec<String>>,
}

/// The names of the unparsed entities in a document type declaration.
fn unparsed_entities(document: &Document<'_>) -> Vec<String> {
    let declarations = document.input_text().split("<!ENTITY").skip(1).filter_map(|rest| rest.split_once('>'));
    let unparsed = declarations.filter(|(declaration, _)| declaration.split_whitespace().any(|word| word == "NDATA"));
    unparsed
        .filter_map(|(declaration, _)| Some(declaration.split_whitespace().next()?.to_owned()))
        .collect()
}

/// The schema documents that an instance names for itself, as paths beside it.
pub(crate) fn schema_locations(document: &Document<'_>) -> Vec<String> {
    let root = document.root_element();
    let without_namespace = root.attribute((XSI, "noNamespaceSchemaLocation"));
    // The other attribute has a namespace name before each location.
    let others = root
        .attribute((XSI, "schemaLocation"))
        .unwrap_or_default()
        .split_whitespace()
        .skip(1)
        .step_by(2);
    without_namespace.map(str::trim).into_iter().chain(others).map(str::to_owned).collect()
}

/// Every typed text of a document, or the reason why the schema does not say what the types are.
pub(crate) fn read(document: &Document<'_>, schema: &Schema) -> Result<Vec<TypedText>, String> {
    let root = document.root_element();
    let name = root.tag_name().name();
    let undeclared = root.attribute((XSI, "type")).map(|_| &UNDECLARED);
    let declaration = schema.elements.get(name).or(undeclared);
    let declaration = declaration.ok_or_else(|| format!("the element {name} is not declared"))?;
    let mut reader = Reader {
        schema,
        entities: unparsed_entities(document),
        texts: Vec::new(),
    };
    reader.element(root, declaration)?;
    Ok(reader.texts)
}

/// Walks through a document beside its schema.
struct Reader<'a> {
    /// The schema.
    schema: &'a Schema,
    /// The unparsed entities.
    entities: Vec<String>,
    /// The texts that were found.
    texts: Vec<TypedText>,
}

impl Reader<'_> {
    /// Notes the text of an element or an attribute.
    fn note(&mut self, node: Node<'_, '_>, definition: &Definition, text: &str, fixed: Option<&String>) {
        self.texts.push(TypedText {
            definition: definition.clone(),
            text: text.to_owned(),
            fixed: fixed.cloned(),
            namespaces: namespaces(node),
            entities: Some(self.entities.clone()),
        });
    }

    /// The type that `xsi:type` names, a built-in datatype or one of the schema.
    fn named(&self, node: Node<'_, '_>, name: &str) -> Result<Content, String> {
        let name = name.trim();
        let (prefix, local) = name.split_once(':').map_or((None, name), |(prefix, local)| (Some(prefix), local));
        let namespace = node.lookup_namespace_uri(prefix).filter(|namespace| !namespace.is_empty());
        if namespace == Some(XS) {
            return match local {
                "anyType" => Ok(Content::Any),
                _other if is_built_in(local) => Ok(Content::Simple(Definition::BuiltIn(local.to_owned()))),
                _other => Err(format!("xsi:type names {name}")),
            };
        }
        let is_ours = self.schema.targets.contains(&namespace.map(str::to_owned));
        let content = self.schema.types.get(local).filter(|_| is_ours);
        content.cloned().ok_or_else(|| format!("xsi:type names {name}"))
    }

    /// Reads an element. `xsi:type` goes before the declaration.
    fn element(&mut self, node: Node<'_, '_>, declaration: &Declaration) -> Result<(), String> {
        if node.attribute((XSI, "nil")).is_some() {
            return Err("an element is nil".to_owned());
        }
        if declaration.is_abstract {
            return Err(format!("the element {} is abstract", node.tag_name().name()));
        }
        let content = match node.attribute((XSI, "type")) {
            Some(name) => self.named(node, name)?,
            None => self.schema.resolved(&declaration.content)?.clone(),
        };
        match content {
            Content::Simple(definition) => {
                if node.children().any(|child| child.is_element()) {
                    return Err(format!("{} has a simple type and child elements", node.tag_name().name()));
                }
                self.attributes(node, &Complex::default())?;
                self.text(node, &definition, declaration);
                Ok(())
            }
            Content::Complex(complex) => self.complex(node, &complex, declaration),
            Content::Any | Content::Type(_) | Content::Element(_) => Err(format!("{} can hold anything", node.tag_name().name())),
        }
    }

    /// Reads the text of an element with simple content.
    fn text(&mut self, node: Node<'_, '_>, definition: &Definition, declaration: &Declaration) {
        let text: String = node.children().filter(Node::is_text).filter_map(|text| text.text()).collect();
        let default = declaration.default.as_ref().or(declaration.fixed.as_ref()).filter(|_| text.is_empty());
        self.note(node, definition, default.unwrap_or(&text), declaration.fixed.as_ref());
    }

    /// Reads an element with a complex type.
    fn complex(&mut self, node: Node<'_, '_>, complex: &Complex, declaration: &Declaration) -> Result<(), String> {
        self.attributes(node, complex)?;
        if let Some(definition) = &complex.text {
            self.text(node, definition, declaration);
        }
        for child in node.children().filter(Node::is_element) {
            let name = child.tag_name().name();
            let is_global = complex.takes_any_element || self.schema.is_substitute(name, &complex.elements);
            let global = self.schema.elements.get(name).filter(|_| is_global);
            let has_type = complex.takes_any_element && child.attribute((XSI, "type")).is_some();
            let undeclared = has_type.then_some(&UNDECLARED);
            let declaration = complex.elements.get(name).or(global).or(undeclared);
            self.element(child, declaration.ok_or_else(|| format!("the element {name} is not declared"))?)?;
        }
        Ok(())
    }

    /// Reads the attributes of an element. Those of the namespace for instances are for the validator.
    fn attributes(&mut self, node: Node<'_, '_>, complex: &Complex) -> Result<(), String> {
        for attribute in node.attributes().filter(|attribute| attribute.namespace() != Some(XSI)) {
            let global = self.schema.attributes.get(attribute.name()).filter(|_| complex.takes_any_attribute);
            let declaration = complex.attributes.get(attribute.name()).or(global);
            let declaration = declaration.ok_or_else(|| format!("the attribute {} is not declared", attribute.name()))?;
            if let Content::Simple(definition) = &declaration.content {
                self.note(node, definition, attribute.value(), declaration.fixed.as_ref());
            }
        }
        let missing = complex
            .attributes
            .iter()
            .find(|(name, declaration)| declaration.is_required && node.attribute(name.as_str()).is_none());
        missing.map_or(Ok(()), |(name, _)| Err(format!("the attribute {name} is missing")))
    }
}
