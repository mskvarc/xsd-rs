//! Lists, unions and names.

use crate::{
    Datatype,
    Primitive,
    SimpleType,
    datatype::registry::LIST,
    definition::{DefinitionError, constraint::Constraint, fundamental},
    error::Limit,
    facet::{Facets, Variety},
    name::QName,
    simple_type::{
        Definition,
        component::{Component, Structure},
    },
};
#[cfg(feature = "assertions")]
use crate::{facet::FacetKind, xpath::MAX_NESTING};
use alloc::vec::Vec;

/// The largest number of definitions below each other, as base types, item types or member types. A later version can allow
/// more, but never fewer.
const MAX_DEPTH: u32 = 256;

/// The most member types of a union, with those of the unions in it. A later version can allow more, and never fewer.
const MOST_MEMBERS: usize = 4_096;

/// The list of these items, as [`SimpleType::list_of`] describes it.
pub(crate) fn list_of(item_type: SimpleType) -> Result<SimpleType, DefinitionError> {
    let refused = |constraint| Err(DefinitionError::of_type(constraint).on(item_type.clone()));
    if !is_item_type(&item_type) {
        return refused(Constraint::ItemType);
    }
    if item_type.is_open_notation() {
        return refused(Constraint::EnumerationOfNotationItem);
    }
    let base_type = SimpleType::from(Datatype::AnySimpleType);
    SimpleType::defined_by(Component::new(base_type, Structure::List(item_type), Facets::of_list(), LIST))
}

/// The union of these member types, as [`SimpleType::union_of`] describes it.
pub(crate) fn union_of(member_types: impl Iterator<Item = SimpleType>) -> Result<SimpleType, DefinitionError> {
    // One member type more than the limit shows that it is exceeded, so an endless iterator is never read to its end.
    let member_types = member_types.take(MOST_MEMBERS + 1).collect::<Vec<_>>();
    for (index, member_type) in member_types.iter().enumerate() {
        let constraint = if member_type.fundamental_facets().is_none() {
            Constraint::MemberType
        } else if member_type.is_open_notation() {
            Constraint::EnumerationOfNotationMember
        } else {
            continue;
        };
        let error = DefinitionError::of_type(constraint);
        return Err(error.of_part(index, member_types.len()).on(member_type.clone()));
    }
    let structure = Structure::Union(member_types.as_slice().into());
    // The number is known without a walk, and every later step walks over all of these member types.
    if structure.member_count() > MOST_MEMBERS {
        return Err(DefinitionError::of_limit(None, Limit::UnionMembers));
    }
    let fundamental = fundamental::of_union(&member_types);
    let base_type = SimpleType::from(Datatype::AnySimpleType);
    SimpleType::defined_by(Component::new(base_type, structure, Facets::NONE, fundamental))
}

/// A datatype under a name, as [`SimpleType::named`] describes it.
pub(crate) fn named(simple_type: &SimpleType, namespace: &str, local_part: &str) -> Result<SimpleType, DefinitionError> {
    let Some(fundamental) = simple_type.fundamental_facets() else {
        return Err(DefinitionError::of_type(Constraint::RestrictionBase).on(simple_type.clone()));
    };
    let name = QName::new(namespace, local_part).map_err(DefinitionError::of_name)?;
    let component = match simple_type.definition() {
        Definition::Made(component) => Component::clone(component),
        Definition::BuiltIn(_) => {
            let facets = simple_type.facets().clone();
            let fundamental = fundamental::of_restriction(simple_type, fundamental, &facets);
            Component::restriction(simple_type.clone(), facets, fundamental)
        }
        Definition::ListOf(item_type) => {
            let base_type = SimpleType::from(Datatype::AnySimpleType);
            Component::new(base_type, Structure::List(SimpleType::from(*item_type)), Facets::of_list(), LIST)
        }
    };
    SimpleType::defined_by(component.with_name(name))
}

impl SimpleType {
    /// Checks that a definition can stand on the datatype, before any work is done for one.
    pub(super) fn check_depth(&self) -> Result<(), DefinitionError> {
        if self.depth() < MAX_DEPTH {
            Ok(())
        } else {
            Err(DefinitionError::of_limit(None, Limit::Nesting))
        }
    }

    /// The handle of a definition whose constraints are checked.
    ///
    /// The limit here bounds the stack that a literal takes. [`union_of`](SimpleType::union_of) bounds the work, because no
    /// restriction and no list has more member types than the datatype below it.
    pub(super) fn defined_by(component: Component) -> Result<SimpleType, DefinitionError> {
        if component.depth() > MAX_DEPTH {
            return Err(DefinitionError::of_limit(None, Limit::Nesting));
        }
        #[cfg(feature = "assertions")]
        if component.assertion_height() > MAX_NESTING {
            // Only an assertion of its own can take a restriction beyond the limit, because the base type is within it.
            let is_restriction = *component.base_type() != Datatype::AnySimpleType;
            return Err(DefinitionError::of_limit(is_restriction.then_some(FacetKind::Assertions), Limit::Nesting));
        }
        Ok(SimpleType::from_definition(Definition::Made(component.into())))
    }

    /// Whether the datatype has no literal, because it stands on `xs:NOTATION` and enumerates no notation (XSD 1.1 Part 2
    /// section 3.3.19).
    pub(super) fn is_open_notation(&self) -> bool {
        self.primitive() == Some(Primitive::Notation) && self.facets().enumeration().is_none()
    }
}

/// Whether the values of a datatype can be the items of a list. They are atomic (XSD 1.1 Part 2 section 4.1.1).
fn is_item_type(simple_type: &SimpleType) -> bool {
    match simple_type.variety() {
        Some(Variety::Atomic) => simple_type.primitive().is_some(),
        Some(Variety::Union) => simple_type.member_types().iter().all(is_item_type),
        Some(Variety::List) | None => false,
    }
}
