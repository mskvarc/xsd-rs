//! The compiler, which writes the parts of a regular expression in the syntax of the crate `regex` and compiles them there.

use crate::{
    error::Limit,
    regular_expression::{
        ascii_automaton::{AsciiAutomaton, LARGEST},
        compiler::character_group::{CharacterGroup, write_character},
        parts::{Greediness, GroupKind, Part, Quantifier, Sign},
    },
};
use alloc::{format, vec::Vec};
use core::fmt;
use regex::{Regex, RegexBuilder};

mod character_group;

/// How many times the limit for the compiled form is as large as the table of an automaton, at the least. The table is not a part
/// of what that limit bounds, so it adds little to it.
const SMALL_PART: u64 = 8;

/// The forms of an expression that has to match a whole text.
#[derive(Debug)]
pub(super) struct Compiled {
    /// The automaton that is asked first. `None` for an expression that is too large for it.
    ascii: Option<AsciiAutomaton>,
    /// The expression in the crate `regex`, which knows every text.
    regex: Regex,
}

impl Compiled {
    /// Whether the expression matches the whole text.
    #[inline]
    pub(super) fn matches(&self, text: &str) -> bool {
        let answer = self.ascii.as_ref().and_then(|ascii| ascii.matches(text));
        answer.unwrap_or_else(|| self.regex.is_match(text))
    }

    /// The answers of both forms, that of the automaton first.
    #[cfg(test)]
    pub(super) fn answers(&self, text: &str) -> (Option<bool>, bool) {
        (self.ascii.as_ref().and_then(|ascii| ascii.matches(text)), self.regex.is_match(text))
    }
}

/// Compiles an expression that is anchored at both ends, so it has to match a whole text. The form in the crate `regex` takes at
/// most `size` bytes, and an automaton beside it takes at most an eighth of that.
pub(super) fn compile(parts: Vec<Part>, size: u64) -> Result<Compiled, Limit> {
    let ascii = if size / SMALL_PART >= LARGEST as u64 {
        AsciiAutomaton::new(&parts)
    } else {
        None
    };
    Ok(Compiled {
        ascii,
        regex: compile_for_every_text(parts, size)?,
    })
}

/// Compiles an expression that is anchored at both ends in the crate `regex`.
fn compile_for_every_text(parts: Vec<Part>, size: u64) -> Result<Regex, Limit> {
    let pattern = format!(r"\A(?:{})\z", Translation::new(&parts));
    // The crate `regex` needs several times the memory of the parts from here on, so they are freed first.
    drop(parts);
    let mut builder = RegexBuilder::new(&pattern);
    builder.size_limit(usize::try_from(size).unwrap_or(usize::MAX));
    // The parser has limited the nesting. The crate counts differently and adds a level for each quantifier and each `|`.
    builder.nest_limit(u32::MAX);
    // The pattern is well formed, so the crate can only refuse it for its size.
    builder.build().map_err(|_| Limit::PatternSize)
}

/// A list of parts that `Display` writes in the syntax of the crate `regex`.
///
/// Every character but the letters and digits of ASCII is written as its code point, so none of them is taken for syntax.
pub(super) struct Translation<'p>(&'p [Part]);

impl Translation<'_> {
    /// The translation of a whole expression, or of one unit of it.
    pub(super) fn new(parts: &[Part]) -> Translation<'_> {
        Translation(parts)
    }
}

impl fmt::Display for Translation<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The character group that is open, which is written as a whole once all of its members are known.
        let mut group = None::<CharacterGroup>;
        for part in self.0 {
            match *part {
                Part::StartGroup(GroupKind::NonCapturing) => f.write_str("(?:")?,
                Part::StartGroup(GroupKind::Capturing) => f.write_str("(")?,
                Part::EndGroup => f.write_str(")")?,
                Part::Alternation => f.write_str("|")?,
                Part::Character(character) => write_character(character, f)?,
                Part::Set(set) => {
                    if let Some(group) = &mut group {
                        group.add_set(set);
                    } else {
                        let mut alone = CharacterGroup::new(Sign::Positive);
                        alone.add_set(set);
                        alone.write(f)?;
                    }
                }
                Part::StartClass(sign) => {
                    // This bracket encloses the group and what is subtracted from it. The group writes brackets of its own.
                    f.write_str("[")?;
                    group = Some(CharacterGroup::new(sign));
                }
                Part::Range(first, last) => {
                    if let Some(group) = &mut group {
                        group.add_range(first, last);
                    }
                }
                Part::EndCharacterGroup => {
                    if let Some(group) = group.take() {
                        group.write(f)?;
                    }
                }
                Part::Subtraction => f.write_str("--")?,
                Part::EndClass => f.write_str("]")?,
                Part::Quantifier(quantifier) => write_quantifier(quantifier, f)?,
                Part::StartOfText => f.write_str(r"\A")?,
                Part::EndOfText => f.write_str(r"\z")?,
                Part::StartOfLine => f.write_str(START_OF_LINE)?,
                Part::EndOfLine => f.write_str(END_OF_LINE)?,
                // The crate has no back-references and would refuse the pattern. Expressions with one never get here.
                Part::BackReference(group, _) => write!(f, r"\{group}")?,
            }
        }
        Ok(())
    }
}

/// The anchor `^` with the flag `m`. It matches at the start of the text and after each line feed, except after one that ends
/// the text (Functions and Operators section 7.6.1.1).
///
/// The crate `regex` has no assertion for "not at the end of the text". So a caller appends a sentinel to a text that
/// ends with a line feed, and the pattern asks for a character after the position. It does so with two word boundaries. One
/// of them holds in front of a word character, and the other one in front of any other character. Neither holds in front of
/// a byte that is not UTF-8.
const START_OF_LINE: &str = r"(?:\A|(?m:^)(?:\b{start}|\b{end-half}))";

/// The anchor `$` with the flag `m`. It matches in front of each line feed, and at the end of a text that does not end with
/// one.
///
/// After a last line feed comes the sentinel, so the position between the two is not the end of the text.
const END_OF_LINE: &str = "(?m:$)";

/// Writes a quantifier in braces, with a `?` after it when it is lazy.
fn write_quantifier(quantifier: Quantifier, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{{{},", quantifier.minimum)?;
    if let Some(maximum) = quantifier.maximum {
        fmt::Display::fmt(&maximum, f)?;
    }
    f.write_str(match quantifier.greediness {
        Greediness::Greedy => "}",
        Greediness::Lazy => "}?",
    })
}
