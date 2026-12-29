//! What the handles of one definition share. It has the name, the base type, the item or member types and the facets.

use crate::{
    Datatype,
    SimpleType,
    facet::{Facets, fundamental::FundamentalFacets},
    name::QName,
    simple_type::Definition,
};
use alloc::sync::Arc;
use core::{
    hash::{Hash, Hasher},
    ops::Deref,
    ptr,
    slice,
};

/// The share that a handle has in a definition. Two are equal when they share one definition, however alike two others are.
#[derive(Clone)]
pub(crate) struct Shared(Arc<Component>);

impl Deref for Shared {
    type Target = Component;

    fn deref(&self) -> &Component {
        &self.0
    }
}

impl From<Component> for Shared {
    fn from(component: Component) -> Shared {
        Shared(Arc::new(component))
    }
}

impl PartialEq for Shared {
    fn eq(&self, other: &Shared) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Shared {}

impl Hash for Shared {
    fn hash<H: Hasher>(&self, state: &mut H) {
        ptr::hash(Arc::as_ptr(&self.0), state);
    }
}

/// A datatype that a caller defined (XSD 1.1 Part 2 section 4.1.1).
#[derive(Clone)]
pub(crate) struct Component {
    /// The name. `None` for an anonymous definition.
    name: Option<QName>,
    /// The base type.
    base_type: SimpleType,
    /// The nearest built-in datatype among the base types.
    nearest_built_in: Datatype,
    /// What the values are made of.
    structure: Structure,
    /// The constraining facets, those of the base type included.
    facets: Facets,
    /// The fundamental facets.
    fundamental: FundamentalFacets,
    /// The levels of definitions from this one down to the built-in datatypes, by the longest way.
    depth: u32,
    /// The largest number of lists and unions one inside the other, this one included.
    constructions: usize,
    /// The largest number of levels that an assertion in this definition has on the stack, together with the lists and unions
    /// around it and in its base type. 0 without an assertion.
    assertion_height: usize,
    /// The member types of a union with those of the unions among them, and those of the item type for a list.
    member_count: usize,
    /// Whether a value can hold a name that needs a declaration.
    needs_declarations: bool,
}

/// What the values of a definition are made of. A restriction has that of its base type.
#[derive(Clone)]
pub(crate) enum Structure {
    /// Atomic values of this built-in datatype, which is the nearest one among the base types.
    Atomic(Datatype),
    /// Sequences of values of the item type.
    List(SimpleType),
    /// The values of the member types, which are tried in this order.
    Union(Arc<[SimpleType]>),
}

impl Structure {
    /// The most levels of definitions below an item type or a member type, that type included.
    fn depth(&self) -> u32 {
        match self {
            Structure::Atomic(_) => 0,
            Structure::List(item_type) => item_type.depth(),
            Structure::Union(member_types) => member_types.iter().map(SimpleType::depth).max().unwrap_or(0),
        }
    }

    /// The largest number of lists and unions one inside the other, this one included. 0 for atomic values.
    fn constructions(&self) -> usize {
        match self {
            Structure::Atomic(_) => 0,
            Structure::List(_) | Structure::Union(_) => {
                let below = self.parts().iter().map(SimpleType::constructions).max();
                below.unwrap_or(0).saturating_add(1)
            }
        }
    }

    /// The largest number of levels that an assertion of an item type or a member type has on the stack, with one more for
    /// this list or union. 0 when none of them has an assertion.
    fn assertion_height(&self) -> usize {
        let heights = self.parts().iter().map(SimpleType::assertion_height).filter(|height| *height > 0);
        heights.max().map_or(0, |below| below.saturating_add(1))
    }

    /// The item type of a list, or the member types of a union.
    fn parts(&self) -> &[SimpleType] {
        match self {
            Structure::Atomic(_) => &[],
            Structure::List(item_type) => slice::from_ref(item_type),
            Structure::Union(member_types) => member_types,
        }
    }

    /// Whether a value can hold a name that needs a declaration.
    fn needs_declarations(&self) -> bool {
        match self {
            Structure::Atomic(datatype) => datatype.needs_declarations(),
            Structure::List(item_type) => item_type.needs_declarations(),
            Structure::Union(member_types) => member_types.iter().any(SimpleType::needs_declarations),
        }
    }

    /// The member types of a union with those of the unions among them, and those of the item type for a list. One that is
    /// reached in several ways counts each time, because a literal is checked against it each time.
    pub(crate) fn member_count(&self) -> usize {
        match self {
            Structure::Atomic(_) => 0,
            Structure::List(item_type) => item_type.member_count(),
            Structure::Union(member_types) => {
                let counts = member_types.iter().map(|member_type| member_type.member_count().saturating_add(1));
                counts.fold(0, usize::saturating_add)
            }
        }
    }
}

impl Component {
    /// The definition with these parts, whose constraints the caller has checked.
    pub(crate) fn new(base_type: SimpleType, structure: Structure, facets: Facets, fundamental: FundamentalFacets) -> Component {
        let constructions = structure.constructions();
        // An assertion sees the value while every list and union of the base type is still on the stack.
        let own_height = match facets.height_of_assertions() {
            0 => 0,
            height => constructions.saturating_add(height),
        };
        Component {
            name: None,
            depth: base_type.depth().max(structure.depth()).saturating_add(1),
            constructions,
            assertion_height: own_height.max(structure.assertion_height()),
            member_count: structure.member_count(),
            needs_declarations: structure.needs_declarations(),
            nearest_built_in: base_type.nearest_built_in(),
            base_type,
            structure,
            facets,
            fundamental,
        }
    }

    /// The restriction of a base type to these facets, whose constraints the caller has checked.
    pub(crate) fn restriction(base_type: SimpleType, facets: Facets, fundamental: FundamentalFacets) -> Component {
        let structure = match base_type.definition() {
            Definition::BuiltIn(datatype) => match datatype.item_type() {
                Some(item_type) => Structure::List(item_type.into()),
                None => Structure::Atomic(*datatype),
            },
            Definition::ListOf(item_type) => Structure::List(SimpleType::from(*item_type)),
            Definition::Made(component) => component.structure.clone(),
        };
        Component::new(base_type, structure, facets, fundamental)
    }

    /// The same definition under this name.
    pub(crate) fn with_name(self, name: QName) -> Component {
        Component { name: Some(name), ..self }
    }

    /// The name. `None` for an anonymous definition.
    pub(crate) fn name(&self) -> Option<&QName> {
        self.name.as_ref()
    }

    /// The levels of definitions from this one down to the built-in datatypes, by the longest way.
    pub(crate) fn depth(&self) -> u32 {
        self.depth
    }

    /// The largest number of lists and unions one inside the other, this one included.
    pub(crate) fn constructions(&self) -> usize {
        self.constructions
    }

    /// The largest number of levels that an assertion in this definition has on the stack. The test has as many as its tree,
    /// and each list and union around the assertion or in its base type adds one. 0 without an assertion.
    pub(crate) fn assertion_height(&self) -> usize {
        self.assertion_height
    }

    /// The member types of a union with those of the unions among them, and those of the item type for a list.
    pub(crate) fn member_count(&self) -> usize {
        self.member_count
    }

    /// Whether a value can hold a name that needs a declaration.
    pub(crate) fn needs_declarations(&self) -> bool {
        self.needs_declarations
    }

    /// The nearest built-in datatype among the base types.
    pub(crate) fn nearest_built_in(&self) -> Datatype {
        self.nearest_built_in
    }

    /// The base type.
    pub(crate) fn base_type(&self) -> &SimpleType {
        &self.base_type
    }

    /// What the values are made of.
    pub(crate) fn structure(&self) -> &Structure {
        &self.structure
    }

    /// The constraining facets, those of the base type included.
    pub(crate) fn facets(&self) -> &Facets {
        &self.facets
    }

    /// The fundamental facets.
    pub(crate) fn fundamental(&self) -> FundamentalFacets {
        self.fundamental
    }

    /// Whether the empty list can be a value. It is none of a built-in list, nor of a restriction of one (XSD 1.1 Part 2
    /// sections 3.4.5, 3.4.10 and 3.4.12).
    pub(crate) fn has_empty_list(&self) -> bool {
        self.nearest_built_in == Datatype::AnySimpleType
    }

    /// Whether a literal is that of the empty list.
    pub(crate) fn is_empty_list(&self, literal: &str) -> bool {
        literal.is_empty() && self.has_empty_list()
    }
}
