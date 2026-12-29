//! The names that an expression can use, and how they are resolved (XPath 2.0 section 2.1.1).

use crate::{
    Context,
    Datatype,
    datatype::iri::NAMESPACE,
    definition::Limits,
    facet::Variety,
    xpath::{
        fault::StaticRule,
        functions::{self, Function},
        item::AtomicType,
        tree::Variable,
    },
};
use alloc::vec::Vec;

/// The namespace of the attributes that every schema declares, such as `xsi:type`.
const INSTANCE_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// The names that whoever uses an expression makes available to it, with the settings for parsing it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticContext<'c> {
    /// The namespace of each prefix. The default namespace applies to the names of elements and types.
    pub(crate) namespaces: &'c Context<'c>,
    /// The names of the variables of the context. They are in no namespace.
    pub(crate) variables: &'c [&'c str],
    /// The base URI, against which a relative reference is resolved.
    pub(crate) base_uri: Option<&'c str>,
    /// The limits of the evaluation. One of them also bounds the regular expressions that are compiled with the expression.
    pub(crate) limits: &'c Limits,
}

/// The names that are in scope at the current position of the parser.
#[derive(Debug)]
pub(super) struct Scope<'c> {
    /// The names of the context.
    context: StaticContext<'c>,
    /// The variables that the expression has bound around the position, from the outermost to the innermost. `None` for a
    /// variable whose prefix is not bound.
    bound: Vec<Option<ExpandedName<'c>>>,
}

/// A name with its namespace instead of its prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ExpandedName<'c> {
    /// The namespace name, or `None` for a name in no namespace.
    namespace: Option<&'c str>,
    /// The local part.
    local_part: &'c str,
}

/// A name as it stands in an expression, before its prefix is resolved.
#[derive(Clone, Copy, Debug)]
pub(super) struct WrittenName<'c> {
    /// The prefix, or `None` for a name without one.
    pub(super) prefix: Option<&'c str>,
    /// The local part.
    pub(super) local_part: &'c str,
}

/// What a function call refers to.
#[derive(Clone, Copy, Debug)]
pub(super) enum Callee {
    /// A function of the standard.
    Function(&'static Function),
    /// The constructor function of a type, which casts its argument to the type (section 3.10.4).
    Constructor(AtomicType),
}

impl<'c> Scope<'c> {
    /// The scope at the start of an expression.
    pub(super) fn new(context: StaticContext<'c>) -> Scope<'c> {
        Scope { context, bound: Vec::new() }
    }

    /// The namespaces of the prefixes.
    pub(super) fn namespaces(&self) -> &'c Context<'c> {
        self.context.namespaces
    }

    /// The name with its prefix resolved. A name without a prefix gets the namespace `default`.
    pub(super) fn expand(&self, name: WrittenName<'c>, default: Option<&'c str>) -> Result<ExpandedName<'c>, StaticRule> {
        let namespace = match name.prefix {
            Some(prefix) => Some(self.namespaces().namespace_of(prefix).map_err(|_| StaticRule::Prefix)?),
            None => default,
        };
        Ok(ExpandedName {
            namespace,
            local_part: name.local_part,
        })
    }

    /// The limits of the evaluation.
    pub(super) fn limits(&self) -> &'c Limits {
        self.context.limits
    }

    /// Brings a variable into scope. It hides any other variable with the same name.
    pub(super) fn bind(&mut self, variable: Option<ExpandedName<'c>>) {
        self.bound.push(variable);
    }

    /// The number of variables that the expression has bound around the current position.
    pub(super) fn depth(&self) -> usize {
        self.bound.len()
    }

    /// Takes variables out of scope until only the outermost `depth` ones are left.
    pub(super) fn unbind(&mut self, depth: usize) {
        self.bound.truncate(depth);
    }

    /// The variable with this name. A name without a prefix is in no namespace (section 3.1.2).
    pub(super) fn variable(&self, name: WrittenName<'c>) -> Result<Variable, StaticRule> {
        let name = self.expand(name, None)?;
        let inside = self.bound.iter().rposition(|bound| *bound == Some(name)).map(Variable::Inside);
        let outside = || {
            let mut names = self.context.variables.iter();
            names
                .position(|variable| name.namespace.is_none() && *variable == name.local_part)
                .map(Variable::Outside)
        };
        inside.or_else(outside).ok_or(StaticRule::Variable)
    }

    /// The function with this name that takes this number of arguments. A name without a prefix is in the namespace of the
    /// standard functions.
    pub(super) fn function(&self, name: WrittenName<'_>, arguments: usize) -> Result<Callee, StaticRule> {
        let name = self.expand(name, Some(functions::NAMESPACE))?;
        let function = if name.namespace == Some(functions::NAMESPACE) {
            functions::find(name.local_part, arguments).map(Callee::Function)
        } else {
            atomic_type(name)
                .filter(|constructed| arguments == 1 && has_values(*constructed))
                .map(Callee::Constructor)
        };
        function.ok_or(StaticRule::Function)
    }

    /// Resolves the name of an atomic type.
    pub(super) fn atomic_type(&self, name: WrittenName<'c>) -> Result<AtomicType, StaticRule> {
        atomic_type(self.type_name(name)?).ok_or(StaticRule::AtomicType)
    }

    /// Resolves the name of an atomic type that is the target of a cast (sections 3.10.2 and 3.10.3).
    pub(super) fn target_type(&self, name: WrittenName<'c>) -> Result<AtomicType, StaticRule> {
        Some(self.atomic_type(name)?).filter(|target| has_values(*target)).ok_or(StaticRule::TargetType)
    }

    /// Checks that a type exists that a kind test names as the type of a node.
    pub(super) fn check_schema_type(&self, name: WrittenName<'c>) -> Result<(), StaticRule> {
        let name = self.type_name(name)?;
        let is_of_nodes = name.namespace == Some(NAMESPACE) && ["anyType", "error", "untyped"].contains(&name.local_part);
        let is_known = is_of_nodes || atomic_type(name).is_some() || datatype(name).is_some();
        if is_known { Ok(()) } else { Err(StaticRule::SchemaType) }
    }

    /// Checks that an attribute is one of the four that every schema declares by itself (XSD 1.1 Part 1 section 3.2.7). A
    /// name without a prefix is in no namespace.
    pub(super) fn check_attribute_declaration(&self, name: WrittenName<'c>) -> Result<(), StaticRule> {
        let name = self.expand(name, None)?;
        let is_declared =
            name.namespace == Some(INSTANCE_NAMESPACE) && ["nil", "noNamespaceSchemaLocation", "schemaLocation", "type"].contains(&name.local_part);
        if is_declared { Ok(()) } else { Err(StaticRule::Declaration) }
    }

    /// Resolves the prefix of the name of a type. A name without a prefix is in the default namespace.
    fn type_name(&self, name: WrittenName<'c>) -> Result<ExpandedName<'c>, StaticRule> {
        self.expand(name, self.namespaces().namespace_of("").ok())
    }
}

/// The built-in datatype with this name.
fn datatype(name: ExpandedName<'_>) -> Option<Datatype> {
    Datatype::from_expanded_name(name.namespace?, name.local_part)
}

/// The atomic type with this name, which is a built-in datatype or `xs:untypedAtomic`.
fn atomic_type(name: ExpandedName<'_>) -> Option<AtomicType> {
    if (name.namespace, name.local_part) == (Some(NAMESPACE), "untypedAtomic") {
        return Some(AtomicType::UntypedAtomic);
    }
    datatype(name)
        .filter(|datatype| datatype.variety() == Some(Variety::Atomic))
        .map(AtomicType::BuiltIn)
}

/// Whether a value can have exactly this type. Every value of `xs:anyAtomicType` and `xs:NOTATION` has a type below it.
fn has_values(atomic_type: AtomicType) -> bool {
    ![Datatype::AnyAtomicType, Datatype::Notation].map(AtomicType::BuiltIn).contains(&atomic_type)
}
