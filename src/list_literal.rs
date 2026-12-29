//! The items of the literal of a list, for the lists of the Recommendation and for those of a caller (XSD 1.1 Part 2 section
//! 2.4.1.2).

use crate::{
    Error,
    SimpleType,
    kernel::{byte_class::ByteClass, byte_count::byte_count, class_run::class_run},
    scan::fault::{Expected, Fault},
    xml_chars::{SingleSpaces, length_before_white_space},
};
use alloc::vec::Vec;

/// Every byte behind the space, which leaves out all whitespace and the control characters.
struct NoSpaces;

impl ByteClass for NoSpaces {
    const RANGES: &'static [(u8, u8)] = &[(b' ' + 1, 0xFF)];
}

/// Gives the result of `read` for each item of a literal of `list` to `keep`, with the byte offset of its end. A single
/// space stands between each two items.
///
/// It finds one item at least, so a list that can be empty has to know the empty literal itself.
///
/// # Errors
///
/// Returns the first error of an item, which names that item, and the error of `list` where an item is
/// missing or another whitespace than a space stands. The item type is not asked about such a place, because some datatypes
/// allow whitespace in a literal and none in an item (XSD 1.1 Part 2 section 2.4.1.2). An item that a rule refuses in every
/// context comes before an earlier one that depends on the context, because it decides about the literal.
pub(crate) fn each_item<'l, T>(
    list: impl Into<SimpleType>,
    literal: &'l str,
    read: impl Fn(&'l str) -> Result<T, Error>,
    mut keep: impl FnMut(T, usize),
) -> Result<(), Error> {
    let (mut start, mut open) = (0, None);
    loop {
        let rest = literal.split_at(start).1;
        let (item, behind) = rest.split_at(length_before_white_space::<NoSpaces>(rest));
        let end = start + item.len();
        if item.is_empty() || !behind.is_empty() && !behind.starts_with(' ') {
            return Err(Error::lexical(list, no_item(literal, end)));
        }
        match read(item) {
            Ok(part) => keep(part, end),
            Err(error) if !error.is_open() => return Err(error.in_item(start..end)),
            Err(error) => {
                open.get_or_insert_with(|| error.in_item(start..end));
            }
        }
        if behind.is_empty() {
            return open.map_or(Ok(()), Err);
        }
        start = end + 1;
    }
}

/// The fault of a place that has whitespace or the end where an item or a single space has to stand.
#[cold]
fn no_item(literal: &str, position: usize) -> Fault {
    let reason = if literal.is_empty() {
        Expected::Item
    } else if position == literal.len() {
        // The item behind the last space, which the literal ends with.
        Expected::WhiteSpace
    } else {
        Expected::Separator
    };
    Fault { position, reason }.within(literal)
}

/// Reads the items of a literal of `list` into a vector, as [`each_item`] does.
pub(crate) fn read_items<'l, T>(list: impl Into<SimpleType>, literal: &'l str, read: impl Fn(&'l str) -> Result<T, Error>) -> Result<Vec<T>, Error> {
    let mut items = Vec::new();
    each_item(list, literal, read, |item, end| push_item(&mut items, item, literal, end))?;
    Ok(items)
}

/// Adds an item, which ends at the byte offset `end` of its literal.
///
/// A caller can keep a list for long, so a valid literal gets no more room than it needs. But nobody has read what is behind the
/// item, and it can be anything. So the room is for the items of a part of it that is as long as the text before.
#[inline]
pub(crate) fn push_item<T>(items: &mut Vec<T>, item: T, literal: &str, end: usize) {
    if items.len() == items.capacity() {
        make_room(items, literal, end);
    }
    items.push(item);
}

/// Makes room for one item and for those of the next part of the literal.
#[inline(never)]
fn make_room<T>(items: &mut Vec<T>, literal: &str, end: usize) {
    /// The least length of a part, which holds all of most lists.
    const PART: usize = 1024;
    /// The length of a part that is not worth a look at its spaces.
    const SHORT: usize = 64;
    let behind = literal.as_bytes().split_at(end).1;
    let part = behind.get(..end.max(PART)).unwrap_or(behind);
    // No item stands behind two spaces in a row. A short part is no waste.
    let part = if part.len() > SHORT {
        part.split_at(class_run::<SingleSpaces>(part)).0
    } else {
        part
    };
    // A vector without the memory for all of them asks for less when it gets the item.
    items.try_reserve_exact(1 + byte_count(part, b' ')).unwrap_or_default();
}

#[cfg(test)]
mod tests;
