//! The place in a literal that an [`Error`](crate::Error) names, with what led to the refusal there.

use crate::{error::cause::Cause, scan::fault::Fault};
use alloc::boxed::Box;
use core::ops::Range;

/// Where in a literal the fault is, and what led to the refusal.
///
/// The two stand together, because the place needs no memory of its own beside a [`Fault`]. An error takes at most 40 bytes
/// so, and only one of a list allocates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// No single place is at fault. The cause is `None` where the kind of the error says it all.
    Nowhere(Option<Cause>),
    /// The byte at which the grammar goes no further.
    Byte(Fault),
    /// The item of a list that is refused.
    Item(Box<RefusedItem>),
}

/// The item of a list that is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RefusedItem {
    /// The bytes of the literal of the list that are the item.
    item: Range<usize>,
    /// The byte offset of the fault in the literal of the list. `None` when no single place in the item is at fault.
    position: Option<usize>,
    /// What led to the refusal.
    cause: Option<Cause>,
}

impl Place {
    /// What led to the refusal.
    pub(super) fn cause(&self) -> Option<Cause> {
        match self {
            Place::Nowhere(cause) => *cause,
            Place::Byte(fault) => Some(Cause::Grammar(fault.reason)),
            Place::Item(refused) => refused.cause,
        }
    }

    /// The same place where the error names another datatype than the one whose pattern or assertion refused.
    pub(super) fn without_index(self) -> Place {
        match self {
            Place::Nowhere(cause) => Place::Nowhere(cause.map(Cause::without_index)),
            Place::Byte(fault) => Place::Byte(fault),
            Place::Item(mut refused) => {
                refused.cause = refused.cause.map(Cause::without_index);
                Place::Item(refused)
            }
        }
    }

    /// The byte offset of the fault in the literal.
    pub(super) fn position(&self) -> Option<usize> {
        match self {
            Place::Nowhere(_) => None,
            Place::Byte(fault) => Some(fault.position),
            Place::Item(refused) => refused.position,
        }
    }

    /// The bytes of the refused item of a list.
    pub(super) fn item(&self) -> Option<Range<usize>> {
        match self {
            Place::Nowhere(_) | Place::Byte(_) => None,
            Place::Item(refused) => Some(refused.item.clone()),
        }
    }

    /// The same place in the literal of a list, for one in the item that has these bytes there.
    pub(super) fn in_item(&self, item: Range<usize>) -> Place {
        Place::Item(Box::new(RefusedItem {
            position: self.position().map(|position| item.start + position),
            item,
            cause: self.cause(),
        }))
    }
}
