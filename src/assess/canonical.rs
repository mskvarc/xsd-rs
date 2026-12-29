//! The canonical representation of literals and values (XSD 1.1 Part 2 section 2.3.1).

use crate::{
    Datatype,
    Error,
    SimpleType,
    Value,
    assess::{
        call::Call,
        entity::EntityCheck,
        literal::{Reading, assess, check, read},
        text::text_of,
        value::{Question, check_value, members_of},
    },
    definition::Assessment,
    error::ErrorKind,
    facet::Variety,
    simple_type::Definition,
    value::{
        assessed::{Assessed, Members},
        built_in,
    },
};
use alloc::{borrow::Cow, boxed::Box, string::String};

/// The canonical spelling of a literal.
#[inline]
pub(crate) fn canonicalize<'l>(simple_type: &SimpleType, literal: &'l str, call: &Call<'_>) -> Result<Cow<'l, str>, Error> {
    match simple_type.definition() {
        Definition::BuiltIn(datatype) => built_in::canonicalize(*datatype, literal),
        // This is the list below a built-in one. Its items are names, and a name is its own canonical representation.
        Definition::ListOf(_) => check(simple_type, literal, call.accepting(EntityCheck::AnyName)).map(|()| Cow::Borrowed(literal)),
        Definition::Made(_) => canonicalize_by_value(simple_type, literal, call),
    }
}

/// The canonical spelling of a literal of a datatype that a caller defined.
fn canonicalize_by_value<'l>(simple_type: &SimpleType, literal: &'l str, call: &Call<'_>) -> Result<Cow<'l, str>, Error> {
    let environment = call.accepting(EntityCheck::AnyName);
    let reading = assess(simple_type, literal, environment)?;
    let text = if reading.members.is_some() {
        canonical_text(simple_type, &reading.value, call)?
    } else {
        text_of(reading.as_assessed(simple_type))?
    };
    if text == literal {
        return Ok(Cow::Borrowed(literal));
    }
    if simple_type.variety() == Some(Variety::List) && reading.members.is_none() {
        // A pattern of the item type can refuse the text of an item, as one of the list can refuse the whole.
        check_value(simple_type, reading.value.items(), environment)?;
    } else if let Err(cause) = simple_type.facets().check_literal(&text) {
        return Err(Error::because(ErrorKind::NoCanonicalForm, simple_type, cause));
    }
    Ok(Cow::Owned(text))
}

/// The canonical representation of a value. In a union the first member type that has the value writes it (XSD 1.1 Part 2 section
/// 2.4.1.3).
pub(crate) fn canonical_text(simple_type: &SimpleType, value: &Value, call: &Call<'_>) -> Result<String, Error> {
    let members = members_of(simple_type, Question::of_writer(value.items(), call))?;
    if simple_type.built_in().is_some_and(Datatype::is_special) {
        return Err(Error::new(ErrorKind::NoCanonicalForm, simple_type));
    }
    let text = text_of(Assessed::new(value.items(), simple_type, members.as_deref()))?;
    if members.is_some() {
        // An earlier member type can read the text as another value, which a facet of the union refuses.
        check(simple_type, &text, call.accepting(EntityCheck::AnyName)).map_err(|error| {
            if error.is_violation() {
                error.named(simple_type).without_place().with_kind(ErrorKind::NoCanonicalForm)
            } else {
                error
            }
        })?;
    }
    Ok(text)
}

/// The value of a literal with the member types that write it.
#[inline]
pub(crate) fn assess_to_write(simple_type: &SimpleType, literal: &str, call: &Call<'_>) -> Result<Assessment, Error> {
    let environment = call.accepting(EntityCheck::Declared);
    if let Definition::BuiltIn(_) = simple_type.definition() {
        // No union is part of it. Without the detour through `Reading` the value is moved less often.
        return read(simple_type, literal, environment).map(|value| Assessment::new(value, simple_type.clone(), None));
    }
    let Reading { value, members } = assess(simple_type, literal, environment)?;
    let writers = writers_of(simple_type, &value, members, call);
    Ok(Assessment::new(value, simple_type.clone(), writers))
}

/// A value with the member types that write it, or the error of a value outside the datatype.
pub(crate) fn assess_value_to_write(simple_type: SimpleType, value: Value, call: &Call<'_>) -> Result<Assessment, Error> {
    let members = members_of(&simple_type, Question::of_membership(value.items(), call.accepting(EntityCheck::Declared)))?;
    let writers = writers_of(&simple_type, &value, members, call);
    Ok(Assessment::new(value, simple_type, writers))
}

/// The member types that write a value, where `members` are some that have it. `None` where no union is part of the datatype.
///
/// The first member type that has the value writes it, and that one can refuse the literal that gave the value. When an earlier
/// member type cannot decide whether it has the value, `members` write it.
fn writers_of(simple_type: &SimpleType, value: &Value, members: Option<Box<Members>>, call: &Call<'_>) -> Option<Box<Members>> {
    let members = members?;
    let writers = members_of(simple_type, Question::of_writer(value.items(), call));
    writers.ok().flatten().or(Some(members))
}
