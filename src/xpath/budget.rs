//! The budget for the work of one evaluation.

use crate::{definition::Limits, error::Limit, xpath::sequence::Sequence};
use alloc::string::String;

/// The number of bytes that cost one step when they are read.
const BYTES_PER_STEP: u64 = 64;

/// The size of a compiled regular expression that doubles the price of a search, in bytes. Every further multiple adds the
/// same price again.
const PATTERN_BYTES_PER_STEP: u64 = 4 << 10;

/// The unit in which the digits of an operand are counted. A calculation costs the square of the number of units.
pub(super) const DIGITS_PER_STEP: u32 = 32;

/// The largest number of digits that a number of 128 bits can have.
const MAX_DIGITS_IN_128_BITS: u64 = 39;

/// The work that an evaluation may still do.
///
/// An evaluation pays before it does work whose amount depends on a value. It pays for each iteration of a loop, for each
/// text that it reads or builds, and for each number that it copies. So neither the time nor the memory of an evaluation
/// exceeds what the limits allow.
#[derive(Clone, Debug)]
pub(crate) struct Budget {
    /// The steps that are left. Each expression that is evaluated, each predicate and each item that is visited costs one.
    steps: u64,
    /// The number of items that may still be put into sequences.
    items: u64,
    /// The bytes of text that may still be built. The digits of copied numbers count as well.
    text: u64,
    /// The largest number of digits of an operand in an exact calculation. This one is not used up.
    digits: u64,
    /// The steps that are left for regular expressions with a back-reference.
    backtracking: u64,
}

impl Budget {
    /// The budget of one evaluation within these limits.
    pub(crate) fn new(limits: &Limits) -> Budget {
        Budget {
            steps: limits.assertions.steps,
            items: limits.assertions.items,
            text: limits.assertions.built_text,
            digits: limits.assertions.digits,
            backtracking: limits.assertions.backtracking_steps,
        }
    }

    /// Pays one step, for an expression or an item.
    pub(super) fn step(&mut self) -> Result<(), Limit> {
        take(&mut self.steps, 1)
    }

    /// Pays one step for each item of a sequence. A range costs a single step, because all of its items have the same type.
    pub(super) fn visit(&mut self, sequence: &Sequence<'_>) -> Result<(), Limit> {
        match sequence {
            Sequence::Range(_) => self.step(),
            Sequence::AtMostOne(_) | Sequence::Values(_) | Sequence::Borrowed(_) | Sequence::Owned(_) => {
                take(&mut self.steps, u64::try_from(sequence.len()).unwrap_or(u64::MAX))
            }
        }
    }

    /// Pays for reading this many bytes of a text, of octets or of digits.
    pub(super) fn read(&mut self, bytes: usize) -> Result<(), Limit> {
        take(&mut self.steps, bytes as u64 / BYTES_PER_STEP)
    }

    /// Pays for searching this many bytes of a text for a regular expression whose compiled form may take `size` bytes. In
    /// the worst case the search compares each byte of the text with each part of the compiled form.
    pub(super) fn search(&mut self, bytes: usize, size: u64) -> Result<(), Limit> {
        let blocks = 1 + bytes as u64 / BYTES_PER_STEP;
        take(&mut self.steps, blocks.saturating_mul(1 + size / PATTERN_BYTES_PER_STEP))
    }

    /// The steps that are left for regular expressions with a back-reference. The backtracking matcher takes its steps from
    /// them.
    pub(super) fn backtracking(&mut self) -> &mut u64 {
        &mut self.backtracking
    }

    /// Pays for the memory of this many items in a sequence.
    pub(super) fn allocate_items(&mut self, items: u128) -> Result<(), Limit> {
        take(&mut self.items, u64::try_from(items).unwrap_or(u64::MAX))
    }

    /// Pays for building a text of this many bytes, or for copying a number with this many digits. This costs both memory and
    /// steps.
    pub(super) fn build_text(&mut self, bytes: usize) -> Result<(), Limit> {
        take(&mut self.text, bytes as u64)?;
        self.read(bytes)
    }

    /// Pays for a part of a text and appends it.
    pub(super) fn append(&mut self, text: &mut String, part: &str) -> Result<(), Limit> {
        self.build_text(part.len())?;
        text.push_str(part);
        Ok(())
    }

    /// Whether a number of 128 bits can already have more digits than an operand may have.
    pub(super) fn limits_128_bits(&self) -> bool {
        self.digits < MAX_DIGITS_IN_128_BITS
    }

    /// Checks the number of digits of the longer operand of a calculation. This costs nothing.
    pub(super) fn allow_digits(&self, digits: u64) -> Result<(), Limit> {
        if digits > self.digits { Err(Limit::AssertionDigits) } else { Ok(()) }
    }

    /// Pays for a calculation whose longer operand has this many digits.
    pub(super) fn calculate(&mut self, digits: u64) -> Result<(), Limit> {
        self.allow_digits(digits)?;
        let units = digits / u64::from(DIGITS_PER_STEP);
        take(&mut self.steps, units.saturating_mul(units))
    }
}

/// Takes an amount out of what is left. The error is that less than that is left.
fn take(left: &mut u64, amount: u64) -> Result<(), Limit> {
    *left = left.checked_sub(amount).ok_or(Limit::AssertionBudget)?;
    Ok(())
}
