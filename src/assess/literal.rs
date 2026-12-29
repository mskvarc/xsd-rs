//! What a datatype says about a literal (XSD 1.1 Part 2 section 4.1.4, Datatype Valid).
//!
//! - [`check`] says whether the literal is valid. It builds no value where no facet asks for one.
//! - [`read`] gives the value of the literal.
//! - [`assess`] gives the value with the member types that gave it.
//!
//! Each of them asks the datatypes below a definition first, which are its base type, its item type or its member types. The
//! facets of the definition come last. So an error names the innermost datatype that refused, and a union knows the member type
//! that gave the value before one of its facets is asked.

use crate::{
    Datatype,
    Error,
    List,
    SimpleType,
    Value,
    assess::{call::Environment, entity::EntityCheck, union::first_member},
    error::ErrorKind,
    list_literal::{each_item, push_item},
    name::Notation,
    simple_type::{
        Definition,
        component::{Component, Structure},
    },
    value::{
        assessed::{Assessed, Members},
        built_in,
    },
};
use alloc::{boxed::Box, vec::Vec};

/// The value of a literal with the member types that gave it.
pub(crate) struct Reading {
    /// The value.
    pub(crate) value: Value,
    /// The member types. `None` where no union is part of the datatype.
    pub(crate) members: Option<Box<Members>>,
}

impl Reading {
    /// The value as the facets of its datatype and the writer of its text see it.
    pub(super) fn as_assessed<'a>(&'a self, simple_type: &'a SimpleType) -> Assessed<'a> {
        Assessed::new(self.value.items(), simple_type, self.members.as_deref())
    }
}

/// A value that no member type gave.
impl From<Value> for Reading {
    fn from(value: Value) -> Reading {
        Reading { value, members: None }
    }
}

/// Checks a literal, and builds no value where no facet asks for one.
///
/// # Errors
///
/// As [`SimpleType::validate_in`].
#[inline]
pub(crate) fn check(simple_type: &SimpleType, literal: &str, environment: Environment<'_>) -> Result<(), Error> {
    match simple_type.definition() {
        Definition::BuiltIn(_) | Definition::ListOf(_) if environment.entities == EntityCheck::NotRefused && simple_type.needs_declarations() => {
            check_names(simple_type, literal, environment)
        }
        Definition::BuiltIn(datatype) => built_in::check(*datatype, literal),
        Definition::ListOf(_) if literal.is_empty() => Ok(()),
        Definition::ListOf(item_type) => built_in::check_list(simple_type, *item_type, literal),
        Definition::Made(component) => check_definition(simple_type, component, literal, environment),
    }
}

/// Checks a literal of a built-in datatype of names, and refuses each name that the context knows to be undeclared.
fn check_names(simple_type: &SimpleType, literal: &str, environment: Environment<'_>) -> Result<(), Error> {
    match read(simple_type, literal, environment.call.accepting(EntityCheck::Declared)) {
        Ok(_) => Ok(()),
        Err(error) if error.is_violation() => Err(error),
        // The context does not know the name, which is no reason to refuse it. So its form is enough.
        Err(_) => check(simple_type, literal, environment.call.accepting(EntityCheck::AnyName)),
    }
}

/// Checks a literal of a datatype that a caller defined.
///
/// Unions can stand on each other in many levels, and each level takes from the stack what this function needs. So what a
/// list and a restriction need stands in functions of their own, here and in [`assess`].
fn check_definition(simple_type: &SimpleType, component: &Component, literal: &str, environment: Environment<'_>) -> Result<(), Error> {
    let needs_value = component.facets().constrain_values() || matches!(component.structure(), Structure::Atomic(Datatype::Notation));
    if needs_value {
        return check_by_value(simple_type, component, literal, environment);
    }
    let below = match component.structure() {
        Structure::Atomic(datatype) => return check_restriction(simple_type, *datatype, literal, environment),
        Structure::List(item_type) => check_items(simple_type, component, item_type, literal, environment),
        Structure::Union(member_types) => first_member(simple_type, member_types, literal, |member_type, literal| {
            check(member_type, literal, environment)
        }),
    };
    ask_facets(simple_type, literal, below)?;
    ask_facets_of_form(simple_type, literal)
}

/// Checks a literal by its value.
fn check_by_value(simple_type: &SimpleType, component: &Component, literal: &str, environment: Environment<'_>) -> Result<(), Error> {
    if let Structure::Atomic(datatype) = component.structure()
        && let Some(answer) = built_in::read_common(*datatype, literal, |value| ask_all_facets(simple_type, literal, &value, environment))
    {
        return answer;
    }
    read_definition(simple_type, component, literal, environment).map(|_| ())
}

/// Checks a literal of a restriction of a built-in atomic datatype by its form.
#[inline]
fn check_restriction(simple_type: &SimpleType, datatype: Datatype, literal: &str, environment: Environment<'_>) -> Result<(), Error> {
    match check(&SimpleType::from(datatype), literal, environment) {
        // An answer is copied each time that a function takes or returns it, so a valid literal takes the short way.
        Ok(()) => match simple_type.facets().check_literal(literal) {
            Ok(()) => ask_facets_of_form(simple_type, literal),
            Err(cause) => Err(Error::because(ErrorKind::Facet, simple_type, cause)),
        },
        Err(error) => ask_facets(simple_type, literal, Err(error.named(simple_type))),
    }
}

/// Checks each item of a literal of a list, before the facets of the list are asked.
#[inline(never)]
fn check_items(simple_type: &SimpleType, component: &Component, item_type: &SimpleType, literal: &str, environment: Environment<'_>) -> Result<(), Error> {
    if component.is_empty_list(literal) {
        return Ok(());
    }
    each_item(simple_type, literal, |item| check(item_type, item, environment), |(), _| ())
}

/// The value of a literal.
///
/// # Errors
///
/// As [`SimpleType::parse_in`].
#[inline]
pub(crate) fn read(simple_type: &SimpleType, literal: &str, environment: Environment<'_>) -> Result<Value, Error> {
    match simple_type.definition() {
        Definition::BuiltIn(Datatype::Entity | Datatype::Entities) | Definition::ListOf(Datatype::Entity) if environment.entities != EntityCheck::Declared => {
            read_entities(simple_type, literal, environment)
        }
        Definition::BuiltIn(datatype) => built_in::read_value(*datatype, literal, environment.context()),
        // The built-in lists have an item at least, and their base types have the empty list too.
        Definition::ListOf(_) if literal.is_empty() => Ok(empty_list()),
        Definition::ListOf(item_type) => built_in::read_list(simple_type, *item_type, literal, environment.context()),
        Definition::Made(component) => read_definition(simple_type, component, literal, environment),
    }
}

/// The value of a literal of a datatype that a caller defined.
fn read_definition(simple_type: &SimpleType, component: &Component, literal: &str, environment: Environment<'_>) -> Result<Value, Error> {
    match component.structure() {
        Structure::Atomic(datatype) => read_restriction(simple_type, *datatype, literal, environment),
        Structure::List(_) | Structure::Union(_) => assess(simple_type, literal, environment).map(|reading| reading.value),
    }
}

/// The value of a literal with the member types that gave it.
///
/// # Errors
///
/// As [`SimpleType::parse_in`].
pub(crate) fn assess(simple_type: &SimpleType, literal: &str, environment: Environment<'_>) -> Result<Reading, Error> {
    let below = match simple_type.definition() {
        Definition::BuiltIn(_) | Definition::ListOf(_) => return read(simple_type, literal, environment).map(Reading::from),
        Definition::Made(component) => match component.structure() {
            Structure::Atomic(datatype) => return read_restriction(simple_type, *datatype, literal, environment).map(Reading::from),
            Structure::List(item_type) => assess_items(simple_type, component, item_type, literal, environment),
            Structure::Union(member_types) => assess_union(simple_type, member_types, literal, environment),
        },
    };
    let reading = ask_facets(simple_type, literal, below)?;
    simple_type.facets().check_value(reading.as_assessed(simple_type), environment.call)?;
    Ok(reading)
}

/// The value of a literal of `xs:ENTITY` or of a list of it, when a name needs no declaration.
///
/// The names of entities are values of `xs:NCName` as well, and reading one of those asks no context.
fn read_entities(simple_type: &SimpleType, literal: &str, environment: Environment<'_>) -> Result<Value, Error> {
    check(simple_type, literal, environment)?;
    let names = match simple_type.item_handle() {
        Some(_) => Definition::ListOf(Datatype::NcName),
        None => Definition::BuiltIn(Datatype::NcName),
    };
    read(&SimpleType::from_definition(names), literal, environment)
}

/// The value of a literal of a restriction of a built-in atomic datatype.
fn read_restriction(simple_type: &SimpleType, datatype: Datatype, literal: &str, environment: Environment<'_>) -> Result<Value, Error> {
    let value = if datatype != Datatype::Notation {
        read(&SimpleType::from(datatype), literal, environment)
    } else if simple_type.facets().enumeration().is_some() {
        // Each enumerated notation was declared when the datatype was defined, so the context is asked for the prefix alone
        // (XSD 1.1 Part 2 section 3.3.19).
        Notation::read_name(literal, environment.context()).map(Value::from)
    } else {
        Err(Error::new(ErrorKind::NotationNotEnumerated, datatype))
    };
    // A value is copied each time that a function takes or returns it, so a valid literal takes the short way.
    let value = match value {
        Ok(value) => value,
        Err(error) => return ask_facets(simple_type, literal, Err(error.named(simple_type))),
    };
    ask_all_facets(simple_type, literal, &value, environment)?;
    Ok(value)
}

/// Asks the facets of a restriction of a built-in atomic datatype about a literal of the base type and its value.
#[inline]
fn ask_all_facets(simple_type: &SimpleType, literal: &str, value: &Value, environment: Environment<'_>) -> Result<(), Error> {
    let facets = simple_type.facets();
    if let Err(cause) = facets.check_literal(literal) {
        return Err(Error::because(ErrorKind::Facet, simple_type, cause));
    }
    facets.check_value(Assessed::new(value.items(), simple_type, None), environment.call)
}

/// The value of a literal of a list, before the facets of the list are asked.
#[inline(never)]
fn assess_items(
    simple_type: &SimpleType,
    component: &Component,
    item_type: &SimpleType,
    literal: &str,
    environment: Environment<'_>,
) -> Result<Reading, Error> {
    if component.is_empty_list(literal) {
        return Ok(Reading::from(empty_list()));
    }
    let (mut items, mut item_types) = (Vec::new(), Vec::new());
    let keep = |item: Reading, end| {
        item_types.extend(item.members.map(|members| members.member_type));
        push_item(&mut items, item.value, literal, end);
    };
    each_item(simple_type, literal, |item| assess(item_type, item, environment), keep)?;
    Ok(Reading {
        value: Value::List(items.into()),
        members: Members::of_list(simple_type, item_types),
    })
}

/// The value of a literal of a union, before the facets of the union are asked.
pub(super) fn assess_union(simple_type: &SimpleType, member_types: &[SimpleType], literal: &str, environment: Environment<'_>) -> Result<Reading, Error> {
    let environment = environment.in_union();
    first_member(simple_type, member_types, literal, |member_type, literal| {
        let Reading { value, members } = assess(member_type, literal, environment)?;
        Ok(Reading {
            value,
            members: Members::in_union(members, member_type),
        })
    })
}

/// The list without items.
fn empty_list() -> Value {
    Value::from(List::from(Vec::new()))
}

/// Asks the facets of a definition that hold for a literal, after the datatypes below have given the answer `below`.
///
/// When a facet refuses the literal, that goes before an answer that the context or a limit leaves open.
pub(super) fn ask_facets<T>(simple_type: &SimpleType, literal: &str, below: Result<T, Error>) -> Result<T, Error> {
    match below {
        Err(error) if !error.is_open() => Err(error),
        below => match simple_type.facets().check_literal(literal) {
            Ok(()) if below.is_err() => ask_facets_of_form(simple_type, literal).and(below),
            Ok(()) => below,
            Err(cause) => Err(Error::because(ErrorKind::Facet, simple_type, cause)),
        },
    }
}

/// Asks the facets of a definition for which the form of a literal says enough about its value.
fn ask_facets_of_form(simple_type: &SimpleType, literal: &str) -> Result<(), Error> {
    let answer = simple_type.facets().check_form(literal);
    answer.map_err(|facet| Error::because(ErrorKind::Facet, simple_type, facet))
}
