//! The parser of everything that starts with a backslash (XSD 1.1 Part 2 section G.4.2).

use crate::{
    regular_expression::{
        blocks::block,
        dialect::{Dialect, UnknownBlocks},
        fault::{Fault, SyntaxRule},
        parser::{Parser, Preceding},
        parts::{Members, Part, Set, Sign},
    },
    xml_chars::{self, NAME_CHARS, NAME_START_CHARS},
};
use alloc::string::String;
use core::{iter, slice};

/// The names of `IsCategory` (productions 88 to 95). A single letter stands for all categories that start with it. The
/// grammar leaves out `Cs`, because no text holds a surrogate.
static CATEGORIES: [&str; 36] = [
    "L", "Lu", "Ll", "Lt", "Lm", "Lo", "M", "Mn", "Mc", "Me", "N", "Nd", "Nl", "No", "P", "Pc", "Pd", "Ps", "Pe", "Pi", "Pf", "Po", "Z", "Zs", "Zl", "Zp", "S",
    "Sm", "Sc", "Sk", "So", "C", "Cc", "Cf", "Co", "Cn",
];

/// The characters of `\s`, as ranges.
static WHITE_SPACE: [(char, char); 3] = {
    let [tab, line_feed, carriage_return, space] = xml_chars::WHITE_SPACE;
    [(tab, line_feed), (carriage_return, carriage_return), (space, space)]
};

/// The range of all characters, for the escape of a block that this crate does not know.
static EVERYTHING: [(char, char); 1] = [('\0', char::MAX)];

/// The meaning of an escape.
pub(super) enum Escape {
    /// One character, from a `SingleCharEsc` (production 84) such as `\n` or `\.`.
    Character(char),
    /// A set of characters, from a `charClassEsc` (production 83) such as `\d` or `\p{Lu}`.
    Set(Set),
}

impl Parser<'_, '_> {
    /// Reads an escape outside a character class expression, where XPath also has back-references.
    pub(super) fn escaped_atom(&mut self) -> Result<Preceding, Fault> {
        self.advance();
        let part = match (self.dialect, self.peek()) {
            (Dialect::XPath(flags), Some(digit @ '1'..='9')) => Part::BackReference(self.back_reference(digit)?, flags.case),
            (Dialect::XPath(_) | Dialect::Xsd, _) => match self.escape()? {
                Escape::Character(character) => Part::Character(character),
                Escape::Set(set) => Part::Set(set),
            },
        };
        self.parts.push(part);
        Ok(Preceding::Atom)
    }

    /// Reads an escape from the character after its backslash on.
    pub(super) fn escape(&mut self) -> Result<Escape, Fault> {
        let set = |members, sign| Escape::Set(Set { members, sign });
        let escape = match (self.peek(), self.dialect) {
            (Some('n'), _) => Escape::Character('\n'),
            (Some('r'), _) => Escape::Character('\r'),
            (Some('t'), _) => Escape::Character('\t'),
            (Some(itself @ ('\\' | '|' | '.' | '-' | '^' | '?' | '*' | '+' | '{' | '}' | '(' | ')' | '[' | ']')), _)
            | (Some(itself @ '$'), Dialect::XPath(_)) => Escape::Character(itself),
            (Some('s'), _) => set(Members::Ranges(&WHITE_SPACE), Sign::Positive),
            (Some('S'), _) => set(Members::Ranges(&WHITE_SPACE), Sign::Negative),
            (Some('i'), _) => set(Members::Ranges(NAME_START_CHARS), Sign::Positive),
            (Some('I'), _) => set(Members::Ranges(NAME_START_CHARS), Sign::Negative),
            (Some('c'), _) => set(Members::Ranges(&NAME_CHARS), Sign::Positive),
            (Some('C'), _) => set(Members::Ranges(&NAME_CHARS), Sign::Negative),
            (Some('d'), _) => set(Members::Categories(&["Nd"]), Sign::Positive),
            (Some('D'), _) => set(Members::Categories(&["Nd"]), Sign::Negative),
            (Some('w'), _) => set(Members::Categories(&["P", "Z", "C"]), Sign::Negative),
            (Some('W'), _) => set(Members::Categories(&["P", "Z", "C"]), Sign::Positive),
            (Some('p'), _) => return self.property(Sign::Positive).map(Escape::Set),
            (Some('P'), _) => return self.property(Sign::Negative).map(Escape::Set),
            (Some(_) | None, Dialect::Xsd | Dialect::XPath(_)) => return Err(self.fault(SyntaxRule::Escape)),
        };
        self.advance();
        Ok(escape)
    }

    /// Reads a `catEsc` or a `complEsc` (productions 85 and 86) from its `p` or `P` on. `sign` says which of the two it is.
    fn property(&mut self, sign: Sign) -> Result<Set, Fault> {
        self.advance();
        self.expect('{')?;
        let set = if self.peek() == Some('I') {
            self.block(sign)?
        } else {
            Set {
                members: Members::Categories(slice::from_ref(self.category()?)),
                sign,
            }
        };
        self.expect('}')?;
        Ok(set)
    }

    /// Reads the name of a general category, which has one or two letters.
    fn category(&mut self) -> Result<&'static &'static str, Fault> {
        let first = self.peek().filter(|first| CATEGORIES.iter().any(|category| category.starts_with(*first)));
        let first = first.ok_or_else(|| self.fault(SyntaxRule::Property))?;
        self.advance();
        let second = self.peek().filter(|second| *second != '}');
        let category = CATEGORIES.iter().find(|category| category.chars().eq(iter::once(first).chain(second)));
        let category = category.ok_or_else(|| self.fault(SyntaxRule::Property))?;
        if second.is_some() {
            self.advance();
        }
        Ok(category)
    }

    /// Reads an `IsBlock` (production 96), the `Is` and the name of a block, and returns its characters.
    fn block(&mut self, sign: Sign) -> Result<Set, Fault> {
        self.advance();
        if self.peek() != Some('s') {
            return Err(self.fault(SyntaxRule::Property));
        }
        self.advance();
        let is_name_character = |character: char| character.is_ascii_alphanumeric() || character == '-';
        if !self.peek().is_some_and(is_name_character) {
            return Err(self.fault(SyntaxRule::Property));
        }
        let mut name = String::new();
        while let Some(character) = self.peek().filter(|character| is_name_character(*character)) {
            // The name can be as long as the expression, and the memory for it is up to three times its length while the
            // string grows. Once a limit is exceeded, the name is not needed.
            if self.parts.reserve(3) {
                name.push(character);
            }
            self.advance();
        }
        if let Some(ranges) = block(&name) {
            return Ok(Set {
                members: Members::Ranges(ranges),
                sign,
            });
        }
        self.parts.push_unknown_block(name);
        // For an unknown block `\p` and `\P` stand for the same characters (section G.4.2.4).
        Ok(Set {
            members: Members::Ranges(&EVERYTHING),
            sign: match self.unknown_blocks {
                UnknownBlocks::MatchEverything => Sign::Positive,
                UnknownBlocks::MatchNothing => Sign::Negative,
            },
        })
    }

    /// Reads the number of a back-reference that starts with `digit` (Functions and Operators section 7.6.1).
    ///
    /// Another digit belongs to the number only when that many groups have been opened already. So `\10` after one group is
    /// the back-reference `\1` and the character `0`.
    fn back_reference(&mut self, digit: char) -> Result<u32, Fault> {
        let value = |digit: char| digit.to_digit(10);
        let mut position = self.position();
        let mut number = value(digit).unwrap_or(u32::MAX);
        self.advance();
        while let Some(longer) = self.peek().and_then(value).and_then(|digit| number.checked_mul(10)?.checked_add(digit)) {
            if longer > self.groups {
                break;
            }
            position = self.position();
            number = longer;
            self.advance();
        }
        if number > self.groups || self.open_groups.binary_search(&number).is_ok() {
            return Err(Fault {
                position,
                rule: SyntaxRule::BackReference,
            });
        }
        Ok(number)
    }
}
