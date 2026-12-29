//! Sequences of items, which are the values of expressions.

use crate::{
    Value,
    numeric::Decimal,
    value::assessed::Assessed,
    xpath::{error_code::ErrorCode, failure::Failure, item::Item},
};
use alloc::vec::{self, Vec};
use core::{mem, ops::Range, slice::Iter};

/// A sequence of items (XPath 2.0 section 2).
///
/// Most sequences have one item, and many others are never stored as a whole. So each variant stores as little as it can, and
/// only [`Owned`](Sequence::Owned) needs memory for its items.
#[derive(Clone, Debug)]
pub(crate) enum Sequence<'a> {
    /// The empty sequence, or a single item.
    AtMostOne(Option<Item<'a>>),
    /// Consecutive integers, from an expression such as `1 to 9`. An item is computed when it is read.
    Range(IntegerRange),
    /// Items of the value that an assertion checks. They are borrowed.
    Values(Values<'a>),
    /// Items that another sequence owns.
    Borrowed(&'a [Item<'a>]),
    /// Any number of items that the sequence owns.
    Owned(Vec<Item<'a>>),
}

/// Consecutive items of the value that an assertion checks.
#[derive(Clone, Debug)]
pub(crate) struct Values<'a> {
    /// The whole value, with the datatypes of its items.
    value: Assessed<'a>,
    /// The positions of the items in the whole value, counted from 0.
    positions: Range<usize>,
}

impl<'a> Values<'a> {
    /// The value of the item at a position, counted from 0. Also returns the position of the item in the whole value.
    fn atomic(&self, index: usize) -> Option<(usize, &'a Value)> {
        let position = self.positions.start.checked_add(index).filter(|position| *position < self.positions.end)?;
        Some((position, self.value.items().get(position)?))
    }

    /// The item at a position, counted from 0. Its type is the built-in datatype that is nearest to its datatype in the
    /// schema (XSD 1.1 Part 2 section 4.3.13.3).
    fn get(&self, index: usize) -> Option<Item<'a>> {
        let (position, atomic) = self.atomic(index)?;
        let simple_type = self.value.item_type(position).unwrap_or(self.value.member_type());
        Some(Item::borrowed(atomic, simple_type.nearest_built_in()))
    }

    /// The items at these positions, counted from 0. Positions after the last item are ignored.
    fn slice(&self, positions: Range<usize>) -> Values<'a> {
        let place = |position: usize| self.positions.start.saturating_add(position).min(self.positions.end);
        Values {
            value: self.value,
            positions: place(positions.start)..place(positions.end),
        }
    }
}

/// Consecutive integers, all of which fit an `i128`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct IntegerRange {
    /// The first integer.
    first: i128,
    /// The number of integers.
    length: u128,
}

impl IntegerRange {
    /// The integers from `first` to `last`, both included. `None` for the range of all `i128` integers, because their number
    /// does not fit a `u128`.
    pub(super) fn new(first: i128, last: i128) -> Option<IntegerRange> {
        let length = if first > last { 0 } else { last.abs_diff(first).checked_add(1)? };
        Some(IntegerRange { first, length })
    }

    /// The few items that a number has to be compared with to know whether it is related to any item of the range. These are
    /// the smallest one, the largest one and `integer`, if the range contains it. `integer` is the value of the number.
    ///
    /// Promotion to a floating-point type can make a number equal to an integer that it is not. It keeps the order, so the
    /// number is then equal to the smallest or the largest item as well.
    pub(super) fn representatives<'a>(self, integer: Option<i128>) -> impl Iterator<Item = Item<'a>> {
        let ends = [Some(0), self.length.checked_sub(1)];
        let inside = integer.filter(|integer| *integer >= self.first).map(|integer| integer.abs_diff(self.first));
        ends.into_iter().chain([inside]).flatten().filter_map(move |index| self.get(index))
    }

    /// The integer at a position, counted from 0.
    fn get<'a>(self, index: u128) -> Option<Item<'a>> {
        let integer = self.first.checked_add_unsigned(index).filter(|_| index < self.length)?;
        Some(Item::integer(Decimal::from(integer)))
    }
}

impl<'a> Sequence<'a> {
    /// The value that an assertion checks, as a sequence. An atomic value is a sequence of one item. Nothing is copied.
    pub(crate) fn of_value(value: Assessed<'a>) -> Sequence<'a> {
        Sequence::Values(Values {
            value,
            positions: 0..value.items().len(),
        })
    }

    /// The empty sequence.
    pub(super) const EMPTY: Sequence<'static> = Sequence::AtMostOne(None);

    /// The number of items.
    pub(super) fn len(&self) -> u128 {
        match self {
            Sequence::AtMostOne(item) => u128::from(item.is_some()),
            Sequence::Range(range) => range.length,
            Sequence::Values(values) => values.positions.len() as u128,
            Sequence::Borrowed(items) => items.len() as u128,
            Sequence::Owned(items) => items.len() as u128,
        }
    }

    /// The number of items that the sequence does not own. As soon as another item is added, it allocates memory for all of
    /// them.
    pub(super) fn unallocated_items(&self) -> u128 {
        match self {
            Sequence::AtMostOne(_) | Sequence::Range(_) | Sequence::Values(_) | Sequence::Borrowed(_) => self.len(),
            Sequence::Owned(_) => 0,
        }
    }

    /// Whether the sequence is empty.
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The item at a position, counted from 0.
    fn get(&self, index: u128) -> Option<Item<'_>> {
        match self {
            Sequence::AtMostOne(item) => item.as_ref().filter(|_| index == 0).map(Item::reborrow),
            Sequence::Range(range) => range.get(index),
            Sequence::Values(values) => values.get(usize::try_from(index).ok()?),
            Sequence::Borrowed(items) => items.get(usize::try_from(index).ok()?).map(Item::reborrow),
            Sequence::Owned(items) => items.get(usize::try_from(index).ok()?).map(Item::reborrow),
        }
    }

    /// The characters of the first item. The empty text when the sequence is empty or the item is not a string or a URI.
    pub(super) fn text(&self) -> &str {
        let text = match self {
            Sequence::AtMostOne(item) => item.as_ref().and_then(Item::as_text),
            Sequence::Values(values) => values.atomic(0).and_then(|(_, atomic)| atomic.as_text()),
            Sequence::Borrowed(items) => items.first().and_then(Item::as_text),
            Sequence::Owned(items) => items.first().and_then(Item::as_text),
            Sequence::Range(_) => None,
        };
        text.unwrap_or_default()
    }

    /// Iterates over the items, which borrow their values from the sequence.
    pub(super) fn iter(&self) -> impl Iterator<Item = Item<'_>> {
        (0..).map_while(|index| self.get(index))
    }

    /// The only item, or `None` for the empty sequence.
    ///
    /// # Errors
    ///
    /// More than one item is a type error.
    pub(super) fn at_most_one(self) -> Result<Option<Item<'a>>, Failure> {
        // Nearly every operand is a single item, so this path avoids the iterator.
        if let Sequence::AtMostOne(item) = self {
            return Ok(item);
        }
        if self.len() > 1 {
            return Err(ErrorCode::TYPE.into());
        }
        Ok(self.into_iter().next())
    }

    /// The item at a position, counted from 0. The other items are dropped.
    pub(super) fn into_item(self, index: u128) -> Option<Item<'a>> {
        match self {
            Sequence::Range(range) => range.get(index),
            Sequence::Values(values) => values.get(usize::try_from(index).ok()?),
            Sequence::Borrowed(items) => items.get(usize::try_from(index).ok()?).map(Item::reborrow),
            Sequence::AtMostOne(_) | Sequence::Owned(_) => self.into_iter().nth(usize::try_from(index).ok()?),
        }
    }

    /// A copy of the first item, which stays in the sequence. The two share the memory of the value.
    pub(super) fn share_first(&mut self) -> Option<Item<'a>> {
        match self {
            Sequence::Range(range) => range.get(0),
            Sequence::Values(values) => values.get(0),
            Sequence::Borrowed(items) => items.first().map(Item::reborrow),
            Sequence::AtMostOne(only) => {
                let item = only.take()?.shared();
                *only = Some(item.clone());
                Some(item)
            }
            Sequence::Owned(items) => {
                // The item is taken out and put back by swaps with the last one, so that no other item moves.
                let last = items.len().checked_sub(1)?;
                let item = items.swap_remove(0).shared();
                items.push(item.clone());
                items.swap(0, last);
                Some(item)
            }
        }
    }

    /// The items at these positions, counted from 0. Positions after the last item are ignored. Nothing is copied.
    pub(super) fn slice(self, positions: Range<u128>) -> Sequence<'a> {
        let start = positions.start.min(self.len());
        let end = positions.end.clamp(start, self.len());
        // Only a range can have more items than a `usize` can count.
        let in_memory = |position: u128| usize::try_from(position).unwrap_or(usize::MAX);
        match self {
            Sequence::AtMostOne(item) => Sequence::AtMostOne(item.filter(|_| start < end)),
            Sequence::Range(range) => Sequence::Range(IntegerRange {
                first: range.first.saturating_add_unsigned(start),
                length: end - start,
            }),
            Sequence::Values(values) => Sequence::Values(values.slice(in_memory(start)..in_memory(end))),
            Sequence::Borrowed(items) => Sequence::Borrowed(items.get(in_memory(start)..in_memory(end)).unwrap_or_default()),
            Sequence::Owned(mut items) => {
                items.truncate(in_memory(end));
                items.drain(..in_memory(start));
                Sequence::Owned(items)
            }
        }
    }

    /// The same sequence with its items borrowed from this one.
    pub(super) fn reborrow(&'a self) -> Sequence<'a> {
        match self {
            Sequence::AtMostOne(item) => Sequence::AtMostOne(item.as_ref().map(Item::reborrow)),
            Sequence::Range(range) => Sequence::Range(*range),
            Sequence::Values(values) => Sequence::Values(values.clone()),
            Sequence::Borrowed(items) => Sequence::Borrowed(items),
            Sequence::Owned(items) => Sequence::Borrowed(items),
        }
    }

    /// Adds an item to the end.
    pub(super) fn push(&mut self, item: Item<'a>) {
        match self {
            Sequence::AtMostOne(only @ None) => *only = Some(item),
            Sequence::Owned(items) => items.push(item),
            Sequence::AtMostOne(Some(_)) | Sequence::Range(_) | Sequence::Values(_) | Sequence::Borrowed(_) => {
                let mut items = mem::replace(self, Sequence::EMPTY).into_iter().collect::<Vec<_>>();
                items.push(item);
                *self = Sequence::Owned(items);
            }
        }
    }

    /// Adds the items of another sequence to the end.
    pub(super) fn append(&mut self, other: Sequence<'a>) {
        if self.is_empty() {
            *self = other;
        } else {
            other.into_iter().for_each(|item| self.push(item));
        }
    }
}

impl<'a> From<Item<'a>> for Sequence<'a> {
    fn from(item: Item<'a>) -> Sequence<'a> {
        Sequence::AtMostOne(Some(item))
    }
}

impl From<bool> for Sequence<'_> {
    fn from(truth: bool) -> Self {
        Item::from(truth).into()
    }
}

/// An iterator over the items of a sequence that it consumes, with one variant for each variant of [`Sequence`].
pub(crate) enum Items<'a> {
    /// The single item, until it has been returned.
    AtMostOne(Option<Item<'a>>),
    /// The integers that have not been returned yet.
    Range(IntegerRange),
    /// The items of the checked value, and the position of the next one.
    Values(Values<'a>, usize),
    /// The borrowed items that have not been returned yet.
    Borrowed(Iter<'a, Item<'a>>),
    /// The owned items that have not been returned yet.
    Owned(vec::IntoIter<Item<'a>>),
}

impl<'a> Iterator for Items<'a> {
    type Item = Item<'a>;

    fn next(&mut self) -> Option<Item<'a>> {
        match self {
            Items::AtMostOne(item) => item.take(),
            Items::Range(range) => {
                let item = range.get(0)?;
                range.length -= 1;
                // After the last integer the next one can exceed the range of an `i128`, but nothing reads it then.
                range.first = range.first.saturating_add(1);
                Some(item)
            }
            Items::Values(values, next) => {
                let item = values.get(*next)?;
                *next += 1;
                Some(item)
            }
            Items::Borrowed(items) => items.next().map(Item::reborrow),
            Items::Owned(items) => items.next(),
        }
    }
}

impl<'a> IntoIterator for Sequence<'a> {
    type Item = Item<'a>;
    type IntoIter = Items<'a>;

    fn into_iter(self) -> Items<'a> {
        match self {
            Sequence::AtMostOne(item) => Items::AtMostOne(item),
            Sequence::Range(range) => Items::Range(range),
            Sequence::Values(values) => Items::Values(values, 0),
            Sequence::Borrowed(items) => Items::Borrowed(items.iter()),
            Sequence::Owned(items) => Items::Owned(items.into_iter()),
        }
    }
}
