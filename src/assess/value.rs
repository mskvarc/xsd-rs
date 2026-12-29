//! Whether a value is in the value space of a datatype, and by which member types.
//!
//! - [`check_value`] says whether the datatype has the value.
//! - [`members_of`] gives the member types that have it.
//!
//! Several member types of a union can have one value, and a facet of the union can accept the value under one of them and refuse
//! it under another one. An assertion sees the member type, and a pattern sees the text that the member type writes. So this is
//! a search with backtracking, which [`find`] does. It goes from the union down to a member type that has the value. That is a
//! candidate. Then the facets of each union around it are asked, from the innermost one to the outermost one. When one of them
//! refuses the candidate, the search goes on with the next member type.

use crate::{
    Datatype,
    Error,
    SimpleType,
    Value,
    assess::{
        call::{Call, Environment},
        entity::{EntityCheck, check_declared},
        text::{check_text, has_one_literal, read_text},
    },
    error::{ErrorKind, cause::Requirement},
    scan::fault::Expected,
    simple_type::{
        Definition,
        component::{Component, Structure},
    },
    value::{
        assessed::{Assessed, Members},
        built_in,
    },
};
use alloc::boxed::Box;
use core::{cell::OnceCell, iter};

mod list;

/// What is asked about a value.
#[derive(Clone, Copy)]
pub(super) struct Question<'a> {
    /// The items of the value, or the atomic value alone.
    pub(super) items: &'a [Value],
    /// The context, the clock, and which names of entities are accepted.
    pub(super) environment: Environment<'a>,
    /// Which member type of a union is wanted.
    wanted: Wanted,
    /// Which member type an item of a list has when it is a text.
    text_items: TextItems,
}

/// Which member type of a union is wanted.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Wanted {
    /// Any one that has the value for certain. One that cannot decide is skipped.
    Any,
    /// The first one that has the value. When an earlier one cannot decide, the answer is not known.
    First,
}

/// Which member type of a union has an item of a list that is a text.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TextItems {
    /// Any one that has the value, because no assertion asks which one it is.
    AnyMember,
    /// The one that reads the text first, because an assertion of the list or of a union around it sees that one. The list is
    /// written item by item (XSD 1.1 Part 2 section 4.3.13.3), so the other items change nothing.
    FirstReader,
}

/// A search for member types that have a value, with the unions around the place that it has reached.
///
/// The unions are linked, and a loop asks their facets. So a candidate below many unions takes no more of the stack than one below
/// a single union, and an assertion of the outermost union can use as much of the stack as one of the innermost.
struct Search<'a> {
    /// The innermost union around the datatype that is asked. `None` where there is none, and for the item type of a list.
    around: Option<&'a Enclosing<'a>>,
    /// Takes a candidate that all facets accept. When it returns an error, the search goes on.
    accept: &'a mut Accept<'a>,
}

/// The function that takes a candidate.
type Accept<'a> = dyn FnMut(Option<Box<Members>>) -> Result<(), Error> + 'a;

/// A union around the datatype that is asked.
struct Enclosing<'a> {
    /// The union.
    union: &'a SimpleType,
    /// What the union is asked.
    question: Question<'a>,
    /// The member type of the union that is tried.
    member_type: &'a SimpleType,
    /// The first error for a candidate of this union, from its own facets or from what is around it.
    refusal: &'a OnceCell<Error>,
    /// The next union around this one.
    around: Option<&'a Enclosing<'a>>,
}

impl<'a> Question<'a> {
    /// Whether the value with these items is in the value space, by any member type.
    pub(super) fn of_membership(items: &'a [Value], environment: Environment<'a>) -> Question<'a> {
        Question {
            items,
            environment,
            wanted: Wanted::Any,
            text_items: TextItems::AnyMember,
        }
    }

    /// Which member type writes the value with these items. That is the first one that has it, and no declaration of an entity
    /// changes the text.
    pub(super) fn of_writer(items: &'a [Value], call: &'a Call<'a>) -> Question<'a> {
        Question {
            wanted: Wanted::First,
            ..Question::of_membership(items, call.accepting(EntityCheck::AnyName))
        }
    }

    /// Checks that each item is declared when it is the name of an entity, where that is asked.
    fn check_entities(self, atomic_type: Datatype) -> Result<(), Error> {
        if atomic_type == Datatype::Entity && self.environment.entities == EntityCheck::Declared {
            check_declared(self.items, self.environment.context())
        } else {
            Ok(())
        }
    }
}

impl<'a> Search<'a> {
    /// A search that gives each candidate to `accept`, until that takes one.
    fn until(accept: &'a mut Accept<'a>) -> Search<'a> {
        Search { around: None, accept }
    }

    /// Asks the facets of each union around about a candidate, and then the function that takes it.
    fn try_candidate(&mut self, mut members: Option<Box<Members>>) -> Result<(), Error> {
        let innermost = self.around;
        let unions = || iter::successors(innermost, |enclosing| enclosing.around);
        for (index, enclosing) in unions().enumerate() {
            members = Members::in_union(members, enclosing.member_type);
            let answer = check_facets(enclosing.union, enclosing.question, members.as_deref());
            answer.inspect_err(|error| unions().take(index + 1).for_each(|enclosing| enclosing.keep_refusal(error)))?;
        }
        (self.accept)(members).inspect_err(|error| unions().for_each(|enclosing| enclosing.keep_refusal(error)))
    }
}

impl Enclosing<'_> {
    /// Keeps the first error that says that a candidate is refused.
    fn keep_refusal(&self, error: &Error) {
        if error.is_violation() {
            self.refusal.get_or_init(|| error.clone());
        }
    }
}

/// Checks that the value with these items is in the value space of a datatype.
///
/// # Errors
///
/// Returns [`ValueSpace`](ErrorKind::ValueSpace) for a value outside the datatype. The error names the item type where an item of
/// a list is refused. Returns an error that is not a violation when the crate cannot decide.
pub(crate) fn check_value(simple_type: &SimpleType, items: &[Value], environment: Environment<'_>) -> Result<(), Error> {
    let question = Question::of_membership(items, environment);
    find(simple_type, question, &mut Search::until(&mut |_| Ok(())))
}

/// The member types that have a value. `None` where no union is part of the datatype.
///
/// # Errors
///
/// As [`check_value`].
pub(super) fn members_of(simple_type: &SimpleType, question: Question<'_>) -> Result<Option<Box<Members>>, Error> {
    let mut found = None;
    let mut keep = |members| {
        found = members;
        Ok(())
    };
    find(simple_type, question, &mut Search::until(&mut keep))?;
    Ok(found)
}

/// Looks for the member types that have the value, and tries each candidate until the search accepts one. A datatype without a
/// union in it gives one candidate at most.
///
/// Unions call this for their member types, so each level of unions takes from the stack what this function needs. What a
/// restriction, a list and an assertion need stands in functions of their own.
///
/// # Errors
///
/// Returns [`ValueSpace`](ErrorKind::ValueSpace) when no candidate is left, and an error that is not a violation when the crate
/// cannot decide.
fn find(simple_type: &SimpleType, question: Question<'_>, search: &mut Search<'_>) -> Result<(), Error> {
    match simple_type.definition() {
        Definition::BuiltIn(datatype) => check_built_in(*datatype, question)?,
        Definition::ListOf(item_type) => check_items_of_built_in(*item_type, question)?,
        // Without an assertion nobody asks which member type reads a text first.
        Definition::Made(component) if component.facets().has_assertions() => {
            return find_by_text(simple_type, component, question, search);
        }
        Definition::Made(component) => return find_in_structure(simple_type, component, question, search),
    }
    search.try_candidate(None)
}

/// Checks the items of a value against a built-in datatype.
fn check_built_in(datatype: Datatype, question: Question<'_>) -> Result<(), Error> {
    match (datatype.item_type(), question.items) {
        _ if datatype == Datatype::AnySimpleType => Ok(()),
        (None, [atomic]) => {
            built_in::check_value(datatype, atomic)?;
            question.check_entities(datatype)
        }
        (None, [..]) => Err(Error::because(ErrorKind::ValueSpace, datatype, Requirement::OneItem)),
        (Some(_), []) => Err(Error::because(ErrorKind::ValueSpace, datatype, Expected::Item)),
        (Some(item_type), [..]) => check_items_of_built_in(item_type, question),
    }
}

/// Checks each item of a value against a built-in item type.
fn check_items_of_built_in(item_type: Datatype, question: Question<'_>) -> Result<(), Error> {
    let mut checks = question.items.iter().map(|item| built_in::check_value(item_type, item));
    checks.try_for_each(|check| check).map_err(Error::without_place)?;
    question.check_entities(item_type)
}

/// The search in a definition with an assertion on it or around it. An assertion sees the member type that reads the text of the
/// value first, so that one is the only candidate where there is one.
fn find_by_text(simple_type: &SimpleType, component: &Component, question: Question<'_>, search: &mut Search<'_>) -> Result<(), Error> {
    let question = Question {
        text_items: TextItems::FirstReader,
        ..question
    };
    let undecided = match read_text(simple_type, question.items, question.environment) {
        Ok(Some(reading)) => {
            check_facets(simple_type, question, reading.members.as_deref())?;
            return search.try_candidate(reading.members);
        }
        Ok(None) => None,
        Err(error) => Some(error),
    };
    find_in_structure(simple_type, component, question, search)?;
    // The member type that cannot decide may be the one that reads the text, and the assertion may refuse it.
    undecided.map_or(Ok(()), Err)
}

/// The search in a definition, by what its values are made of.
fn find_in_structure(simple_type: &SimpleType, component: &Component, question: Question<'_>, search: &mut Search<'_>) -> Result<(), Error> {
    match component.structure() {
        Structure::Atomic(datatype) => find_in_restriction(simple_type, *datatype, question, search),
        Structure::List(item_type) => list::find(simple_type, component, item_type, question, search),
        Structure::Union(member_types) => find_in_union(simple_type, member_types, question, search),
    }
}

/// The search in a restriction of a built-in atomic datatype, which is one candidate itself.
fn find_in_restriction(simple_type: &SimpleType, datatype: Datatype, question: Question<'_>, search: &mut Search<'_>) -> Result<(), Error> {
    let [atomic] = question.items else {
        return Err(Error::because(ErrorKind::ValueSpace, simple_type, Requirement::OneItem));
    };
    built_in::check_value(datatype, atomic).map_err(|error| error.named(simple_type))?;
    check_facets(simple_type, question, None)?;
    search.try_candidate(None)
}

/// The search in a union, one member type after the other.
fn find_in_union(simple_type: &SimpleType, member_types: &[SimpleType], question: Question<'_>, search: &mut Search<'_>) -> Result<(), Error> {
    let question = Question {
        environment: question.environment.in_union(),
        ..question
    };
    let (mut undecided, refusal) = (None, OnceCell::new());
    for member_type in member_types {
        let enclosing = Enclosing {
            union: simple_type,
            question,
            member_type,
            refusal: &refusal,
            around: search.around,
        };
        let mut search = Search {
            around: Some(&enclosing),
            accept: &mut *search.accept,
        };
        match find(member_type, question, &mut search) {
            Ok(()) => return Ok(()),
            Err(error) if error.is_violation() => {}
            Err(error) if question.wanted == Wanted::First => return Err(error),
            Err(error) => {
                undecided.get_or_insert(error);
            }
        }
    }
    // The error of a member type itself says nothing about the union, because another one could have had the value.
    Err(undecided
        .or(refusal.into_inner())
        .unwrap_or_else(|| Error::new(ErrorKind::ValueSpace, simple_type)))
}

/// Checks a value against the facets of a definition. `members` are the member types of the candidate.
fn check_facets(simple_type: &SimpleType, question: Question<'_>, members: Option<&Members>) -> Result<(), Error> {
    let assessed = Assessed::new(question.items, simple_type, members);
    let check_by_value = || {
        let answer = simple_type.facets().check_value(assessed, question.environment.call);
        answer.map_err(|error| error.violation_as(ErrorKind::ValueSpace))
    };
    // A text has one literal alone, so a pattern that refuses it decides, and it is asked first as for a literal. For any other
    // value the pattern leaves the answer open, and the other facets can still refuse the value.
    if has_one_literal(question.items) {
        check_text(assessed)?;
        check_by_value()?;
    } else {
        check_by_value()?;
        check_text(assessed)?;
    }
    let atomic_type = simple_type.item_handle().unwrap_or(simple_type);
    question
        .check_entities(atomic_type.nearest_built_in())
        .map_err(|error| error.named(atomic_type))
}

#[cfg(test)]
mod tests;
