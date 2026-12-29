//! A value with the datatypes that have it, all of them borrowed.

use crate::{SimpleType, Value};
use alloc::{boxed::Box, vec::Vec};

/// The member types that a value has in the unions of a datatype.
#[derive(Clone, Debug)]
pub(crate) struct Members {
    /// The active basic member (XSD 1.1 Part 2 section 2.4.1.3). It is the datatype itself when that is not a union.
    pub(crate) member_type: SimpleType,
    /// The active basic member of each item, where the item type of the list is a union. Empty for every other value.
    pub(crate) item_types: Vec<SimpleType>,
}

impl Members {
    /// The member types of the items of a list. `None` for a list without them.
    pub(crate) fn of_list(list: &SimpleType, item_types: Vec<SimpleType>) -> Option<Box<Members>> {
        (!item_types.is_empty()).then(|| {
            Box::new(Members {
                member_type: list.clone(),
                item_types,
            })
        })
    }

    /// The member types of a union whose member type `member_type` has the value by the member types `below`.
    pub(crate) fn in_union(below: Option<Box<Members>>, member_type: &SimpleType) -> Option<Box<Members>> {
        below.or_else(|| {
            Some(Box::new(Members {
                member_type: member_type.clone(),
                item_types: Vec::new(),
            }))
        })
    }
}

/// A value under a datatype, as its facets and the writer of its text see it.
///
/// It has the value as its items, because a list of one item and the item itself are the same value (XSD 1.1 Part 2 section
/// 2.2.2).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Assessed<'a> {
    /// The items of the value, or the atomic value alone.
    items: &'a [Value],
    /// The datatype that is asked about the value.
    simple_type: &'a SimpleType,
    /// The member types that the value has. `None` where no union is part of the datatype.
    members: Option<&'a Members>,
}

impl<'a> Assessed<'a> {
    /// A value of `simple_type` with these items.
    pub(crate) fn new(items: &'a [Value], simple_type: &'a SimpleType, members: Option<&'a Members>) -> Assessed<'a> {
        Assessed { items, simple_type, members }
    }

    /// The active basic member, or the datatype itself when that is not a union.
    pub(crate) fn member_type(self) -> &'a SimpleType {
        if let Some(members) = self.members {
            return &members.member_type;
        }
        self.simple_type
    }

    /// The active basic member of the item at `index`, or the item type of the list when that is not a union. `None` beyond the
    /// last item and where the member type is not a list.
    pub(crate) fn item_type(self, index: usize) -> Option<&'a SimpleType> {
        let item_type = self.member_type().item_handle().filter(|_| index < self.items.len())?;
        if let Some(member_type) = self.members.and_then(|members| members.item_types.get(index)) {
            return Some(member_type);
        }
        Some(item_type)
    }

    /// The datatype that writes the item at `index`, or the atomic value where the value is one.
    pub(crate) fn writing_type(self, index: usize) -> &'a SimpleType {
        self.item_type(index).unwrap_or(self.member_type())
    }

    /// The items of the value, or the atomic value alone.
    pub(crate) fn items(self) -> &'a [Value] {
        self.items
    }

    /// The datatype that is asked about the value, which an error names.
    pub(crate) fn simple_type(self) -> &'a SimpleType {
        self.simple_type
    }
}
