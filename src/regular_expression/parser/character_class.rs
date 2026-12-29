//! The parser of character class expressions (XSD 1.1 Part 2 section G.4.1).

use crate::{
    regular_expression::{
        dialect::Whitespace,
        fault::{Fault, SyntaxRule},
        parser::{Parser, escape::Escape},
        parts::{Part, Sign},
    },
    xml_chars::is_char,
};
use core::mem;

/// What ends a character group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GroupEnd {
    /// The closing bracket of the character class expression.
    Bracket,
    /// The `-[` that starts a character class expression to subtract.
    Subtraction,
}

/// The last character of a range, with its position for an error.
struct RangeEnd {
    /// The byte offset of the character. For an escape it is the one after the backslash.
    position: usize,
    /// The character, with an escape resolved.
    character: char,
}

impl Parser<'_, '_> {
    /// Reads a `charClassExpr` (production 75), including the ones that are subtracted from it.
    pub(super) fn character_class(&mut self) -> Result<(), Fault> {
        let whitespace = mem::replace(&mut self.whitespace, Whitespace::Significant);
        self.advance();
        let mut subtractions = 0;
        while self.character_group()? == GroupEnd::Subtraction {
            subtractions += 1;
            self.parts.check_nesting(self.nesting + subtractions);
        }
        for _ in 0..subtractions {
            self.expect(']')?;
            self.parts.push(Part::EndClass);
        }
        self.whitespace = whitespace;
        Ok(())
    }

    /// Reads a `charGroup` (production 76) and what ends it.
    ///
    /// A `^` at the start makes the group negative. A second `^` after it is an ordinary member.
    fn character_group(&mut self) -> Result<GroupEnd, Fault> {
        let mut sign = Sign::Positive;
        if self.peek() == Some('^') {
            self.advance();
            sign = Sign::Negative;
        }
        self.parts.push(Part::StartClass(sign));
        if self.peek() == Some(']') {
            return Err(self.fault(SyntaxRule::EmptyGroup));
        }
        if self.rest.as_str().starts_with("-[") {
            self.advance();
            return Err(self.fault(SyntaxRule::EmptyGroup));
        }
        loop {
            self.character_group_part()?;
            if self.peek() == Some(']') {
                self.advance();
                self.parts.push(Part::EndCharacterGroup);
                self.parts.push(Part::EndClass);
                return Ok(GroupEnd::Bracket);
            }
            if self.rest.as_str().starts_with("-[") {
                self.advance();
                self.advance();
                self.parts.push(Part::EndCharacterGroup);
                self.parts.push(Part::Subtraction);
                return Ok(GroupEnd::Subtraction);
            }
        }
    }

    /// Reads a `charGroupPart` (production 79), which is a single character, a range or an escape for several characters.
    ///
    /// Section G.4.1 has rules for a hyphen after a single character. They decide whether it makes a range, stands for itself
    /// or starts a subtraction.
    fn character_group_part(&mut self) -> Result<(), Fault> {
        let is_hyphen = self.peek() == Some('-');
        let first = match self.peek() {
            None => return Err(self.fault(SyntaxRule::Character(']'))),
            Some('[') => return Err(self.fault(SyntaxRule::Metacharacter)),
            Some('\\') => {
                self.advance();
                match self.escape()? {
                    Escape::Character(character) => character,
                    Escape::Set(set) => {
                        self.parts.push(Part::Set(set));
                        return Ok(());
                    }
                }
            }
            Some(character) => self.unescaped(character)?,
        };
        let last = match self.rest.as_str().strip_prefix('-') {
            None => first,
            Some(after) if after.starts_with('[') => first,
            Some(after) if after.starts_with(']') || after.starts_with("-[") => {
                self.advance();
                self.push_range('-', '-');
                first
            }
            Some(_) => {
                self.advance();
                if is_hyphen {
                    return Err(self.fault_after_hyphen());
                }
                let last = self.range_end(first)?;
                if last.character < first {
                    return Err(Fault {
                        position: last.position,
                        rule: SyntaxRule::RangeOrder,
                    });
                }
                last.character
            }
        };
        self.push_range(first, last);
        Ok(())
    }

    /// Reads the last character of a range that starts with `first`.
    fn range_end(&mut self, first: char) -> Result<RangeEnd, Fault> {
        let mut position = self.position();
        let character = match self.peek() {
            None => return Err(self.fault(SyntaxRule::Range)),
            Some('-') => return Err(self.fault_after_hyphen()),
            // The highest character that an escape stands for is `}`. After a higher one no escape can end the range, so the
            // backslash is already wrong.
            Some('\\') if first > '}' => {
                self.advance();
                let rule = match self.escape() {
                    Ok(Escape::Character(_)) => SyntaxRule::RangeOrder,
                    Ok(Escape::Set(_)) | Err(_) => SyntaxRule::Range,
                };
                return Err(Fault { position, rule });
            }
            Some('\\') => {
                self.advance();
                position = self.position();
                if matches!(self.peek(), Some('p' | 'P')) {
                    // An escape for several characters cannot end a range, whatever name follows.
                    return Err(self.fault(SyntaxRule::Range));
                }
                match self.escape()? {
                    Escape::Character(character) => character,
                    Escape::Set(_) => {
                        return Err(Fault {
                            position,
                            rule: SyntaxRule::Range,
                        });
                    }
                }
            }
            Some(character) => self.unescaped(character)?,
        };
        Ok(RangeEnd { position, character })
    }

    /// The syntax error for a hyphen that stands where a range needs a single character.
    ///
    /// The error is at the character after the hyphen. The hyphen itself could still be right, because a `[` after it would
    /// make it the start of a subtraction.
    fn fault_after_hyphen(&mut self) -> Fault {
        if self.peek() == Some('-') {
            self.advance();
        }
        self.fault(SyntaxRule::Range)
    }

    /// Reads a `SingleCharNoEsc` (production 82), a character that stands for itself without a backslash.
    fn unescaped(&mut self, character: char) -> Result<char, Fault> {
        if !is_char(character) {
            return Err(self.fault(SyntaxRule::XmlCharacter));
        }
        self.advance();
        Ok(character)
    }
}
