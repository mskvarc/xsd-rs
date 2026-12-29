//! The instructions that an expression with a back-reference is assembled into.

use crate::regular_expression::{
    dialect::Case,
    parts::Quantifier,
    search::backtracking::{anchor::Anchor, class::Class},
};
use alloc::vec::Vec;

/// The address of an instruction in a program. An instruction at index `n` of the list has the address `n + 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Address(usize);

impl Address {
    /// The end of the program, which has no instruction. The whole expression has matched when the matcher gets here.
    pub(super) const MATCH: Address = Address(0);
}

/// The characters of which an instruction matches one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CharacterSet {
    /// Only this character.
    Single(char),
    /// The characters of the class with this index in [`Program::classes`].
    Class(usize),
}

/// One instruction of a program. When an instruction fails, the matcher backtracks.
#[derive(Clone, Copy, Debug)]
pub(super) enum Instruction {
    /// Consumes the next character of the text if the set contains it, and fails otherwise.
    Character {
        /// The characters that match.
        set: CharacterSet,
        /// The next instruction.
        next: Address,
    },
    /// Consumes as many characters of the set as possible. When the rest of the program fails, the matcher backtracks into
    /// the run and gives back one character at a time. This is a greedy loop over one character that takes a single entry of
    /// the backtrack stack.
    GreedyRun {
        /// The characters that match.
        set: CharacterSet,
        /// The smallest number of characters. A shorter run fails.
        minimum: u32,
        /// The largest number of characters, or `None` when there is no bound.
        maximum: Option<u32>,
        /// The next instruction.
        next: Address,
    },
    /// Succeeds if the anchor matches at the current position, and fails otherwise. It consumes nothing.
    Assert {
        /// The anchor.
        anchor: Anchor,
        /// The next instruction.
        next: Address,
    },
    /// Consumes the text that a group has captured, if it stands at the current position again.
    BackReference {
        /// The number of the group. The first group has the number 1.
        group: usize,
        /// Whether the case-variants of a letter match it too.
        case: Case,
        /// The next instruction.
        next: Address,
    },
    /// Records the current position as the start of a group.
    StartGroup {
        /// The number of the group. The first group has the number 1.
        group: usize,
        /// The next instruction.
        next: Address,
    },
    /// Captures the text from the start of the group up to the current position.
    EndGroup {
        /// The number of the group. The first group has the number 1.
        group: usize,
        /// The next instruction.
        next: Address,
    },
    /// Continues with one instruction, and pushes the other one onto the backtrack stack.
    Split {
        /// The instruction that is tried first.
        preferred: Address,
        /// The instruction that is tried when the first one leads to no match.
        fallback: Address,
    },
    /// Resets the counter of a loop before its first iteration.
    EnterLoop {
        /// The index of the counter.
        counter: usize,
        /// The [`Loop`](Instruction::Loop) with the same counter.
        next: Address,
    },
    /// Decides before each iteration whether the loop continues or ends. Where both are possible, the quantifier says which
    /// one is tried first.
    Loop {
        /// The index of the counter for the iterations.
        counter: usize,
        /// How many iterations are allowed.
        quantifier: Quantifier,
        /// The first instruction of the body, which leads back to this instruction.
        body: Address,
        /// The instruction after the loop.
        next: Address,
    },
}

/// An expression with a back-reference, as instructions.
#[derive(Debug)]
pub(super) struct Program {
    /// The instructions with their addresses.
    pub(super) instructions: Instructions,
    /// The character classes that the instructions refer to by their index.
    pub(super) classes: Vec<Class>,
    /// The first instruction.
    pub(super) start: Address,
    /// The number of capture groups. The whole match is not among them.
    pub(super) groups: usize,
    /// The number of loops that need a counter.
    pub(super) counters: usize,
}

/// The instructions of a program. Each one refers to others by their [`Address`].
#[derive(Debug, Default)]
pub(super) struct Instructions(Vec<Instruction>);

impl Instructions {
    /// Adds an instruction and returns its address.
    pub(super) fn add(&mut self, instruction: Instruction) -> Address {
        self.0.push(instruction);
        Address(self.0.len())
    }

    /// The instruction at an address. `None` for [`Address::MATCH`].
    pub(super) fn get(&self, address: Address) -> Option<Instruction> {
        self.0.get(address.0.checked_sub(1)?).copied()
    }

    /// The instruction at an address, to complete it later. `None` for [`Address::MATCH`].
    pub(super) fn get_mut(&mut self, address: Address) -> Option<&mut Instruction> {
        self.0.get_mut(address.0.checked_sub(1)?)
    }
}

impl Program {
    /// Whether the expression is anchored at the start of the text, so that no other start has to be tried.
    pub(super) fn is_anchored(&self) -> bool {
        matches!(
            self.instructions.get(self.start),
            Some(Instruction::Assert {
                anchor: Anchor::StartOfText,
                ..
            })
        )
    }

    /// Whether a set of this program contains the character.
    pub(super) fn contains(&self, set: CharacterSet, character: char) -> bool {
        match set {
            CharacterSet::Single(single) => single == character,
            CharacterSet::Class(index) => self.classes.get(index).is_some_and(|class| class.contains(character)),
        }
    }
}
