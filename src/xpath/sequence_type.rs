//! The types of sequences, and whether a sequence matches one (XPath 2.0 sections 2.5.3 and 2.5.4).

use crate::{
    Datatype,
    xpath::{
        item::{AtomicType, Item},
        sequence::Sequence,
    },
};

/// A `SequenceType` (production 50).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SequenceType {
    /// `empty-sequence()`.
    Empty,
    /// Items of one type, as many as the occurrence indicator allows.
    Items(ItemType, Occurrence),
}

/// An `ItemType` (production 52), or `numeric`, which only the signatures of functions have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ItemType {
    /// `item()`.
    Any,
    /// Any kind test. It matches no item, because every item is atomic.
    Node,
    /// This atomic type, including the types that are derived from it.
    Atomic(AtomicType),
    /// `numeric`, which stands for `xs:decimal`, `xs:float` and `xs:double` in the signature of a function.
    Numeric,
}

/// The number of items that a sequence type allows, by its `OccurrenceIndicator` (production 51).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Occurrence {
    /// Exactly one item. The type has no indicator.
    One,
    /// At most one item, which is `?`.
    ZeroOrOne,
    /// Any number of items, which is `*`.
    ZeroOrMore,
    /// At least one item, which is `+`.
    OneOrMore,
}

impl Occurrence {
    /// Whether a sequence of this length is allowed.
    pub(super) fn allows(self, length: u128) -> bool {
        match self {
            Occurrence::One => length == 1,
            Occurrence::ZeroOrOne => length <= 1,
            Occurrence::ZeroOrMore => true,
            Occurrence::OneOrMore => length >= 1,
        }
    }
}

impl ItemType {
    /// `xs:anyAtomicType`.
    pub(super) const ANY_ATOMIC: ItemType = ItemType::of(Datatype::AnyAtomicType);

    /// The item type for a built-in datatype whose values are atomic.
    pub(super) const fn of(datatype: Datatype) -> ItemType {
        ItemType::Atomic(AtomicType::BuiltIn(datatype))
    }

    /// Whether the type matches every item. Every item is atomic, so `xs:anyAtomicType` does as well.
    pub(super) fn is_any(self) -> bool {
        self == ItemType::Any || self == ItemType::ANY_ATOMIC
    }

    /// Whether the type matches this item.
    pub(super) fn matches(self, item: &Item<'_>) -> bool {
        match self {
            ItemType::Any => true,
            ItemType::Node => false,
            ItemType::Atomic(expected) => item.atomic_type().is(expected),
            ItemType::Numeric => item.atomic_type().is_numeric(),
        }
    }
}

impl SequenceType {
    /// The type for exactly one item, which is `T`.
    pub(super) const fn one(item_type: ItemType) -> SequenceType {
        SequenceType::Items(item_type, Occurrence::One)
    }

    /// The type for at most one item, which is `T?`.
    pub(super) const fn optional(item_type: ItemType) -> SequenceType {
        SequenceType::Items(item_type, Occurrence::ZeroOrOne)
    }

    /// The type for any number of items, which is `T*`.
    pub(super) const fn any(item_type: ItemType) -> SequenceType {
        SequenceType::Items(item_type, Occurrence::ZeroOrMore)
    }

    /// Whether the type matches the sequence.
    pub(super) fn matches(self, sequence: &Sequence<'_>) -> bool {
        match self {
            SequenceType::Empty => sequence.is_empty(),
            SequenceType::Items(item_type, occurrence) => {
                occurrence.allows(sequence.len())
                    && match sequence {
                        // All items of a range have the same type, so the first one is enough.
                        Sequence::Range(_) => sequence.iter().take(1).all(|item| item_type.matches(&item)),
                        Sequence::AtMostOne(_) | Sequence::Values(_) | Sequence::Borrowed(_) | Sequence::Owned(_) => {
                            item_type.is_any() || sequence.iter().all(|item| item_type.matches(&item))
                        }
                    }
            }
        }
    }
}
