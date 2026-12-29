//! The assembler, which turns the parts of an expression into a program.

use crate::{
    error::Limit,
    regular_expression::{
        parts::{Greediness, Part, Quantifier},
        search::{
            backtracking::{
                anchor::Anchor,
                class::Classes,
                program::{Address, CharacterSet, Instruction, Instructions, Program},
            },
            split_last_unit,
        },
    },
};
use alloc::vec::Vec;
use core::mem;

/// Assembles the parts of an expression into a program that takes at most `size` bytes.
pub(super) fn assemble(parts: &[Part], size: u64) -> Result<Program, Limit> {
    let groups = parts.iter().filter(|part| matches!(part, Part::StartGroup(_))).count();
    let mut assembler = Assembler {
        instructions: Instructions::default(),
        classes: Classes::default(),
        bytes_left: size,
        next: Address::MATCH,
        group: OpenGroup {
            end: Address::MATCH,
            later_branches: None,
            repetition: Repetition::Once,
        },
        enclosing_groups: Vec::new(),
        unnumbered_groups: groups,
        counters: 0,
    };
    assembler.read(parts)?;
    let start = assembler.finish_branch()?;
    Ok(Program {
        instructions: assembler.instructions,
        classes: assembler.classes.into_list(),
        start,
        groups,
        counters: assembler.counters,
    })
}

/// An assembler in the middle of an expression, which it reads from the last part to the first.
///
/// Reading backwards has three advantages. The instructions after a part exist already, so each instruction knows the address
/// of the next one. A quantifier comes before the atom that it repeats. And no instruction moves once it has an address. The
/// open groups are on the heap, so deep nesting does not use up the stack of the thread.
#[derive(Debug)]
struct Assembler {
    /// The instructions so far.
    instructions: Instructions,
    /// The character classes that the instructions refer to.
    classes: Classes,
    /// The bytes of memory that are left for the instructions and the classes.
    bytes_left: u64,
    /// The first instruction for everything that has been read of the current branch and for what follows the branch.
    next: Address,
    /// The innermost group that is open, or the whole expression.
    group: OpenGroup,
    /// The groups around the innermost one, from the outside in.
    enclosing_groups: Vec<OpenGroup>,
    /// The number of groups whose opening parenthesis has not been read. It is also the number of the next group that is
    /// opened.
    unnumbered_groups: usize,
    /// The number of loops with a counter so far.
    counters: usize,
}

/// A group whose closing parenthesis has been read and whose opening one has not.
#[derive(Debug)]
struct OpenGroup {
    /// The instruction that each branch of the group continues with.
    end: Address,
    /// The first instruction for all branches after the current one. `None` when the current branch is the last one.
    later_branches: Option<Address>,
    /// How the group is repeated.
    repetition: Repetition,
}

/// How an atom is repeated whose own instructions are still missing.
#[derive(Clone, Copy, Debug)]
enum Repetition {
    /// The atom has no quantifier, or one that repeats it once.
    Once,
    /// The maximum is 0, so the atom is always skipped. The program continues at this address.
    Never(Address),
    /// The atom can be skipped. The program then continues at this address.
    Optional(Greediness, Address),
    /// The atom is the body of a loop with this counter. The address is that of the [`Loop`](Instruction::Loop).
    Counted(usize, Address),
}

impl Assembler {
    /// Assembles all parts, from the last one to the first.
    fn read(&mut self, parts: &[Part]) -> Result<(), Limit> {
        let mut quantifier = None;
        let mut rest = parts;
        while let Some((part, unit, before)) = split_last_unit(rest) {
            match part {
                Part::Quantifier(found) => quantifier = Some(found),
                Part::StartGroup(_) => self.start_group()?,
                Part::EndGroup => self.end_group(quantifier.take())?,
                Part::Alternation => {
                    self.group.later_branches = Some(self.finish_branch()?);
                    self.next = self.group.end;
                }
                Part::Character(character) => self.character(CharacterSet::Single(character), quantifier.take())?,
                Part::Set(_) | Part::StartClass(_) | Part::Range(_, _) | Part::EndCharacterGroup | Part::Subtraction | Part::EndClass => {
                    let (index, size) = self.classes.add(unit)?;
                    self.reserve(size)?;
                    self.character(CharacterSet::Class(index), quantifier.take())?;
                }
                Part::StartOfText => self.anchor(Anchor::StartOfText, quantifier.take())?,
                Part::EndOfText => self.anchor(Anchor::EndOfText, quantifier.take())?,
                Part::StartOfLine => self.anchor(Anchor::StartOfLine, quantifier.take())?,
                Part::EndOfLine => self.anchor(Anchor::EndOfLine, quantifier.take())?,
                Part::BackReference(group, case) => {
                    let group = usize::try_from(group).map_err(|_| Limit::PatternSize)?;
                    self.repeated(quantifier.take(), |next| Instruction::BackReference { group, case, next })?;
                }
            }
            rest = before;
        }
        Ok(())
    }

    /// Reads the closing parenthesis of a group, which has this quantifier after it.
    fn end_group(&mut self, quantifier: Option<Quantifier>) -> Result<(), Limit> {
        let repetition = self.end_repetition(quantifier)?;
        let next = self.next;
        // The number of the group is known once its opening parenthesis is read.
        self.add(Instruction::EndGroup { group: 0, next })?;
        let group = OpenGroup {
            end: self.next,
            later_branches: None,
            repetition,
        };
        self.enclosing_groups.push(mem::replace(&mut self.group, group));
        Ok(())
    }

    /// Reads the opening parenthesis of a group, which gives the group its number.
    fn start_group(&mut self) -> Result<(), Limit> {
        let next = self.finish_branch()?;
        let number = self.unnumbered_groups;
        self.unnumbered_groups = number.saturating_sub(1);
        if let Some(Instruction::EndGroup { group, .. }) = self.instructions.get_mut(self.group.end) {
            *group = number;
        }
        self.add(Instruction::StartGroup { group: number, next })?;
        // The parser has made sure that every group is closed, so there is always an enclosing one.
        let enclosing = self.enclosing_groups.pop();
        let group = enclosing.map(|enclosing| mem::replace(&mut self.group, enclosing));
        group.map_or(Ok(()), |group| self.start_repetition(group.repetition))
    }

    /// Completes the current branch, and returns the first instruction for this branch and all branches after it.
    fn finish_branch(&mut self) -> Result<Address, Limit> {
        let preferred = self.next;
        if let Some(fallback) = self.group.later_branches {
            self.add(Instruction::Split { preferred, fallback })?;
        }
        Ok(self.next)
    }

    /// Adds the instructions that match one character of a set, with the quantifier after it. A greedy quantifier becomes a
    /// single instruction.
    fn character(&mut self, set: CharacterSet, quantifier: Option<Quantifier>) -> Result<(), Limit> {
        match quantifier {
            Some(Quantifier {
                minimum,
                maximum,
                greediness: Greediness::Greedy,
            }) => self.add(Instruction::GreedyRun {
                set,
                minimum,
                maximum,
                next: self.next,
            }),
            Some(Quantifier {
                greediness: Greediness::Lazy, ..
            })
            | None => self.repeated(quantifier, |next| Instruction::Character { set, next }),
        }
    }

    /// Adds the instructions for an anchor with the quantifier after it.
    fn anchor(&mut self, anchor: Anchor, quantifier: Option<Quantifier>) -> Result<(), Limit> {
        self.repeated(quantifier, |next| Instruction::Assert { anchor, next })
    }

    /// Adds the instruction for an atom with the quantifier after it. `instruction` gets the address of the instruction that
    /// follows the atom.
    fn repeated(&mut self, quantifier: Option<Quantifier>, instruction: impl FnOnce(Address) -> Instruction) -> Result<(), Limit> {
        let repetition = self.end_repetition(quantifier)?;
        self.add(instruction(self.next))?;
        self.start_repetition(repetition)
    }

    /// Reads the quantifier of an atom before the atom itself, and adds the instruction that follows each iteration of a
    /// loop. [`start_repetition`](Assembler::start_repetition) completes it once the atom is there.
    fn end_repetition(&mut self, quantifier: Option<Quantifier>) -> Result<Repetition, Limit> {
        let next = self.next;
        let Some(quantifier) = quantifier else { return Ok(Repetition::Once) };
        match (quantifier.minimum, quantifier.maximum) {
            (1, Some(1)) => Ok(Repetition::Once),
            (_, Some(0)) => Ok(Repetition::Never(next)),
            (0, Some(1)) => Ok(Repetition::Optional(quantifier.greediness, next)),
            (_, _) => {
                let counter = self.counters;
                self.counters += 1;
                // The body has no instructions yet, and its address is filled in later.
                let body = Address::MATCH;
                self.add(Instruction::Loop {
                    counter,
                    quantifier,
                    body,
                    next,
                })?;
                Ok(Repetition::Counted(counter, self.next))
            }
        }
    }

    /// Adds the instruction in front of an atom that is repeated, after the instructions of the atom have been added.
    fn start_repetition(&mut self, repetition: Repetition) -> Result<(), Limit> {
        let atom = self.next;
        match repetition {
            Repetition::Once => Ok(()),
            Repetition::Never(next) => {
                self.next = next;
                Ok(())
            }
            Repetition::Optional(Greediness::Greedy, next) => self.add(Instruction::Split {
                preferred: atom,
                fallback: next,
            }),
            Repetition::Optional(Greediness::Lazy, next) => self.add(Instruction::Split {
                preferred: next,
                fallback: atom,
            }),
            Repetition::Counted(counter, address) => {
                if let Some(Instruction::Loop { body, .. }) = self.instructions.get_mut(address) {
                    *body = atom;
                }
                self.add(Instruction::EnterLoop { counter, next: address })
            }
        }
    }

    /// Adds an instruction, which becomes the next one for everything in front of it.
    fn add(&mut self, instruction: Instruction) -> Result<(), Limit> {
        self.reserve(size_of::<Instruction>())?;
        self.next = self.instructions.add(instruction);
        Ok(())
    }

    /// Takes bytes out of the memory that is left. The error is that not enough of them are left.
    fn reserve(&mut self, bytes: usize) -> Result<(), Limit> {
        self.bytes_left = self.bytes_left.checked_sub(bytes as u64).ok_or(Limit::PatternSize)?;
        Ok(())
    }
}
