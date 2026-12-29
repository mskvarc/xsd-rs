//! A small automaton that matches a short text of ASCII without the preparation that every search of the crate `regex` takes.
//!
//! Most literals with a pattern are such texts, and most patterns are short. A table then says for each state and each kind of
//! character which state comes next. The number of states can double with each position of an expression, so the table has a
//! limit, and an expression beyond it stays with `regex` alone. Every other text goes to `regex` too.

use crate::regular_expression::{ascii_automaton::positions::Positions, parts::Part};
use alloc::{boxed::Box, collections::BTreeMap, vec, vec::Vec};

mod character_set;
mod positions;

/// The most bytes that the table of an expression takes.
pub(super) const LARGEST: usize = 4 << 10;

/// The most places of a table.
const PLACES: usize = LARGEST / size_of::<u16>();

/// The most states, with the two that every table has.
const STATES: usize = 128;

/// The row of the state without any position. No text leads out of it to one that the expression matches.
const DEAD: usize = 0;

/// The most bytes of a text that the automaton is asked about.
///
/// The place of a state is known only when the byte before is done, so each byte waits for the last one. The crate `regex` takes
/// longer to start and then less time for each byte of some expressions. This is the length up to which the automaton is done first
/// for each of them. A text with a character outside ASCII is read by both, and that costs little as long as it is short.
pub(super) const LONGEST: usize = 24;

/// An automaton for the texts of ASCII that an expression matches as a whole.
///
/// The table has a row for each state. A row has a column for each kind of character, one for every byte outside ASCII, and a last
/// one that says whether the text may end there. A place has the start of the next row, so finding it takes no multiplication.
#[derive(Debug)]
pub(super) struct AsciiAutomaton {
    /// The column of each byte.
    columns: [u8; 256],
    /// The rows, one after the other.
    table: Box<[u16]>,
    /// The number of columns. It is the start of the second row too, which is that of a text that is not ASCII.
    width: usize,
    /// The start of the row before the first byte.
    start: usize,
}

impl AsciiAutomaton {
    /// The automaton of an expression. `None` when it has a part that is not known here, or when a limit is exceeded.
    pub(super) fn new(parts: &[Part]) -> Option<AsciiAutomaton> {
        let positions = Positions::of(parts)?;
        let kinds = Kinds::of(&positions)?;
        // The two columns behind those of the kinds are for the other bytes and for the end of a text.
        let other = kinds.positions.len();
        let width = other + 2;
        let mut table = vec![0_u16; 2 * width];
        let other_text = u16::try_from(width).ok()?;
        // A byte outside ASCII leads to the second row from every state, and nothing leads out of it.
        table.get_mut(width..2 * width - 1)?.fill(other_text);
        *table.get_mut(other)? = other_text;
        // The states behind the first two. A state is the set of the positions that a text can have ended in, and the first of them is
        // the state before the text, which has ended in none.
        let mut states = vec![0_u128];
        let mut rows = BTreeMap::new();
        let mut turn = 0;
        while let Some(state) = states.get(turn).copied() {
            let (next, accepts) = if turn == 0 {
                (positions.first, positions.is_nullable)
            } else {
                positions.behind(state)
            };
            for of_kind in &kinds.positions {
                table.push(row_of(next & of_kind, &mut states, &mut rows, width)?);
            }
            table.push(other_text);
            table.push(accepts.into());
            turn += 1;
            if table.len() > PLACES {
                return None;
            }
        }
        Some(AsciiAutomaton {
            columns: kinds.columns,
            table: table.into(),
            width,
            start: 2 * width,
        })
    }

    /// Whether the expression matches the whole text. `None` leaves a text of more than [`LONGEST`] bytes to `regex`, and one with a
    /// character outside ASCII.
    #[inline]
    pub(super) fn matches(&self, text: &str) -> Option<bool> {
        if text.len() > LONGEST {
            return None;
        }
        let mut row = self.start;
        for byte in text.as_bytes() {
            let column = self.columns.get(usize::from(*byte))?;
            row = usize::from(*self.table.get(row + usize::from(*column))?);
        }
        if row == self.width {
            return None;
        }
        Some(*self.table.get(row + self.width - 1)? != 0)
    }
}

/// The start of the row of the state with these positions, which gets a row of its own when it is new. `None` for too many states.
///
/// `rows` has the start of the row of each state but the first one, which no text leads to. An expression with many states asks for
/// each of them several times, so they are not looked for one by one.
fn row_of(state: u128, states: &mut Vec<u128>, rows: &mut BTreeMap<u128, u16>, width: usize) -> Option<u16> {
    if state == 0 {
        return u16::try_from(DEAD).ok();
    }
    if let Some(row) = rows.get(&state) {
        return Some(*row);
    }
    let index = states.len() + 2;
    if index >= STATES {
        return None;
    }
    let row = u16::try_from(index * width).ok()?;
    states.push(state);
    rows.insert(state, row);
    Some(row)
}

/// The kinds of the characters of ASCII. Two characters are of one kind when each position has both of them or none.
struct Kinds {
    /// The kind of each character, and one more kind for each byte outside ASCII.
    columns: [u8; 256],
    /// The positions that have the characters of each kind.
    positions: Vec<u128>,
}

impl Kinds {
    /// The kinds that the positions of an expression tell apart.
    fn of(positions: &Positions) -> Option<Kinds> {
        // Positions with one set of characters are asked together, because a repetition has many of them.
        let mut sets = Vec::<(u128, u128)>::new();
        for (index, characters) in positions.characters.iter().enumerate() {
            let position = 1 << index;
            match sets.iter_mut().find(|(known, _)| known == characters) {
                Some((_, with_it)) => *with_it |= position,
                None => sets.push((*characters, position)),
            }
        }
        let mut columns = [0; 256];
        let mut kinds = Vec::new();
        // The characters that no kind has yet. Each turn takes those that are like the first one.
        let mut left = u128::MAX;
        while left != 0 {
            let first = left.trailing_zeros();
            let has_first = |characters: u128| characters >> first & 1 == 1;
            let of_kind = sets.iter().fold(left, |alike, (characters, _)| {
                alike & if has_first(*characters) { *characters } else { !*characters }
            });
            let with_it = sets
                .iter()
                .filter(|(characters, _)| has_first(*characters))
                .fold(0, |all, (_, with_it)| all | with_it);
            let kind = u8::try_from(kinds.len()).ok()?;
            for (place, column) in columns.iter_mut().take(128).enumerate() {
                if of_kind >> place & 1 == 1 {
                    *column = kind;
                }
            }
            kinds.push(with_it);
            left &= !of_kind;
        }
        let other = u8::try_from(kinds.len()).ok()?;
        columns.iter_mut().skip(128).for_each(|column| *column = other);
        Some(Kinds { columns, positions: kinds })
    }
}
