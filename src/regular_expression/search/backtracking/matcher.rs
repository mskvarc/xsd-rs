//! The loop that runs a program on a text, with its backtrack stack.

use crate::{
    error::Limit,
    regular_expression::{
        case_variant::are_variants,
        dialect::Case,
        parts::{Greediness, Quantifier},
        search::{
            Captures,
            backtracking::program::{Address, CharacterSet, Instruction, Program},
        },
    },
};
use alloc::{vec, vec::Vec};

/// The state of a search. One matcher tries all start positions of the search in turn, so its memory is allocated once.
///
/// Backtracking has to be cheap, so an entry of the backtrack stack holds no copy of the groups and the counters. Instead the
/// matcher logs the old value of each one that it changes, and restores them from the log when it backtracks.
pub(super) struct Matcher<'p, 't, 's> {
    /// The program that is run.
    program: &'p Program,
    /// The text that is searched.
    text: &'t str,
    /// The steps that the search may still take.
    steps: &'s mut u64,
    /// The current position in the text, as a byte offset.
    position: usize,
    /// The state of each group by its number. The whole match has the number 0.
    groups: Vec<Group>,
    /// The state of each loop by the index of its counter.
    counters: Vec<Counter>,
    /// The alternatives that have not been tried yet. The last one is tried first.
    backtrack_stack: Vec<BacktrackPoint>,
    /// The old values of the groups and the counters that have been changed, in the order of the changes.
    undo_log: Vec<Undo>,
}

/// The state of a capture group.
#[derive(Clone, Copy, Debug, Default)]
struct Group {
    /// The position where the group started last.
    start: usize,
    /// The start and the end of the text that the group has captured last. `None` before the group has ended once.
    captured: Option<(usize, usize)>,
}

/// The state of a loop.
#[derive(Clone, Copy, Debug, Default)]
struct Counter {
    /// The number of iterations that have started.
    iterations: u64,
    /// The position where the last iteration started. An iteration that ends at the same position has matched the empty text.
    start: usize,
}

/// A state of the search to return to when the current alternative fails.
///
/// A greedy run leaves one entry for all shorter runs. Such an entry stands for every character boundary from `first` to
/// `last`, and the last one is tried first. Every other entry has the same position in both fields.
#[derive(Debug)]
struct BacktrackPoint {
    /// The instruction to continue with.
    next: Address,
    /// The lowest position in the text to return to.
    first: usize,
    /// The highest position in the text to return to.
    last: usize,
    /// The length of the undo log when the entry was pushed. Whatever was logged after that is undone.
    undo_length: usize,
}

/// The old value of a group or a counter that has been changed.
#[derive(Debug)]
enum Undo {
    /// The state of the group with this number before the change.
    Group(usize, Group),
    /// The state of the counter with this index before the change.
    Counter(usize, Counter),
}

impl<'p, 't, 's> Matcher<'p, 't, 's> {
    /// A matcher for the searches in one text, which takes its steps from `steps`. It costs one step for each group and each
    /// counter to set it up.
    pub(super) fn new(program: &'p Program, text: &'t str, steps: &'s mut u64) -> Result<Matcher<'p, 't, 's>, Limit> {
        let groups = program.groups.saturating_add(1);
        spend(steps, groups.saturating_add(program.counters) as u64)?;
        Ok(Matcher {
            program,
            text,
            steps,
            position: 0,
            groups: vec![Group::default(); groups],
            counters: vec![Counter::default(); program.counters],
            backtrack_stack: Vec::new(),
            undo_log: Vec::new(),
        })
    }

    /// The match that starts at this position, or `None` when there is none. After a failure all groups and counters are as
    /// they were before the call.
    pub(super) fn match_at(&mut self, start: usize) -> Result<Option<Captures>, Limit> {
        self.position = start;
        let mut address = self.program.start;
        while address != Address::MATCH {
            spend(self.steps, 1)?;
            let next = match self.program.instructions.get(address) {
                Some(instruction) => self.execute(instruction)?,
                None => None,
            };
            let Some(next) = next.or_else(|| self.backtrack()) else {
                return Ok(None);
            };
            address = next;
        }
        let end = self.position;
        self.update_group(0, |whole| Group {
            captured: Some((start, end)),
            ..whole
        });
        let captures = self.groups.iter().map(|group| group.captured.map(|(start, end)| start..end));
        Ok(Some(captures.collect()))
    }

    /// Executes one instruction and returns the address of the next one. `None` when the instruction fails.
    fn execute(&mut self, instruction: Instruction) -> Result<Option<Address>, Limit> {
        Ok(match instruction {
            Instruction::Character { set, next } => self.consume(set).then_some(next),
            Instruction::GreedyRun { set, minimum, maximum, next } => self.consume_run(set, minimum, maximum, next)?,
            Instruction::Assert { anchor, next } => anchor.matches_at(self.text, self.position).then_some(next),
            Instruction::BackReference { group, case, next } => self.consume_captured(group, case)?.then_some(next),
            Instruction::StartGroup { group, next } => {
                let start = self.position;
                self.update_group(group, |group| Group { start, ..group });
                Some(next)
            }
            Instruction::EndGroup { group, next } => {
                let end = self.position;
                self.update_group(group, |group| Group {
                    captured: Some((group.start, end)),
                    ..group
                });
                Some(next)
            }
            Instruction::Split { preferred, fallback } => {
                self.push_backtrack_point(fallback, self.position, self.position);
                Some(preferred)
            }
            Instruction::EnterLoop { counter, next } => {
                self.set_counter(counter, Counter::default());
                Some(next)
            }
            Instruction::Loop {
                counter,
                quantifier,
                body,
                next,
            } => self.continue_loop(counter, quantifier, body, next),
        })
    }

    /// Consumes the next character when the set contains it. Returns whether it does.
    fn consume(&mut self, set: CharacterSet) -> bool {
        let character = self.next_character().filter(|character| self.program.contains(set, *character));
        self.position += character.map_or(0, char::len_utf8);
        character.is_some()
    }

    /// Consumes the longest run of characters from the set, and pushes one entry for all shorter runs that are long enough.
    /// Each character of the run costs a step. Returns `next`, or `None` when the run is too short.
    fn consume_run(&mut self, set: CharacterSet, minimum: u32, maximum: Option<u32>, next: Address) -> Result<Option<Address>, Limit> {
        let (minimum, maximum) = (u64::from(minimum), maximum.map(u64::from));
        let mut count = 0;
        // The end of the shortest run that is allowed, and the end of the run that is one character shorter than the longest.
        let (mut first, mut last) = (None, self.position);
        loop {
            if count == minimum {
                first = Some(self.position);
            }
            let before = self.position;
            if Some(count) == maximum || !self.consume(set) {
                break;
            }
            // The step for the instruction has paid for the first character. This one pays for the character after it.
            spend(self.steps, 1)?;
            count += 1;
            last = before;
        }
        if let Some(first) = first.filter(|first| *first < self.position) {
            self.push_backtrack_point(next, first, last);
        }
        Ok(first.map(|_| next))
    }

    /// Consumes the text that a group has captured, when it stands at the current position again. Returns whether it does.
    /// Each character that is compared costs a step.
    ///
    /// A group that has captured nothing stands for the empty text, which matches everywhere (XQuery 1.0 and XPath 2.0
    /// Functions and Operators section 7.6.1).
    fn consume_captured(&mut self, group: usize, case: Case) -> Result<bool, Limit> {
        let captured = self.groups.get(group).and_then(|group| group.captured);
        let captured = captured.and_then(|(start, end)| self.text.get(start..end));
        for expected in captured.unwrap_or_default().chars() {
            spend(self.steps, 1)?;
            let is_same = |character: char| {
                character == expected
                    || match case {
                        Case::Sensitive => false,
                        Case::Insensitive => are_variants(character, expected),
                    }
            };
            let Some(character) = self.next_character().filter(|character| is_same(*character)) else {
                return Ok(false);
            };
            self.position += character.len_utf8();
        }
        Ok(true)
    }

    /// Starts the next iteration of a loop or leaves the loop, and returns the address of `body` or `next`. Where both are
    /// possible, the quantifier decides which one is tried first, and the other one is pushed onto the backtrack stack.
    ///
    /// An unbounded loop ends after an iteration that has matched the empty text, once there are enough of them. Otherwise it
    /// would never end.
    fn continue_loop(&mut self, counter: usize, quantifier: Quantifier, body: Address, next: Address) -> Option<Address> {
        let Counter { iterations, start } = *self.counters.get(counter)?;
        let is_enough = iterations >= u64::from(quantifier.minimum);
        let is_over = match quantifier.maximum {
            Some(maximum) => iterations >= u64::from(maximum),
            None => is_enough && iterations > 0 && start == self.position,
        };
        if is_over {
            return Some(next);
        }
        let start = self.position;
        self.set_counter(
            counter,
            Counter {
                iterations: iterations + 1,
                start,
            },
        );
        if !is_enough {
            return Some(body);
        }
        let (preferred, fallback) = match quantifier.greediness {
            Greediness::Greedy => (body, next),
            Greediness::Lazy => (next, body),
        };
        self.push_backtrack_point(fallback, self.position, self.position);
        Some(preferred)
    }

    /// The character at the current position. `None` at the end of the text.
    fn next_character(&self) -> Option<char> {
        self.text.get(self.position..)?.chars().next()
    }

    /// Pushes an entry onto the backtrack stack. It continues with `next` at each character boundary from `last` down to
    /// `first`.
    fn push_backtrack_point(&mut self, next: Address, first: usize, last: usize) {
        self.backtrack_stack.push(BacktrackPoint {
            next,
            first,
            last,
            undo_length: self.undo_log.len(),
        });
    }

    /// Pops the last entry of the backtrack stack, restores its state and returns its instruction. When the stack is empty,
    /// the state before the first instruction is restored and the result is `None`.
    fn backtrack(&mut self) -> Option<Address> {
        let point = self.backtrack_stack.pop();
        let undo_length = point.as_ref().map_or(0, |point| point.undo_length);
        for undo in self.undo_log.drain(undo_length..).rev() {
            match undo {
                Undo::Group(number, before) => {
                    if let Some(group) = self.groups.get_mut(number) {
                        *group = before;
                    }
                }
                Undo::Counter(index, before) => {
                    if let Some(counter) = self.counters.get_mut(index) {
                        *counter = before;
                    }
                }
            }
        }
        let point = point?;
        self.position = point.last;
        if point.first < point.last {
            let given_back = self.text.get(..point.last)?.chars().next_back().map_or(0, char::len_utf8);
            self.backtrack_stack.push(BacktrackPoint {
                last: point.last - given_back,
                ..point
            });
        }
        Some(point.next)
    }

    /// Changes the state of a group and logs the old one.
    fn update_group(&mut self, number: usize, update: impl FnOnce(Group) -> Group) {
        if let Some(group) = self.groups.get_mut(number) {
            self.undo_log.push(Undo::Group(number, *group));
            *group = update(*group);
        }
    }

    /// Sets the state of a counter and logs the old one.
    fn set_counter(&mut self, index: usize, state: Counter) {
        if let Some(counter) = self.counters.get_mut(index) {
            self.undo_log.push(Undo::Counter(index, *counter));
            *counter = state;
        }
    }
}

/// Takes steps for the work that follows. The error is that not enough of them are left.
fn spend(steps: &mut u64, count: u64) -> Result<(), Limit> {
    *steps = steps.checked_sub(count).ok_or(Limit::AssertionBudget)?;
    Ok(())
}
