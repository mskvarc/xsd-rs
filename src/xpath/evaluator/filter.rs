//! The evaluation of predicates (XPath 2.0 sections 3.2.2 and 3.3.2).

use crate::xpath::{
    evaluator::{Evaluation, Focus, Outcome, effective_boolean_value},
    failure::Failure,
    item::Item,
    operators::{Relation, numeric::Number},
    sequence::{Items, Sequence},
    sequence_type::ItemType,
    tree::{Expr, Filter},
};
use core::mem;

/// The first position that shares its nearest `xs:float` with the next one. Every smaller position is exact as an `xs:float`
/// and as an `xs:double`.
const FIRST_INEXACT_POSITION: u128 = 1 << 24;

/// What a predicate selects, as far as this is known after its evaluation for the first item.
#[derive(Clone, Copy, Debug)]
enum Selection {
    /// The predicate is true for every item.
    All,
    /// The predicate is false for every item.
    Nothing,
    /// The predicate selects the item at this position, counted from 1. There may be no such item.
    At(u128),
    /// The predicate has to be evaluated for each item. This is its truth value for the first one.
    ByItem(bool),
}

impl<'a> Evaluation<'a> {
    /// Evaluates an expression with predicates (section 3.3.2).
    pub(super) fn filter(&mut self, filter: &'a Filter) -> Outcome<'a> {
        let mut items = self.evaluate(&filter.base)?;
        for predicate in &filter.predicates {
            self.select(&mut items, predicate)?;
        }
        Ok(items)
    }

    /// Keeps the items that a predicate selects (section 3.2.2). The predicate of an empty sequence is not evaluated.
    ///
    /// A predicate that uses neither the context item nor its position has the same value for every item. So it is evaluated
    /// for the first item, and for the others only when it has used one of the two.
    fn select(&mut self, items: &mut Sequence<'a>, predicate: &'a Expr) -> Result<(), Failure> {
        self.budget.step()?;
        if !self.focus_on_first(items) {
            return Ok(());
        }
        // A predicate can contain another one, so this frame holds as little as possible while the predicate is evaluated.
        let selection = self.evaluate(predicate).and_then(|value| self.selection(&value, items.len()));
        self.apply(selection?, items, predicate)
    }

    /// Keeps the items of a selection.
    fn apply(&mut self, selection: Selection, items: &mut Sequence<'a>, predicate: &'a Expr) -> Result<(), Failure> {
        match selection {
            Selection::All => {}
            Selection::Nothing => *items = Sequence::EMPTY,
            Selection::At(position) => select_at(items, position),
            Selection::ByItem(truth) => self.select_by_item(items, predicate, truth)?,
        }
        Ok(())
    }

    /// The selection of a predicate with this value for the first of `size` items. The focus on that item is popped.
    fn selection(&mut self, value: &Sequence<'_>, size: u128) -> Result<Selection, Failure> {
        if self.foci.pop().is_some_and(|focus| focus.is_used) {
            return self.is_selected(value, 1).map(Selection::ByItem);
        }
        let only = only_number(value);
        let Some(number) = only.as_ref().and_then(Number::of) else {
            return effective_boolean_value(value).map(|truth| if truth { Selection::All } else { Selection::Nothing });
        };
        Ok(match (position_of(number), number) {
            (Some(FIRST_INEXACT_POSITION..), Number::Float(_) | Number::Double(_)) if size > FIRST_INEXACT_POSITION => Selection::ByItem(false),
            (Some(position), _) => Selection::At(position),
            (None, _) => Selection::Nothing,
        })
    }

    /// Evaluates a predicate for each item but the first one, and keeps the items that it selects. `truth` is the truth value
    /// for the first item.
    fn select_by_item(&mut self, items: &mut Sequence<'a>, predicate: &'a Expr, truth: bool) -> Result<(), Failure> {
        let size = items.len();
        let mut candidates = mem::replace(items, Sequence::EMPTY).into_iter();
        if let Some(first) = candidates.next().filter(|_| truth) {
            self.budget.allocate_items(1)?;
            items.push(first);
        }
        let mut position = 2;
        while self.focus_on_next(&mut candidates, position, size) {
            if self.is_selected_by(predicate, position)? {
                self.select_context_item(items)?;
            } else {
                self.pop_focus();
            }
            position += 1;
        }
        Ok(())
    }

    /// Makes the first item the context item. Returns whether there is one.
    fn focus_on_first(&mut self, items: &mut Sequence<'a>) -> bool {
        let size = items.len();
        let Some(item) = items.share_first() else { return false };
        self.push_focus(item, 1, size);
        true
    }

    /// Makes the next item the context item. Returns whether there was one.
    fn focus_on_next(&mut self, items: &mut Items<'a>, position: u128, size: u128) -> bool {
        let Some(item) = items.next() else { return false };
        self.push_focus(item.shared(), position, size);
        true
    }

    /// Makes an item the context item.
    fn push_focus(&mut self, item: Item<'a>, position: u128, size: u128) {
        self.foci.push(Focus {
            item,
            position,
            size,
            is_used: false,
        });
    }

    /// Restores the focus from before.
    fn pop_focus(&mut self) {
        self.foci.pop();
    }

    /// Restores the focus from before, and moves the context item to the selected items.
    fn select_context_item(&mut self, selected: &mut Sequence<'a>) -> Result<(), Failure> {
        self.budget.allocate_items(1)?;
        if let Some(focus) = self.foci.pop() {
            selected.push(focus.item);
        }
        Ok(())
    }

    /// Whether a predicate selects the context item, which is at this position.
    fn is_selected_by(&mut self, predicate: &'a Expr, position: u128) -> Result<bool, Failure> {
        self.evaluate(predicate).and_then(|value| self.is_selected(&value, position))
    }

    /// Whether this value of a predicate selects the item at a position. A number selects the item whose position it is equal
    /// to.
    fn is_selected(&mut self, value: &Sequence<'_>, position: u128) -> Result<bool, Failure> {
        match only_number(value) {
            Some(number) => self.compare(Relation::Equal, &number, &Item::count(position)),
            None => effective_boolean_value(value),
        }
    }
}

/// The number that a sequence consists of. `None` for any other sequence.
fn only_number<'s>(value: &'s Sequence<'_>) -> Option<Item<'s>> {
    let mut items = value.iter();
    let only = items.next().filter(|_| items.next().is_none())?;
    ItemType::Numeric.matches(&only).then_some(only)
}

/// The number as a position. `None` when it is not a whole number, or negative or too large.
fn position_of(number: Number<'_>) -> Option<u128> {
    match number {
        Number::Integer(number) | Number::Decimal(number) => u128::try_from(number).ok(),
        Number::Float(_) | Number::Double(_) => number.as_integer().and_then(|number| u128::try_from(number).ok()),
    }
}

/// Keeps only the item at a position. The other items of a range are not even computed.
fn select_at(items: &mut Sequence<'_>, position: u128) {
    let items_before = mem::replace(items, Sequence::EMPTY);
    *items = Sequence::AtMostOne(position.checked_sub(1).and_then(|index| items_before.into_item(index)));
}
