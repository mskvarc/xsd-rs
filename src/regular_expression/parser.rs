//! The parser, which turns the text of a regular expression into parts and reports the position of every syntax error.

use crate::{
    error::Limit,
    regular_expression::{
        case_variant,
        dialect::{Anchors, Case, Dialect, UnknownBlocks, Whitespace, Wildcard},
        fault::{Fault, SyntaxRule},
        parts::{Greediness, GroupKind, Members, Part, Parts, Quantifier, Set, Sign},
    },
    xml_chars::{WHITE_SPACE, is_char},
};
use alloc::vec::Vec;
use core::str::Chars;

mod character_class;
mod escape;

/// The largest number of groups and character classes that may be open at once.
///
/// The compiler of the crate `regex` recurses for each level and takes up to 29 KiB of the stack for it in a build without
/// optimization. The main thread of a program on Windows has 1 MiB, and the deepest expression leaves nearly a third of that
/// to the caller. The limit counts parentheses in the text, so a redundant group counts as well.
pub(super) const MAX_NESTING: usize = 24;

/// Parses an expression and appends its parts to `parts`, which can already hold those of other expressions.
///
/// The parser reads the whole text even after a limit is exceeded. So a text that is not a regular expression gets a syntax
/// error, however long it is.
pub(super) fn parse(expression: &str, dialect: Dialect, unknown_blocks: UnknownBlocks, parts: &mut Parts) -> Result<(), Fault> {
    let mut parser = Parser {
        length: expression.len(),
        rest: expression.chars(),
        dialect,
        whitespace: match dialect {
            Dialect::Xsd => Whitespace::Significant,
            Dialect::XPath(flags) => flags.whitespace,
        },
        unknown_blocks,
        parts,
        nesting: 0,
        groups: 0,
        open_groups: Vec::new(),
    };
    parser.expression()
}

/// A parser in the middle of an expression.
struct Parser<'e, 'p> {
    /// The length of the whole expression in bytes.
    length: usize,
    /// The characters that have not been read yet.
    rest: Chars<'e>,
    /// The language of the expression.
    dialect: Dialect,
    /// What whitespace means at the current position. It is always significant in a character class expression.
    whitespace: Whitespace,
    /// What an escape for an unknown block matches.
    unknown_blocks: UnknownBlocks,
    /// The parts read so far.
    parts: &'p mut Parts,
    /// The number of groups that are open.
    nesting: usize,
    /// The number of groups that have been opened so far, which is the number of the latest one.
    groups: u32,
    /// The numbers of the open groups in rising order. Groups beyond the limit of nesting are left out.
    open_groups: Vec<u32>,
}

/// What precedes a position outside a character class expression. It decides whether a quantifier can follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Preceding {
    /// An atom without a quantifier, so one can follow.
    Atom,
    /// The opening parenthesis of a group. A `?` here gets an error of its own.
    GroupStart,
    /// The start of a branch, or a quantifier. A quantifier has nothing to repeat here.
    Other,
}

/// The digits of a decimal number of any length, without leading zeros.
#[derive(Clone, Copy, Debug)]
struct Digits<'e> {
    /// The rest of the expression from the first digit on. Ignored whitespace can stand between two digits.
    text: &'e str,
    /// The number of digits.
    count: usize,
}

impl Digits<'_> {
    /// The values of the digits, from the first one to the last.
    fn values(&self) -> impl Iterator<Item = u32> {
        self.text.chars().filter_map(|character| character.to_digit(10)).take(self.count)
    }

    /// The number, or `None` when it does not fit 32 bits.
    fn value(self) -> Option<u32> {
        self.values().try_fold(0_u32, |number, digit| number.checked_mul(10)?.checked_add(digit))
    }

    /// Whether the number is less than another one. The number with more digits is larger. With as many digits, the first
    /// digit that differs decides.
    fn is_less_than(self, other: Digits<'_>) -> bool {
        self.count.cmp(&other.count).then_with(|| self.values().cmp(other.values())).is_lt()
    }
}

impl<'e> Parser<'e, '_> {
    /// Reads the whole text as a `regExp` (XSD 1.1 Part 2 section G.1, production 64).
    fn expression(&mut self) -> Result<(), Fault> {
        let mut preceding = Preceding::Other;
        while let Some(character) = self.peek() {
            preceding = match character {
                '(' => self.start_group(),
                ')' => self.end_group()?,
                '|' => self.alternation(),
                '?' | '*' | '+' | '{' => self.quantifier(character, preceding)?,
                other => self.atom(other)?,
            };
        }
        if self.nesting == 0 {
            Ok(())
        } else {
            Err(self.fault(SyntaxRule::Character(')')))
        }
    }

    /// Reads the opening parenthesis of a group and gives the group its number.
    fn start_group(&mut self) -> Preceding {
        self.advance();
        self.groups = self.groups.saturating_add(1);
        self.nesting += 1;
        if self.parts.check_nesting(self.nesting) {
            self.open_groups.push(self.groups);
        }
        self.parts.push(Part::StartGroup(match self.dialect {
            Dialect::Xsd => GroupKind::NonCapturing,
            Dialect::XPath(_) => GroupKind::Capturing,
        }));
        Preceding::GroupStart
    }

    /// Reads the closing parenthesis of a group.
    fn end_group(&mut self) -> Result<Preceding, Fault> {
        if self.nesting == 0 {
            return Err(self.fault(SyntaxRule::Parenthesis));
        }
        // A group beyond the limit of nesting was never added to the list.
        if self.open_groups.len() == self.nesting {
            self.open_groups.pop();
        }
        self.nesting -= 1;
        self.advance();
        self.parts.push(Part::EndGroup);
        Ok(Preceding::Atom)
    }

    /// Reads the `|` between two branches.
    fn alternation(&mut self) -> Preceding {
        self.advance();
        self.parts.push(Part::Alternation);
        Preceding::Other
    }

    /// Reads a `quantifier` (production 67) that starts with `first`. In XPath a `?` after it makes it lazy.
    fn quantifier(&mut self, first: char, preceding: Preceding) -> Result<Preceding, Fault> {
        match preceding {
            Preceding::Atom => {}
            Preceding::GroupStart if first == '?' => return Err(self.fault(SyntaxRule::Group)),
            Preceding::GroupStart | Preceding::Other => return Err(self.fault(SyntaxRule::Quantifier)),
        }
        self.advance();
        let (minimum, maximum) = match first {
            '?' => (0, Some(1)),
            '*' => (0, None),
            '+' => (1, None),
            _brace => self.quantity()?,
        };
        let greediness = match (self.dialect, self.peek()) {
            (Dialect::XPath(_), Some('?')) => {
                self.advance();
                Greediness::Lazy
            }
            (Dialect::XPath(_) | Dialect::Xsd, _) => Greediness::Greedy,
        };
        self.parts.push(Part::Quantifier(Quantifier { minimum, maximum, greediness }));
        Ok(Preceding::Other)
    }

    /// Reads a `quantity` (production 68) and the closing brace. Returns the smallest and the largest number of repetitions.
    fn quantity(&mut self) -> Result<(u32, Option<u32>), Fault> {
        let minimum = self.digits()?;
        let maximum = match self.peek() {
            Some('}') => Some(minimum),
            Some(',') => {
                self.advance();
                if self.peek() == Some('}') { None } else { Some(self.digits()?) }
            }
            Some(_) | None => return Err(self.fault(SyntaxRule::Quantity)),
        };
        if self.peek() != Some('}') {
            return Err(self.fault(SyntaxRule::Quantity));
        }
        if maximum.is_some_and(|maximum| maximum.is_less_than(minimum)) {
            return Err(self.fault(SyntaxRule::QuantityOrder));
        }
        self.advance();
        Ok((self.repetitions(minimum), maximum.map(|maximum| self.repetitions(maximum))))
    }

    /// Reads a `QuantExact` (production 71), which is one digit or more.
    fn digits(&mut self) -> Result<Digits<'e>, Fault> {
        if !self.peek().is_some_and(|character| character.is_ascii_digit()) {
            return Err(self.fault(SyntaxRule::Quantity));
        }
        while self.peek() == Some('0') {
            self.advance();
        }
        let mut digits = Digits {
            text: self.rest.as_str(),
            count: 0,
        };
        while self.peek().is_some_and(|character| character.is_ascii_digit()) {
            self.advance();
            digits.count += 1;
        }
        Ok(digits)
    }

    /// The number of repetitions that these digits give. A number that does not fit 32 bits exceeds the limit of the size.
    fn repetitions(&mut self, digits: Digits<'_>) -> u32 {
        digits.value().unwrap_or_else(|| {
            self.parts.exceed(Limit::PatternSize);
            u32::MAX
        })
    }

    /// Reads an `atom` (production 72) that starts with `first` and is not a group.
    fn atom(&mut self, first: char) -> Result<Preceding, Fault> {
        let part = match (first, self.dialect) {
            ('\\', _) => return self.escaped_atom(),
            ('[', _) => return self.character_class().map(|()| Preceding::Atom),
            (']' | '}', _) => return Err(self.fault(SyntaxRule::Metacharacter)),
            ('.', Dialect::Xsd) => Part::Set(all_but(&[('\n', '\n'), ('\r', '\r')])),
            // In XPath the wildcard excludes only the line feed (Functions and Operators section 7.6.1.1).
            ('.', Dialect::XPath(flags)) => Part::Set(all_but(match flags.wildcard {
                Wildcard::AllButLineFeed => &[('\n', '\n')],
                Wildcard::Everything => &[],
            })),
            ('^', Dialect::XPath(flags)) => match flags.anchors {
                Anchors::Text => Part::StartOfText,
                Anchors::Lines => Part::StartOfLine,
            },
            ('$', Dialect::XPath(flags)) => match flags.anchors {
                Anchors::Text => Part::EndOfText,
                Anchors::Lines => Part::EndOfLine,
            },
            (other, Dialect::Xsd | Dialect::XPath(_)) if is_char(other) => {
                self.advance();
                self.push_character(other);
                return Ok(Preceding::Atom);
            }
            (_, Dialect::Xsd | Dialect::XPath(_)) => return Err(self.fault(SyntaxRule::XmlCharacter)),
        };
        self.advance();
        self.parts.push(part);
        Ok(Preceding::Atom)
    }

    /// Adds a literal character outside a character class expression. With the flag `i` a character that has case-variants
    /// becomes a class of all of them.
    fn push_character(&mut self, character: char) {
        let variants = self.case_variants(character, character);
        if variants.is_empty() {
            self.parts.push(Part::Character(character));
            return;
        }
        let ranges = [(character, character)].into_iter().chain(variants);
        self.parts.push(Part::StartClass(Sign::Positive));
        for (first, last) in ranges {
            self.parts.push(Part::Range(first, last));
        }
        self.parts.push(Part::EndCharacterGroup);
        self.parts.push(Part::EndClass);
    }

    /// Adds the characters from `first` to `last` to the current character group, with their case-variants under the flag
    /// `i`.
    fn push_range(&mut self, first: char, last: char) {
        let variants = self.case_variants(first, last);
        self.parts.push(Part::Range(first, last));
        for (first, last) in variants {
            self.parts.push(Part::Range(first, last));
        }
    }

    /// The case-variants of the characters from `first` to `last` that lie outside this range. None without the flag `i`.
    fn case_variants(&mut self, first: char, last: char) -> Vec<(char, char)> {
        match self.dialect {
            Dialect::XPath(flags) if flags.case == Case::Insensitive && self.parts.reserve(case_variant::bytes_needed(first, last)) => {
                case_variant::variants(first, last)
            }
            Dialect::XPath(_) | Dialect::Xsd => Vec::new(),
        }
    }

    /// The next character, without reading it. Ignored whitespace in front of it is skipped.
    fn peek(&mut self) -> Option<char> {
        if self.whitespace == Whitespace::Ignored {
            self.rest = self.rest.as_str().trim_start_matches(WHITE_SPACE).chars();
        }
        self.rest.clone().next()
    }

    /// Reads the character that [`peek`](Parser::peek) has returned.
    fn advance(&mut self) {
        self.rest.next();
    }

    /// Reads this character, or reports that it is missing.
    fn expect(&mut self, character: char) -> Result<(), Fault> {
        if self.peek() != Some(character) {
            return Err(self.fault(SyntaxRule::Character(character)));
        }
        self.advance();
        Ok(())
    }

    /// The byte offset of the next character.
    fn position(&self) -> usize {
        self.length - self.rest.as_str().len()
    }

    /// A syntax error at the next character.
    fn fault(&self, rule: SyntaxRule) -> Fault {
        Fault {
            position: self.position(),
            rule,
        }
    }
}

/// The set of every character outside these ranges.
fn all_but(ranges: &'static [(char, char)]) -> Set {
    Set {
        members: Members::Ranges(ranges),
        sign: Sign::Negative,
    }
}
