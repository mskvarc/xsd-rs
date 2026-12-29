//! The positions of an expression and which of them can follow each other (the construction of Glushkov).
//!
//! A position is a character or a class at one place of the expression, after each quantifier has written its operand out as often
//! as it can happen. A set of positions is a number with a bit for each.

use crate::regular_expression::{
    ascii_automaton::character_set::{OpenClasses, Reading, read},
    parts::{Part, Quantifier},
};
use alloc::vec::Vec;

/// The most positions, which are the bits of a set.
const MOST: usize = 128;

/// The positions of a whole expression.
#[derive(Debug, Default)]
pub(super) struct Positions {
    /// The characters of ASCII that each position has.
    pub(super) characters: Vec<u128>,
    /// The positions that can come right behind each one.
    following: Vec<u128>,
    /// The positions that a text can start in.
    pub(super) first: u128,
    /// The positions that a text can end in.
    last: u128,
    /// Whether the expression matches the empty text.
    pub(super) is_nullable: bool,
}

/// A piece of an expression, whose positions are all those from its start on.
#[derive(Clone, Copy)]
struct Piece {
    /// The number of positions before it.
    start: usize,
    /// The positions that it can start in.
    first: u128,
    /// The positions that it can end in.
    last: u128,
    /// Whether it matches the empty text.
    is_nullable: bool,
}

impl Piece {
    /// The piece that matches the empty text alone, behind this number of positions.
    fn empty(start: usize) -> Piece {
        Piece {
            start,
            first: 0,
            last: 0,
            is_nullable: true,
        }
    }
}

/// A group that is open, or the whole expression.
struct Level {
    /// The number of positions before it.
    start: usize,
    /// The branches that are read, as one piece.
    branches: Option<Piece>,
    /// The branch that is read, up to its last atom.
    branch: Piece,
    /// The last atom, which a quantifier can follow.
    atom: Option<Piece>,
}

impl Level {
    /// A level without any part, behind this number of positions.
    fn new(start: usize) -> Level {
        Level {
            start,
            branches: None,
            branch: Piece::empty(start),
            atom: None,
        }
    }
}

impl Positions {
    /// The positions of an expression. `None` for more of them than a set has bits, and for a part that only XPath has or that has
    /// a category of characters that is not known here.
    pub(super) fn of(parts: &[Part]) -> Option<Positions> {
        let mut positions = Positions::default();
        let mut classes = OpenClasses::new();
        let mut levels = Vec::new();
        let mut level = Level::new(0);
        for part in parts {
            match read(part, &mut classes)? {
                Reading::Characters(characters) => {
                    positions.end_atom(&mut level);
                    level.atom = Some(positions.push(characters)?);
                    continue;
                }
                Reading::Inside => continue,
                Reading::Other => {}
            }
            match part {
                Part::StartGroup(_) => {
                    positions.end_atom(&mut level);
                    levels.push(level);
                    level = Level::new(positions.characters.len());
                }
                Part::EndGroup => {
                    let group = positions.end_level(level);
                    level = levels.pop()?;
                    level.atom = Some(group);
                }
                Part::Alternation => {
                    positions.end_atom(&mut level);
                    positions.end_branch(&mut level);
                }
                Part::Quantifier(quantifier) => level.atom = Some(positions.repeated(level.atom?, *quantifier)?),
                Part::Character(_)
                | Part::Set(_)
                | Part::StartClass(_)
                | Part::Range(_, _)
                | Part::EndCharacterGroup
                | Part::Subtraction
                | Part::EndClass
                | Part::StartOfText
                | Part::EndOfText
                | Part::StartOfLine
                | Part::EndOfLine
                | Part::BackReference(_, _) => return None,
            }
        }
        let whole = positions.end_level(level);
        positions.first = whole.first;
        positions.last = whole.last;
        positions.is_nullable = whole.is_nullable;
        Some(positions)
    }

    /// The positions that can come behind some of these, and whether a text can end in one of them.
    pub(super) fn behind(&self, state: u128) -> (u128, bool) {
        let following = Places(state).filter_map(|place| self.following.get(place));
        (following.fold(0, |all, following| all | following), state & self.last != 0)
    }

    /// Adds a position with these characters.
    fn push(&mut self, characters: u128) -> Option<Piece> {
        let start = self.characters.len();
        if start == MOST {
            return None;
        }
        self.characters.push(characters);
        self.following.push(0);
        Some(Piece {
            start,
            first: 1 << start,
            last: 1 << start,
            is_nullable: false,
        })
    }

    /// Adds these positions to those that can follow each one of `last`.
    fn link(&mut self, last: u128, first: u128) {
        for place in Places(last) {
            if let Some(following) = self.following.get_mut(place) {
                *following |= first;
            }
        }
    }

    /// One piece behind another one.
    fn joined(&mut self, one: Piece, other: Piece) -> Piece {
        self.link(one.last, other.first);
        Piece {
            start: one.start,
            first: if one.is_nullable { one.first | other.first } else { one.first },
            last: if other.is_nullable { one.last | other.last } else { other.last },
            is_nullable: one.is_nullable && other.is_nullable,
        }
    }

    /// Puts the last atom of a level behind the branch that it belongs to.
    fn end_atom(&mut self, level: &mut Level) {
        if let Some(atom) = level.atom.take() {
            level.branch = self.joined(level.branch, atom);
        }
    }

    /// Puts the branch of a level beside those before it. The next one is empty.
    fn end_branch(&self, level: &mut Level) {
        let branch = level.branch;
        level.branches = Some(level.branches.map_or(branch, |branches| Piece {
            start: branches.start,
            first: branches.first | branch.first,
            last: branches.last | branch.last,
            is_nullable: branches.is_nullable || branch.is_nullable,
        }));
        level.branch = Piece::empty(self.characters.len());
    }

    /// The piece that a whole level is.
    fn end_level(&mut self, mut level: Level) -> Piece {
        self.end_atom(&mut level);
        self.end_branch(&mut level);
        Piece {
            start: level.start,
            ..level.branches.unwrap_or(level.branch)
        }
    }

    /// The piece that is the last one, repeated as a quantifier says. `None` when its copies are too many positions.
    fn repeated(&mut self, piece: Piece, quantifier: Quantifier) -> Option<Piece> {
        let minimum = usize::try_from(quantifier.minimum).ok()?;
        // An unbounded repetition is one more copy at the most, which can follow itself.
        let copies = match quantifier.maximum {
            Some(maximum) => usize::try_from(maximum).ok()?,
            None => minimum.max(1),
        };
        let size = self.characters.len() - piece.start;
        if copies == 0 {
            self.characters.truncate(piece.start);
            self.following.truncate(piece.start);
            return Some(Piece::empty(piece.start));
        }
        // An empty piece has no position, and all of its copies are the same.
        if size == 0 {
            return Some(piece);
        }
        if size.checked_mul(copies)? > MOST - piece.start {
            return None;
        }
        // Every copy is made before two of them are linked, while each position leads only to those of its own copy.
        for copy in 1..copies {
            let shift = copy * size;
            for place in piece.start..piece.start + size {
                self.characters.push(*self.characters.get(place)?);
                self.following.push(self.following.get(place)? << shift);
            }
        }
        let copy_at = |copy: usize| Piece {
            start: piece.start + copy * size,
            first: piece.first << (copy * size),
            last: piece.last << (copy * size),
            is_nullable: piece.is_nullable || copy >= minimum,
        };
        if quantifier.maximum.is_none() {
            let last = copy_at(copies - 1);
            self.link(last.last, last.first);
        }
        let mut whole = copy_at(0);
        for copy in 1..copies {
            whole = self.joined(whole, copy_at(copy));
        }
        Some(whole)
    }
}

/// The places of the bits of a set, in ascending order.
struct Places(u128);

impl Iterator for Places {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        if self.0 == 0 {
            return None;
        }
        let place = self.0.trailing_zeros() as usize;
        self.0 &= self.0 - 1;
        Some(place)
    }
}
