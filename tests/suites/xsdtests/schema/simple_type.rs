//! Reads simple types into definitions.

use super::{Fault, Reader, XS, form, name_of, namespaces, parts, unsupported};
use crate::definition::{Definition, Facet, Scope};
use roxmltree::Node;

/// The facets that a schema document can write.
pub(super) const FACETS: [&str; 14] = [
    "length",
    "minLength",
    "maxLength",
    "pattern",
    "enumeration",
    "whiteSpace",
    "maxInclusive",
    "maxExclusive",
    "minExclusive",
    "minInclusive",
    "totalDigits",
    "fractionDigits",
    "assertion",
    "explicitTimezone",
];

/// The facets that can stand more than once in a restriction.
const REPEATABLE: [&str; 3] = ["pattern", "enumeration", "assertion"];

/// The built-in datatypes.
const BUILT_IN: [&str; 49] = [
    "anySimpleType",
    "anyAtomicType",
    "string",
    "boolean",
    "decimal",
    "float",
    "double",
    "duration",
    "dateTime",
    "time",
    "date",
    "gYearMonth",
    "gYear",
    "gMonthDay",
    "gDay",
    "gMonth",
    "hexBinary",
    "base64Binary",
    "anyURI",
    "QName",
    "NOTATION",
    "normalizedString",
    "token",
    "language",
    "NMTOKEN",
    "NMTOKENS",
    "Name",
    "NCName",
    "ID",
    "IDREF",
    "IDREFS",
    "ENTITY",
    "ENTITIES",
    "integer",
    "nonPositiveInteger",
    "negativeInteger",
    "long",
    "int",
    "short",
    "byte",
    "nonNegativeInteger",
    "unsignedLong",
    "unsignedInt",
    "unsignedShort",
    "unsignedByte",
    "positiveInteger",
    "yearMonthDuration",
    "dayTimeDuration",
    "dateTimeStamp",
];

/// Checks that an element has no attribute without a namespace besides the given ones and `id`.
fn check_attributes(node: Node<'_, '_>, known: &[&str]) -> Result<(), Fault> {
    for attribute in node.attributes() {
        let is_known = attribute.name() == "id" || known.contains(&attribute.name());
        if attribute.namespace().is_none() && !is_known {
            return form(format!("{} has no attribute {}", node.tag_name().name(), attribute.name()));
        }
        if attribute.namespace() == Some(XS) {
            return form(format!("the attribute {} is in the namespace of schemas", attribute.name()));
        }
    }
    Ok(())
}

/// Whether a name is the one of a built-in datatype.
pub(crate) fn is_built_in(name: &str) -> bool {
    BUILT_IN.contains(&name)
}

/// Whether a literal can hold a name whose value depends on the declarations around it.
fn holds_names(definition: &Definition) -> bool {
    match definition {
        Definition::BuiltIn(name) => ["QName", "NOTATION"].contains(&name.as_str()),
        Definition::Restriction { base, .. } => holds_names(base),
        Definition::List(item) => holds_names(item),
        Definition::Union(members) => members.iter().any(holds_names),
    }
}

/// Whether a datatype is `NOTATION` or a restriction of it that enumerates no notation.
pub(super) fn is_open_notation(definition: &Definition) -> bool {
    match definition {
        Definition::BuiltIn(name) => name == "NOTATION",
        Definition::Restriction { base, facets } => is_open_notation(base) && facets.iter().all(|facet| facet.name != "enumeration"),
        Definition::List(_) | Definition::Union(_) => false,
    }
}

/// The declarations at a facet, with the default namespace for its expression by XSD 1.1 Part 1 section 3.13.2.
fn scope(node: Node<'_, '_>) -> Scope {
    let schema = node.ancestors().find(|ancestor| ancestor.has_tag_name((XS, "schema")));
    let of_schema = |name| schema.and_then(|schema| schema.attribute(name));
    let namespaces = namespaces(node);
    let xpath_default_namespace = match node
        .attribute("xpathDefaultNamespace")
        .or_else(|| of_schema("xpathDefaultNamespace"))
        .map(str::trim)
    {
        None | Some("##local") => None,
        Some("##defaultNamespace") => namespaces.get("").cloned(),
        Some("##targetNamespace") => of_schema("targetNamespace").map(str::to_owned),
        Some(name) => Some(name.to_owned()),
    };
    Scope {
        namespaces,
        xpath_default_namespace,
    }
}

/// The value of a boolean attribute.
fn is_set(node: Node<'_, '_>, name: &str) -> Result<bool, Fault> {
    match node.attribute(name).map(str::trim) {
        None | Some("false" | "0") => Ok(false),
        Some("true" | "1") => Ok(true),
        Some(other) => form(format!("{name} is {other:?}")),
    }
}

impl<'a, 'input> Reader<'a, 'input> {
    /// The simple type that a name refers to.
    pub(super) fn reference(&mut self, node: Node<'a, 'input>, text: &'a str) -> Result<Definition, Fault> {
        let name = name_of(node, text)?;
        if name.namespace == Some(XS) {
            if is_built_in(name.local) {
                return Ok(Definition::BuiltIn(name.local.to_owned()));
            }
            if name.local == "precisionDecimal" {
                return unsupported("precisionDecimal is for processors that choose to have it");
            }
            return form(format!("{} is no built-in datatype", name.local));
        }
        if self.targets.contains(&name.namespace) {
            return self.named(name.local);
        }
        form(format!("{text} is in a namespace that the schema does not import"))
    }

    /// The named simple type.
    pub(super) fn named(&mut self, name: &'a str) -> Result<Definition, Fault> {
        let Some(node) = self.simple.get(name).copied() else {
            return form(format!("there is no simple type {name}"));
        };
        if self.open.contains(&name) {
            return form(format!("{name} is made from itself"));
        }
        self.open.push(name);
        let definition = self.simple_type(node);
        self.open.pop();
        definition
    }

    /// Checks that the type a definition is made from does not forbid it with `final`.
    pub(super) fn check_final(&self, node: Node<'a, 'input>, text: &'a str, way: &str) -> Result<(), Fault> {
        let name = name_of(node, text)?;
        let Some(base) = self.simple.get(name.local).filter(|_| self.targets.contains(&name.namespace)) else {
            return Ok(());
        };
        let default = || base.parent_element().and_then(|schema| schema.attribute("finalDefault"));
        let ways = base.attribute("final").or_else(default).unwrap_or_default();
        if ways.split_whitespace().any(|other| other == way || other == "#all") {
            return form(format!("{} is final for {way}", name.local));
        }
        Ok(())
    }

    /// Reads a `simpleType` element.
    pub(super) fn simple_type(&mut self, node: Node<'a, 'input>) -> Result<Definition, Fault> {
        let is_global = node.parent_element().is_some_and(|parent| parent.has_tag_name((XS, "schema")));
        check_attributes(node, if is_global { &["name", "final"] } else { &[] })?;
        let ways = node.attribute("final").unwrap_or_default().split_whitespace().collect::<Vec<_>>();
        let is_known = |way: &&str| ["list", "union", "restriction", "extension"].contains(way);
        if ways != ["#all"] && !ways.iter().all(is_known) {
            return form(format!("final is {ways:?}"));
        }
        match parts(node)?.as_slice() {
            [variety] => match variety.tag_name().name() {
                "restriction" => self.restriction(*variety),
                "list" => self.list(*variety),
                "union" => self.union(*variety),
                other => form(format!("a simple type has the part {other}")),
            },
            _other => form("a simple type has no single variety"),
        }
    }

    /// Reads a `restriction` element of a simple type or of simple content.
    fn restriction(&mut self, node: Node<'a, 'input>) -> Result<Definition, Fault> {
        check_attributes(node, &["base"])?;
        let mut parts = parts(node)?.into_iter().peekable();
        let inline = parts.next_if(|part| part.has_tag_name((XS, "simpleType")));
        let base = match (node.attribute("base"), inline) {
            (Some(name), None) => {
                self.check_final(node, name, "restriction")?;
                self.reference(node, name)?
            }
            (None, Some(inline)) => self.simple_type(inline)?,
            (Some(_), Some(_)) | (None, None) => return form("a restriction needs one base"),
        };
        Ok(Definition::Restriction {
            facets: Self::facets(parts, &base)?,
            base: Box::new(base),
        })
    }

    /// Reads the facets of a restriction of a simple type.
    pub(super) fn facets(parts: impl Iterator<Item = Node<'a, 'input>>, base: &Definition) -> Result<Vec<Facet>, Fault> {
        let mut facets: Vec<Facet> = Vec::new();
        for part in parts {
            let name = part.tag_name().name();
            if !FACETS.contains(&name) {
                return form(format!("{name} is no facet"));
            }
            if !REPEATABLE.contains(&name) && facets.iter().any(|facet| facet.name == name) {
                return form(format!("{name} stands twice"));
            }
            let key = if name == "assertion" { "test" } else { "value" };
            let fixed: &[&str] = if REPEATABLE.contains(&name) { &[] } else { &["fixed"] };
            check_attributes(part, &[&[key, "xpathDefaultNamespace"], fixed].concat())?;
            if !self::parts(part)?.is_empty() {
                return form(format!("{name} has a part"));
            }
            let Some(value) = part.attribute(key) else {
                return form(format!("{name} has no value"));
            };
            facets.push(Facet {
                name: name.to_owned(),
                value: value.to_owned(),
                is_fixed: is_set(part, "fixed")?,
                scope: (name == "assertion" || (name == "enumeration" && holds_names(base))).then(|| scope(part)),
            });
        }
        Ok(facets)
    }

    /// Reads a `list` element.
    fn list(&mut self, node: Node<'a, 'input>) -> Result<Definition, Fault> {
        check_attributes(node, &["itemType"])?;
        let item = match (node.attribute("itemType"), parts(node)?.as_slice()) {
            (Some(name), []) => {
                self.check_final(node, name, "list")?;
                self.reference(node, name)?
            }
            (None, [inline]) if inline.has_tag_name((XS, "simpleType")) => self.simple_type(*inline)?,
            _other => return form("a list needs one item type"),
        };
        Ok(Definition::List(Box::new(item)))
    }

    /// Reads a `union` element.
    fn union(&mut self, node: Node<'a, 'input>) -> Result<Definition, Fault> {
        check_attributes(node, &["memberTypes"])?;
        let mut members = Vec::new();
        for name in node.attribute("memberTypes").unwrap_or_default().split_whitespace() {
            self.check_final(node, name, "union")?;
            members.push(self.reference(node, name)?);
        }
        for inline in parts(node)? {
            if !inline.has_tag_name((XS, "simpleType")) {
                return form(format!("a union has the part {}", inline.tag_name().name()));
            }
            members.push(self.simple_type(inline)?);
        }
        if members.is_empty() {
            return form("a union has no member");
        }
        Ok(Definition::Union(members))
    }
}
