//! The reading of a literal, once from its start to its end.
//!
//! A [`Scanner`] stands somewhere in the literal and moves on over what the grammar has next. Where the literal has
//! something else it returns a [`Fault`] with the place. The scanners of the productions are built from it. They return
//! what they read together with the match, so no byte is read again to find a value.
#![expect(
    clippy::inline_always,
    reason = "with a hint alone the scanner goes through memory between two steps, and the check of a dateTime takes 1.3 times the instructions"
)]

use crate::{
    kernel::{
        digits::number_of,
        number::whole,
        number_form::digit_run,
        two_digits::{numbers_of, word},
    },
    scan::fault::{Expected, Fault},
};
use core::ops::RangeInclusive;

pub(crate) mod fault;
pub(crate) mod numeral;

/// A place in a literal, with everything before it read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Scanner<'a> {
    /// The bytes from the place on.
    rest: &'a [u8],
    /// The number of bytes of the whole literal.
    length: usize,
}

impl<'a> Scanner<'a> {
    /// The start of the literal.
    #[inline]
    pub(crate) fn new(literal: &'a str) -> Scanner<'a> {
        Scanner::at(literal, 0)
    }

    /// The place at `position`, which is a byte offset in the literal. A position beyond the end is the end, where a
    /// literal that stops too early has its fault.
    #[inline]
    pub(crate) fn at(literal: &'a str, position: usize) -> Scanner<'a> {
        Scanner {
            rest: literal.as_bytes().get(position..).unwrap_or_default(),
            length: literal.len(),
        }
    }

    /// The byte offset of the place.
    #[inline]
    pub(crate) fn position(&self) -> usize {
        self.length - self.rest.len()
    }

    /// The next byte, which stays unread. `None` at the end.
    #[inline]
    pub(crate) fn peek(&self) -> Option<u8> {
        self.rest.first().copied()
    }

    /// Moves over the next byte when it is `byte`, and says whether it was.
    #[inline]
    pub(crate) fn eat(&mut self, byte: u8) -> bool {
        if let Some((&first, rest)) = self.rest.split_first()
            && first == byte
        {
            self.rest = rest;
            true
        } else {
            false
        }
    }

    /// Moves over `byte`, an ASCII character that has to be next.
    #[inline]
    pub(crate) fn expect(&mut self, byte: u8) -> Result<(), Fault> {
        if self.eat(byte) { Ok(()) } else { Err(self.fault(Expected::Character(byte))) }
    }

    /// Checks that the whole literal is read. `reason` is what a refusal says about a rest.
    #[inline]
    pub(crate) fn end(&self, reason: Expected) -> Result<(), Fault> {
        if self.rest.is_empty() { Ok(()) } else { Err(self.fault(reason)) }
    }

    /// The most characters that [`digit_run`](Scanner::digit_run) looks at one after the other. A short text that comes to it likely
    /// has a fault.
    pub(crate) const FEW_DIGITS: usize = 16;

    /// Moves over all digits that are next. `None` when there are none.
    #[inline]
    pub(crate) fn digit_run(&mut self) -> Option<&'a [u8]> {
        // The most common fault of all is a text that does not start as a number does.
        self.peek().filter(u8::is_ascii_digit)?;
        let start = self.rest;
        if start.len() > Scanner::FEW_DIGITS {
            self.rest = start.get(digit_run(start)..).unwrap_or_default();
        } else {
            while let [b'0'..=b'9', rest @ ..] = self.rest {
                self.rest = rest;
            }
        }
        start.get(..start.len() - self.rest.len())
    }

    /// Moves over all digits that are next, and appends them to `number`. `None` when no digit is next.
    ///
    /// The number is exact as long as it has at most 19 digits. Beyond that it wraps around, so a caller who needs it
    /// counts the digits.
    #[inline(always)]
    pub(crate) fn digits(&mut self, mut number: u64) -> Option<Digits<'a>> {
        let start = *self;
        // Many runs are short, and one comparison is enough to go on digit by digit.
        if let [_, _, _, _, ..] = self.rest {
            while let Some(digits) = self.eight_digits() {
                number = number.wrapping_mul(100_000_000).wrapping_add(digits);
            }
            if let Some(digits) = self.four_digits() {
                number = number.wrapping_mul(10_000).wrapping_add(u64::from(digits));
            }
        }
        let number = self.single_digits(number);
        self.digits_since(start, number)
    }

    /// Moves over all digits that are next, one at a time, and returns `number` with them behind it, modulo 2^64.
    #[inline]
    fn single_digits(&mut self, mut number: u64) -> u64 {
        while let Some((&byte, rest)) = self.rest.split_first() {
            let digit = u64::from(byte).wrapping_sub(u64::from(b'0'));
            if digit > 9 {
                break;
            }
            number = number.wrapping_mul(10).wrapping_add(digit);
            self.rest = rest;
        }
        number
    }

    /// The digits from `start` to this place with their number. `None` when there are none.
    #[inline]
    fn digits_since(&self, start: Scanner<'a>, number: u64) -> Option<Digits<'a>> {
        // The rest is the end of what `start` has before it, so the range always exists.
        let text = start.rest.get(..start.rest.len() - self.rest.len()).filter(|text| !text.is_empty())?;
        Some(Digits { text, number })
    }

    /// Moves over the next eight bytes when all of them are digits, and returns their number.
    #[inline]
    fn eight_digits(&mut self) -> Option<u64> {
        let (bytes, rest) = self.rest.split_first_chunk::<8>()?;
        // A digit becomes its value, and every other byte becomes 10 or more.
        let number = number_of(u64::from_le_bytes(*bytes) ^ 0x3030_3030_3030_3030)?;
        self.rest = rest;
        Some(number.into())
    }

    /// Moves over the next four bytes when all of them are digits, and returns their number.
    #[inline]
    pub(crate) fn four_digits(&mut self) -> Option<u16> {
        let (digits, rest) = self.rest.split_first_chunk::<4>()?;
        let number = whole::four_digits(*digits)?;
        self.rest = rest;
        Some(number)
    }

    /// Moves over a text of `form`, in which each `0` stands for any digit and every other character for itself. `None`
    /// when the text differs, with nothing read.
    ///
    /// The element `i` of the answer is the number that the digits at `i` and `i + 1` of the text write.
    #[inline]
    pub(crate) fn form<const N: usize>(&mut self, form: &[u8; N]) -> Option<[u8; 8]> {
        const { assert!(N <= 8, "a form has at most eight characters") };
        let (text, rest) = self.rest.split_first_chunk::<N>()?;
        let numbers = numbers_of(word(text), &word(form).to_le_bytes())?;
        self.rest = rest;
        Some(numbers)
    }

    /// Moves over a number of two digits that lies in `range`, which starts below 10.
    ///
    /// `reason` is what a refusal says about two digits outside the range.
    #[inline]
    pub(crate) fn two_digits(&mut self, range: RangeInclusive<u8>, reason: Expected) -> Result<u8, Fault> {
        if let Some((&[tens, units], rest)) = self.rest.split_first_chunk() {
            let (tens, units) = (tens.wrapping_sub(b'0'), units.wrapping_sub(b'0'));
            if tens <= 9 && units <= 9 {
                let number = tens * 10 + units;
                if range.contains(&number) {
                    self.rest = rest;
                    return Ok(number);
                }
            }
        }
        Err(self.two_digits_fault(*range.end(), reason))
    }

    /// The fault of what [`two_digits`](Scanner::two_digits) refuses for a range up to `last`.
    ///
    /// It is at the first byte when no number of the range starts with that digit, and at the second byte otherwise.
    #[cold]
    pub(crate) fn two_digits_fault(mut self, last: u8, reason: Expected) -> Fault {
        let digit = |byte: u8| byte.checked_sub(b'0').filter(|digit| *digit <= 9);
        let Some(tens) = self.peek().and_then(digit) else {
            return self.fault(Expected::Digit);
        };
        if tens * 10 > last {
            return self.fault(reason);
        }
        self.eat(b'0' + tens);
        match self.peek().and_then(digit) {
            Some(_) => self.fault(reason),
            None => self.fault(Expected::Digit),
        }
    }

    /// The fault at the place. Whitespace around the literal goes before `reason`.
    ///
    /// It takes the scanner by value, as every function beside the common path does, because a scanner that is lent
    /// lives in memory.
    #[cold]
    pub(crate) fn fault(self, reason: Expected) -> Fault {
        let position = self.position();
        Fault {
            position,
            reason: reason.or_white_space(position, self.rest),
        }
    }
}

/// Digits that a scanner moved over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Digits<'a> {
    /// The digits as written, at least one.
    pub(crate) text: &'a [u8],
    /// The number that they write behind those that were given, modulo 2^64.
    pub(crate) number: u64,
}

/// The index of the first byte that `is_stop` picks, or the number of bytes.
///
/// It asks for 16 bytes at once before it looks for the one, because a compiler turns that into vector instructions.
#[inline]
pub(crate) fn find(bytes: &[u8], is_stop: impl Fn(u8) -> bool) -> usize {
    let (blocks, _) = bytes.as_chunks::<16>();
    let has_stop = |block: &[u8; 16]| block.iter().fold(false, |found, &byte| found | is_stop(byte));
    let clear = 16 * blocks.iter().take_while(|block| !has_stop(block)).count();
    let rest = bytes.split_at(clear).1;
    clear + rest.iter().position(|&byte| is_stop(byte)).unwrap_or(rest.len())
}

#[cfg(test)]
mod tests;
