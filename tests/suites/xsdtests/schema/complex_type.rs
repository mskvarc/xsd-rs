//! Reads elements, attributes and complex types as far as they lead to a simple type.
//!
//! The rules on the form that are checked here are those of XSD 1.1 Part 1 sections 3.2.3, 3.3.3 and 3.4.2 that touch a simple
//! type or its value.

use super::{
    Complex,
    Content,
    Declaration,
    Fault,
    Reader,
    Schema,
    XS,
    form,
    name_of,
    parts,
    simple_type::{FACETS, is_open_notation},
    unsupported,
};
use crate::definition::Definition;
use roxmltree::Node;

/// Whether an element cannot be in an instance itself.
fn is_abstract(node: Node<'_, '_>) -> bool {
    node.attribute("abstract").is_some_and(|value| ["true", "1"].contains(&value.trim()))
}

impl<'a, 'input> Reader<'a, 'input> {
    /// Reads an `element` or `attribute` element.
    pub(super) fn declaration(&mut self, node: Node<'a, 'input>, schema: &mut Schema) -> Result<Declaration, Fault> {
        let mut declaration = self.declared(node, schema)?;
        let own = (node.attribute("fixed"), node.attribute("default"));
        if let (Some(_), Some(_)) = own {
            return form("a value is fixed and a default");
        }
        if own != (None, None) {
            declaration.fixed = own.0.map(str::to_owned);
            declaration.default = own.1.map(str::to_owned);
            self.constraints.push((declaration.content.clone(), node));
        }
        declaration.is_required = node.attribute("use") == Some("required");
        Ok(declaration)
    }

    /// What an `element` or `attribute` element declares, or refers to.
    fn declared(&mut self, node: Node<'a, 'input>, schema: &mut Schema) -> Result<Declaration, Fault> {
        let is_attribute = node.has_tag_name((XS, "attribute"));
        let is_global = node.parent_element().is_some_and(|parent| parent.has_tag_name((XS, "schema")));
        if !is_attribute && !is_global && node.attribute("abstract").is_some() {
            return form("a local element has the attribute abstract");
        }
        if let Some(name) = node.attribute("ref") {
            let name = name_of(node, name)?;
            let table = if is_attribute { &self.attributes } else { &self.elements };
            let Some(target) = table.get(name.local).copied().filter(|_| self.targets.contains(&name.namespace)) else {
                return unsupported(format!("a reference to {}", name.local));
            };
            if is_attribute {
                return self.declaration(target, schema);
            }
            return Ok(Declaration {
                content: Content::Element(name.local.to_owned()),
                fixed: target.attribute("fixed").map(str::to_owned),
                default: target.attribute("default").map(str::to_owned),
                is_required: false,
                heads: Vec::new(),
                is_abstract: is_abstract(target),
            });
        }
        let mut heads = Vec::new();
        for head in node.attribute("substitutionGroup").unwrap_or_default().split_whitespace() {
            heads.push(name_of(node, head)?.local.to_owned());
        }
        let mut inline = None;
        for part in parts(node)? {
            match part.tag_name().name() {
                "simpleType" | "complexType" if inline.is_none() => inline = Some(part),
                "simpleType" | "complexType" => return form("a declaration has two types"),
                other => return unsupported(format!("a declaration has the part {other}")),
            }
        }
        let content = match (node.attribute("type"), inline) {
            (Some(_), Some(_)) => return form("a declaration has two types"),
            (Some(name), None) => self.type_of(node, name)?,
            (None, Some(inline)) if inline.has_tag_name((XS, "simpleType")) => {
                let definition = self.simple_type(inline)?;
                schema.definitions.push(definition.clone());
                Content::Simple(definition)
            }
            (None, Some(inline)) => self.complex_type(inline, schema)?,
            (None, None) if is_attribute => Content::Simple(Definition::BuiltIn("anySimpleType".to_owned())),
            // Without a type of its own an element has the one of the first element that it can stand for.
            (None, None) => heads.first().map_or(Content::Any, |head| Content::Element(head.clone())),
        };
        // XSD 1.1 Part 2 section 3.3.19 wants a datatype with an enumeration.
        if matches!(&content, Content::Simple(definition) if is_open_notation(definition)) {
            return form("a type below NOTATION enumerates no notation");
        }
        if is_attribute && !matches!(content, Content::Simple(_)) {
            return form("an attribute has a complex type");
        }
        Ok(Declaration {
            content,
            fixed: None,
            default: None,
            is_required: false,
            heads,
            is_abstract: is_abstract(node),
        })
    }

    /// The type that the attribute `type` of a declaration names.
    fn type_of(&mut self, node: Node<'a, 'input>, text: &'a str) -> Result<Content, Fault> {
        let name = name_of(node, text)?;
        if name.namespace == Some(XS) && name.local == "anyType" {
            return Ok(Content::Any);
        }
        if self.targets.contains(&name.namespace) && self.complex.contains_key(name.local) {
            return Ok(Content::Type(name.local.to_owned()));
        }
        self.reference(node, text).map(Content::Simple)
    }

    /// The type that a derivation starts from, with everything that it declares.
    fn base_of(&mut self, node: Node<'a, 'input>, text: &'a str, schema: &mut Schema) -> Result<Content, Fault> {
        let content = self.type_of(node, text)?;
        if matches!(content, Content::Type(_)) {
            return self.named_complex(name_of(node, text)?.local, schema);
        }
        Ok(content)
    }

    /// The named complex type.
    pub(super) fn named_complex(&mut self, name: &'a str, schema: &mut Schema) -> Result<Content, Fault> {
        let Some(node) = self.complex.get(name).copied() else {
            return form(format!("there is no type {name}"));
        };
        if self.open_complex.contains(&name) {
            return unsupported(format!("{name} is derived from itself or from a type that it contains"));
        }
        self.open_complex.push(name);
        let content = self.complex_type(node, schema);
        self.open_complex.pop();
        content
    }

    /// Reads a `complexType` element.
    fn complex_type(&mut self, node: Node<'a, 'input>, schema: &mut Schema) -> Result<Content, Fault> {
        let mut complex = Complex::default();
        for part in parts(node)? {
            match part.tag_name().name() {
                "simpleContent" => self.simple_content(part, &mut complex, schema)?,
                "complexContent" => self.complex_content(part, &mut complex, schema)?,
                _other => self.particle(part, &mut complex, schema)?,
            }
        }
        Ok(Content::Complex(Box::new(complex)))
    }

    /// Reads the text and the attributes of a complex type with simple content.
    fn simple_content(&mut self, node: Node<'a, 'input>, complex: &mut Complex, schema: &mut Schema) -> Result<(), Fault> {
        let derivations = parts(node)?;
        let [derivation] = derivations.as_slice() else {
            return form("simple content needs one derivation");
        };
        let Some(name) = derivation.attribute("base") else {
            return form("simple content has no base");
        };
        let is_restriction = derivation.has_tag_name((XS, "restriction"));
        if !is_restriction {
            self.check_final(*derivation, name, "extension")?;
        }
        let base = match self.base_of(*derivation, name, schema)? {
            Content::Simple(_) if is_restriction => return form("simple content restricts a simple type"),
            Content::Simple(definition) => definition,
            Content::Complex(base) => {
                let Some(text) = base.text else {
                    return unsupported("the base of simple content has child elements");
                };
                complex.attributes.extend(base.attributes);
                text
            }
            Content::Any | Content::Type(_) | Content::Element(_) => return unsupported("the base of simple content is no simple type"),
        };
        let mut facets = Vec::new();
        for part in parts(*derivation)? {
            match part.tag_name().name() {
                "attribute" | "anyAttribute" => self.particle(part, complex, schema)?,
                name if FACETS.contains(&name) && is_restriction => facets.push(part),
                other => return unsupported(format!("simple content has the part {other}")),
            }
        }
        // A restriction makes a simple type of its own, even without a facet.
        complex.text = Some(if is_restriction {
            let definition = Definition::Restriction {
                facets: Self::facets(facets.into_iter(), &base)?,
                base: Box::new(base),
            };
            schema.definitions.push(definition.clone());
            definition
        } else {
            base
        });
        Ok(())
    }

    /// Reads the attributes and the child elements of a complex type that is derived from another one, with those of its base.
    fn complex_content(&mut self, node: Node<'a, 'input>, complex: &mut Complex, schema: &mut Schema) -> Result<(), Fault> {
        let derivations = parts(node)?;
        let [derivation] = derivations.as_slice() else {
            return form("complex content needs one derivation");
        };
        let Some(name) = derivation.attribute("base") else {
            return form("complex content has no base");
        };
        match self.base_of(*derivation, name, schema)? {
            Content::Complex(base) => *complex = *base,
            Content::Any => {}
            Content::Simple(_) | Content::Type(_) | Content::Element(_) => return unsupported("the base of complex content is no complex type"),
        }
        parts(*derivation)?.into_iter().try_for_each(|part| self.particle(part, complex, schema))
    }

    /// Reads the attributes and the child elements of a complex type, through every group of them.
    fn particle(&mut self, node: Node<'a, 'input>, complex: &mut Complex, schema: &mut Schema) -> Result<(), Fault> {
        match node.tag_name().name() {
            "sequence" | "choice" | "all" => parts(node)?.into_iter().try_for_each(|part| self.particle(part, complex, schema)),
            kind @ ("attribute" | "element") => {
                let Some(name) = node.attribute("name").or_else(|| node.attribute("ref")) else {
                    return form(format!("a local {kind} has no name"));
                };
                let local = name.rsplit(':').next().unwrap_or(name).trim().to_owned();
                let declaration = self.declaration(node, schema)?;
                let table = if kind == "attribute" {
                    &mut complex.attributes
                } else {
                    &mut complex.elements
                };
                table.insert(local, declaration);
                Ok(())
            }
            "any" => {
                complex.takes_any_element = true;
                Ok(())
            }
            "anyAttribute" => {
                complex.takes_any_attribute = true;
                Ok(())
            }
            other => unsupported(format!("a complex type has the part {other}")),
        }
    }
}
