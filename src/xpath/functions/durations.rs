//! The functions that return a component of a duration (XQuery 1.0 and XPath 2.0 Functions and Operators sections 10.5.1 to
//! 10.5.6).

use crate::{
    Datatype,
    Value,
    temporal::Duration,
    xpath::{
        functions::{Function, one},
        item::{AtomicType, Item},
        sequence::Sequence,
        sequence_type::{ItemType, SequenceType},
    },
};

/// `xs:duration?`.
const OPTIONAL_DURATION: SequenceType = SequenceType::optional(ItemType::of(Datatype::Duration));

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    one("years-from-duration", [OPTIONAL_DURATION], |_, argument| {
        Ok(integer(&argument, Duration::years))
    }),
    one("months-from-duration", [OPTIONAL_DURATION], |_, argument| {
        Ok(integer(&argument, Duration::months))
    }),
    one("days-from-duration", [OPTIONAL_DURATION], |_, argument| Ok(integer(&argument, Duration::days))),
    one("hours-from-duration", [OPTIONAL_DURATION], |_, argument| {
        Ok(integer(&argument, Duration::hours))
    }),
    one("minutes-from-duration", [OPTIONAL_DURATION], |_, argument| {
        Ok(integer(&argument, Duration::minutes))
    }),
    one("seconds-from-duration", [OPTIONAL_DURATION], |_, argument| Ok(seconds(&argument))),
];

/// The duration of an argument. `None` for the empty sequence.
fn duration(argument: &Sequence<'_>) -> Option<Duration> {
    let item = argument.iter().next()?;
    if let Value::Duration(duration) = item.value() {
        Some(*duration)
    } else {
        None
    }
}

/// A component as an `xs:integer`. The empty sequence stays empty.
fn integer<'a>(argument: &Sequence<'_>, component: impl FnOnce(Duration) -> i128) -> Sequence<'a> {
    duration(argument).map_or(Sequence::EMPTY, |duration| Item::integer(component(duration).into()).into())
}

/// The seconds with their fraction, as an `xs:decimal`. The empty sequence stays empty.
fn seconds<'a>(argument: &Sequence<'_>) -> Sequence<'a> {
    duration(argument).map_or(Sequence::EMPTY, |duration| Item::new(duration.seconds(), AtomicType::DECIMAL).into())
}
