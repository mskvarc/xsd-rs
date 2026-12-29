//! The character classes in an expression with a back-reference.

use crate::{
    error::Limit,
    regular_expression::{compiler::Translation, parts::Part},
};
use alloc::{
    boxed::Box,
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};
use core::{cmp::Ordering, str};
use regex_syntax::hir::{Class as Characters, HirKind};

/// The characters of a class as sorted ranges of a first and a last character, which do not overlap.
#[derive(Debug)]
pub(super) struct Class(Box<[(char, char)]>);

/// The classes of an expression without duplicates.
#[derive(Debug, Default)]
pub(super) struct Classes {
    /// The classes in the order in which they were added.
    list: Vec<Class>,
    /// The index of each class in the list. The key is the class in the syntax of the crate `regex`.
    indices: BTreeMap<String, usize>,
}

impl Class {
    /// Resolves a class, an escape or the wildcard, which is given in the syntax of the crate `regex`. So a class has the
    /// same characters here as in an expression that `regex` matches.
    fn new(pattern: &str) -> Result<Class, Limit> {
        // The pattern is well formed, so the crate can only refuse it for its size.
        let syntax = regex_syntax::parse(pattern).map_err(|_| Limit::PatternSize)?;
        let ranges = match syntax.into_kind() {
            HirKind::Class(Characters::Unicode(class)) => class.iter().map(|range| (range.start(), range.end())).collect(),
            // The crate simplifies a class with one character to a literal.
            HirKind::Literal(literal) => {
                let text = str::from_utf8(&literal.0).unwrap_or_default();
                text.chars().map(|character| (character, character)).collect()
            }
            // The crate turns a class without characters into an empty class of bytes. The other kinds never come from a
            // class.
            HirKind::Class(Characters::Bytes(_))
            | HirKind::Empty
            | HirKind::Look(_)
            | HirKind::Repetition(_)
            | HirKind::Capture(_)
            | HirKind::Concat(_)
            | HirKind::Alternation(_) => Box::default(),
        };
        Ok(Class(ranges))
    }

    /// Whether the class contains this character.
    pub(super) fn contains(&self, character: char) -> bool {
        let found = self.0.binary_search_by(|(first, last)| match (first.cmp(&character), last.cmp(&character)) {
            (Ordering::Greater, _) => Ordering::Greater,
            (_, Ordering::Less) => Ordering::Less,
            (Ordering::Less | Ordering::Equal, Ordering::Equal | Ordering::Greater) => Ordering::Equal,
        });
        found.is_ok()
    }

    /// The memory for the ranges of the class, in bytes.
    fn size(&self) -> usize {
        size_of_val(&*self.0)
    }
}

impl Classes {
    /// Adds the class that these parts stand for, unless the list has it already. Returns its index in the list, and the
    /// bytes of memory that the list has grown by.
    pub(super) fn add(&mut self, parts: &[Part]) -> Result<(usize, usize), Limit> {
        let pattern = Translation::new(parts).to_string();
        if let Some(index) = self.indices.get(&pattern) {
            return Ok((*index, 0));
        }
        let class = Class::new(&pattern)?;
        let (index, size) = (self.list.len(), class.size());
        self.list.push(class);
        self.indices.insert(pattern, index);
        Ok((index, size))
    }

    /// The classes in the order of their indices.
    pub(super) fn into_list(self) -> Vec<Class> {
        self.list
    }
}
