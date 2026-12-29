//! The search for the member types of the items of a list.

use crate::{
    Datatype,
    Error,
    SimpleType,
    Value,
    assess::{
        entity::EntityCheck,
        text::read_text,
        value::{self, Question, Search, TextItems, check_facets, find_by_text},
    },
    error::{
        ErrorKind,
        cause::{Cause, Index, Requirement},
    },
    facet::FacetKind,
    scan::fault::Expected,
    simple_type::{Definition, component::Component},
    value::assessed::Members,
    xml_chars::WHITE_SPACE,
};
use alloc::{boxed::Box, vec::Vec};
use core::slice;

/// The search in a list, which gives one candidate. Each item has the first member type that has it.
#[inline(never)]
pub(super) fn find(
    simple_type: &SimpleType,
    component: &Component,
    item_type: &SimpleType,
    question: Question<'_>,
    search: &mut Search<'_>,
) -> Result<(), Error> {
    if question.items.is_empty() && !component.has_empty_list() {
        return Err(Error::because(ErrorKind::ValueSpace, simple_type, Expected::Item));
    }
    let (members, doubt) = members_of_items(simple_type, item_type, question)?;
    let answer = check_facets(simple_type, question, members.as_deref()).and_then(|()| search.try_candidate(members));
    // An assertion of the list, or of a union around it, can give another answer when an item has another member type. There are
    // too many combinations to try them.
    let is_asserted = |error: &Error| error.is_violation() && error.facet() == Some(FacetKind::Assertions);
    match answer {
        Ok(()) => doubt.map_or(Ok(()), Err),
        Err(error) if is_asserted(&error) && has_other_member_types(item_type, question) => {
            let cause = Cause::OtherMemberType(Index::new(error.facet_index()));
            Err(doubt.unwrap_or_else(|| Error::because(ErrorKind::NoCanonicalForm, error.simple_type(), cause)))
        }
        Err(error) => Err(error),
    }
}

/// The member type that has each item of a list. When one item is refused and the crate cannot decide about another one, the
/// refusal is the answer.
///
/// The error beside the member types is there when another member type may be the one that reads the text of an item. The list is
/// in the value space for certain only without it.
fn members_of_items(simple_type: &SimpleType, item_type: &SimpleType, question: Question<'_>) -> Result<(Option<Box<Members>>, Option<Error>), Error> {
    let (mut item_types, mut doubt, mut undecided) = (Vec::new(), None, None);
    for item in question.items {
        if !can_be_item(item) {
            return Err(Error::because(ErrorKind::ValueSpace, simple_type, Requirement::Item));
        }
        let mut found = None;
        // An assertion below can leave the answer open after a candidate was accepted. The next candidate takes its place then.
        let mut keep = |members: Option<Box<Members>>| {
            found = Some(members);
            Ok(())
        };
        let answer = find_for_item(item_type, question.of_item(item, item_type), &mut Search::until(&mut keep));
        match answer {
            Ok(()) => {}
            Err(error) if error.is_violation() => return Err(error.without_place()),
            Err(error) if found.is_some() => {
                doubt.get_or_insert(error);
            }
            Err(error) => {
                undecided.get_or_insert(error);
            }
        }
        item_types.extend(found.flatten().map(|members| members.member_type));
    }
    match undecided {
        Some(error) => Err(error),
        None => Ok((Members::of_list(simple_type, item_types), doubt)),
    }
}

/// The search for one item, where an assertion can be around the item.
fn find_for_item(item_type: &SimpleType, question: Question<'_>, search: &mut Search<'_>) -> Result<(), Error> {
    match (question.text_items, item_type.definition()) {
        (TextItems::FirstReader, Definition::Made(component)) => find_by_text(item_type, component, question, search),
        (TextItems::FirstReader | TextItems::AnyMember, _) => value::find(item_type, question, search),
    }
}

/// Whether an assertion could see one of the items under another member type of the item type, as far as that is known.
fn has_other_member_types(item_type: &SimpleType, question: Question<'_>) -> bool {
    // An assertion sees a text only under the member type that reads it first.
    let has_reader = |item: &Value| matches!(read_text(item_type, slice::from_ref(item), question.environment), Ok(Some(_)));
    question.items.iter().filter(|item| !has_reader(item)).any(|item| {
        let mut is_second = false;
        let mut refuse_first = |_| {
            if is_second {
                return Ok(());
            }
            is_second = true;
            Err(Error::new(ErrorKind::ValueSpace, item_type))
        };
        let answer = value::find(item_type, question.of_item(item, item_type), &mut Search::until(&mut refuse_first));
        answer.map_or_else(|error| !error.is_violation(), |()| true)
    })
}

impl<'a> Question<'a> {
    /// The same question about one item of a list with this item type.
    fn of_item(self, item: &'a Value, item_type: &SimpleType) -> Question<'a> {
        // The list asks itself whether an entity is declared, after its facets, because they can refuse a name for certain.
        let is_asked_by_the_list = item_type.nearest_built_in() == Datatype::Entity;
        let environment = if is_asked_by_the_list {
            self.environment.call.accepting(EntityCheck::AnyName)
        } else {
            self.environment
        };
        Question {
            items: slice::from_ref(item),
            environment,
            ..self
        }
    }
}

/// Whether some literal of the value can be an item of a list, which is not empty and has no whitespace (XSD 1.1 Part 2 section
/// 2.4.1.2).
///
/// Every value except a text and octets has such a literal.
fn can_be_item(atomic: &Value) -> bool {
    let is_word = |text: &str| !text.is_empty() && !text.contains(WHITE_SPACE);
    match atomic {
        Value::String(text) => is_word(text),
        Value::AnyUri(text) => is_word(text),
        Value::HexBinary(octets) => !octets.is_empty(),
        Value::Base64Binary(octets) => !octets.is_empty(),
        Value::Boolean(_)
        | Value::Decimal(_)
        | Value::Float(_)
        | Value::Double(_)
        | Value::Duration(_)
        | Value::DateTime(_)
        | Value::Time(_)
        | Value::Date(_)
        | Value::GYearMonth(_)
        | Value::GYear(_)
        | Value::GMonthDay(_)
        | Value::GDay(_)
        | Value::GMonth(_)
        | Value::QName(_)
        | Value::Notation(_) => true,
        Value::List(_) => false,
    }
}
