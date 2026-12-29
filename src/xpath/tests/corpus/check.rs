//! Evaluates a vector and compares the outcome with the expected one.

use super::reader::{Outcome, Subject};
use crate::{
    Context,
    Datatype,
    temporal::{Time, TimezoneOffset},
    xpath::{
        clock::Clock,
        item::{AtomicType, Item},
        tests::outcome::{compiled, evaluated, text},
    },
};
use std::{format, string::String, vec::Vec};

/// The prefixes that are in scope of every vector.
const PREFIXES: [(&str, &str); 7] = [
    ("eg", "http://www.example.com/ns/"),
    ("err", "http://www.w3.org/2005/xqt-errors"),
    ("fn", "http://www.w3.org/2005/xpath-functions"),
    ("tst", "http://xpath.test/ns"),
    ("xml", "http://www.w3.org/XML/1998/namespace"),
    ("xs", "http://www.w3.org/2001/XMLSchema"),
    ("xsi", "http://www.w3.org/2001/XMLSchema-instance"),
];

/// Whether a code is one of the standard, such as `FORG0001`, and not the name of a limit.
fn is_standard(code: &str) -> bool {
    code.len() == 8 && code.trim_end_matches(|character: char| character.is_ascii_digit()).len() == 4
}

/// The offset that a literal ends with.
fn offset(text: &str) -> TimezoneOffset {
    let time: Time = format!("00:00:00{text}").parse().unwrap();
    time.timezone_offset().unwrap()
}

/// The context in which an expression is evaluated.
fn context(subject: &Subject) -> Context<'static> {
    let names = PREFIXES
        .iter()
        .filter(|(prefix, _)| *prefix != "xml")
        .fold(Context::new(), |context, (prefix, name)| context.namespace(prefix, name));
    names.implicit_timezone(subject.timezone.as_deref().map_or(TimezoneOffset::UTC, offset))
}

/// Whether an item has this datatype and the value of this literal.
fn is_item(item: &Item<'_>, datatype: &str, literal: &str, context: &Context<'_>) -> bool {
    let atomic_type = item.atomic_type();
    let read = |datatype: Datatype| match datatype.parse_in(literal, context) {
        Ok(value) if value.primitive().is_some() => value,
        other => panic!("{literal:?} is no {datatype}: {other:?}"),
    };
    if datatype == "text" {
        let texts = [AtomicType::STRING, AtomicType::ANY_URI, AtomicType::UntypedAtomic];
        return texts.iter().any(|text| atomic_type.is(*text)) && text(item) == literal;
    }
    let AtomicType::BuiltIn(found) = atomic_type else {
        return datatype == "untypedAtomic" && text(item) == literal;
    };
    if datatype == "number" {
        // A source that names no datatype does not distinguish the two zeros either.
        let number = [Datatype::Float, Datatype::Double, Datatype::Decimal]
            .into_iter()
            .find(|number| atomic_type.is(AtomicType::BuiltIn(*number)));
        let expected = number.and_then(|number| number.parse(literal).ok());
        return expected.is_some_and(|value| *item.value() == value || item.value().identical(&value));
    }
    Datatype::from_name(datatype) == Some(found) && item.value().identical(&read(found))
}

/// Evaluates an expression and describes the difference to the expected outcome. `None` when there is none.
pub(super) fn difference(subject: &Subject, expected: &Outcome) -> Option<String> {
    let context = context(subject);
    let clock = Clock::new(&context);
    let base_uri = subject.base_uri.as_deref();
    let sources = subject
        .variables
        .values()
        .map(|source| compiled(source, &context, base_uri, &[]).unwrap())
        .collect::<Vec<_>>();
    let values = sources.iter().map(|source| evaluated(source, &[], &clock).unwrap()).collect::<Vec<_>>();
    let names = subject.variables.keys().map(String::as_str).collect::<Vec<_>>();
    let expression = compiled(&subject.expression, &context, base_uri, &names);
    let found = expression
        .as_ref()
        .map_err(String::clone)
        .and_then(|expression| evaluated(expression, &values, &clock));
    let is_expected = match (&found, expected) {
        (Ok(found), Outcome::Items(items)) => {
            let are_equal = || {
                found
                    .iter()
                    .zip(items)
                    .all(|(item, (datatype, literal))| is_item(&item, datatype, literal, &context))
            };
            found.len() == items.len() as u128 && are_equal()
        }
        (Err(code), Outcome::Error(codes)) if codes.is_empty() => is_standard(code),
        (Err(code), Outcome::Error(codes)) => codes.contains(code),
        (Ok(_), Outcome::Error(_)) | (Err(_), Outcome::Items(_)) => false,
    };
    let shown = || match found {
        Ok(found) => {
            let items = found.iter().map(|item| format!("{:?} {:?}", item.atomic_type(), text(&item)));
            format!("({})", items.collect::<Vec<_>>().join(", "))
        }
        Err(code) => code,
    };
    (!is_expected).then(|| format!("{} gives {} in place of {expected:?}", subject.expression, shown()))
}
