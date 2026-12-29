//! The lexer, which splits the text of an expression into tokens (XPath 2.0 appendix A.2).
//!
//! The keywords of XPath are not reserved, so the lexer returns them as names. The parser knows whether it expects an operand
//! or an operator, which tells the operator `div` from an element with the name `div`.

use crate::{
    xml_chars::{self, WHITE_SPACE, is_name_start_char, names},
    xpath::fault::{Fault, StaticRule},
};
#[cfg(test)]
use core::cell::Cell;

/// A terminal symbol of the grammar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Token<'e> {
    /// An `IntegerLiteral`.
    Integer(&'e str),
    /// A `DecimalLiteral`.
    Decimal(&'e str),
    /// A `DoubleLiteral`.
    Double(&'e str),
    /// A `StringLiteral`.
    Text {
        /// The text between the quotation marks. A doubled quotation mark in it stands for a single one.
        content: &'e str,
        /// The quotation mark around the text.
        quote: char,
    },
    /// An `NCName`, or a keyword.
    Name(&'e str),
    /// A `QName` with its prefix and its local part.
    PrefixedName(&'e str, &'e str),
    /// The wildcard `prefix:*`.
    AnyLocalName(&'e str),
    /// The wildcard `*:name`.
    AnyNamespace(&'e str),
    /// A symbol such as `(` or `<=`.
    Symbol(Symbol),
    /// The end of the text.
    End,
    /// An error in place of a token, such as a comment that is not closed.
    Faulty(Fault),
}

/// Declares the enum of the symbols together with their characters. A symbol has to come before every shorter symbol that it
/// starts with, because the first match wins.
macro_rules! symbols {
    ($($symbol:ident $text:literal,)*) => {
        /// A terminal symbol that is made of punctuation.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) enum Symbol {
            $(
                #[doc = concat!("`", $text, "`")]
                $symbol,
            )*
        }

        impl Symbol {
            /// All symbols, in the order in which the lexer tries them.
            const ALL: &'static [Symbol] = &[$(Symbol::$symbol,)*];

            /// The characters of the symbol.
            pub(super) const fn text(self) -> &'static str {
                match self {
                    $(Symbol::$symbol => $text,)*
                }
            }
        }
    };
}

symbols! {
    TwoColons "::",
    TwoDots "..",
    TwoSlashes "//",
    NotEqual "!=",
    LessOrEqual "<=",
    Precedes "<<",
    GreaterOrEqual ">=",
    Follows ">>",
    LeftParenthesis "(",
    RightParenthesis ")",
    LeftBracket "[",
    RightBracket "]",
    Comma ",",
    Dollar "$",
    At "@",
    Dot ".",
    Slash "/",
    Question "?",
    Star "*",
    Plus "+",
    Minus "-",
    Bar "|",
    Equal "=",
    Less "<",
    Greater ">",
}

#[cfg(test)]
std::thread_local! {
    /// The number of bytes that the lexers of this thread have read, including those of a lookahead.
    pub(super) static BYTES_READ: Cell<usize> = const { Cell::new(0) };
}

/// A lexer at a position of an expression. The parser copies it to look ahead.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lexer<'e> {
    /// The byte offset at which `rest` starts.
    position: usize,
    /// The text that has not been read yet.
    rest: &'e str,
}

impl<'e> Lexer<'e> {
    /// A lexer at the start of an expression.
    pub(super) fn new(expression: &'e str) -> Lexer<'e> {
        Lexer { position: 0, rest: expression }
    }

    /// Skips whitespace and comments, reads the next token and returns it with its byte offset. The parser stops at a faulty
    /// token, so nothing after it is read.
    pub(super) fn next(&mut self) -> (usize, Token<'e>) {
        if let Err(fault) = self.skip_ignorable() {
            return (fault.position, Token::Faulty(fault));
        }
        let start = self.position;
        let token = match self.rest.chars().next() {
            None => Ok(Token::End),
            Some('"' | '\'') => self.string_literal(),
            Some('0'..='9') => self.numeric_literal(),
            Some('.') if self.rest.as_bytes().get(1).is_some_and(u8::is_ascii_digit) => self.numeric_literal(),
            Some(first) if is_name_start_char(first) && first != ':' => Ok(self.name()),
            Some(_) => self.symbol(),
        };
        (start, token.unwrap_or_else(Token::Faulty))
    }

    /// Skips whitespace and comments (section A.2.4.1).
    fn skip_ignorable(&mut self) -> Result<(), Fault> {
        loop {
            self.take(self.rest.len() - self.rest.trim_start_matches(WHITE_SPACE).len());
            if !self.rest.starts_with("(:") {
                return Ok(());
            }
            self.comment()?;
        }
    }

    /// Skips a `Comment` (production 77), which can contain other comments.
    fn comment(&mut self) -> Result<(), Fault> {
        let mut depth = 0_usize;
        loop {
            if self.rest.starts_with("(:") {
                depth += 1;
                self.take(2);
            } else if self.rest.starts_with(":)") {
                depth -= 1;
                self.take(2);
            } else {
                // A colon or a parenthesis that starts no mark is skipped alone, because a mark can start right after it.
                let mut characters = self.rest.chars();
                let next = characters.next().ok_or(self.fault(StaticRule::Comment))?;
                let more = characters.as_str().find([':', '(']).unwrap_or(characters.as_str().len());
                self.checked_text(next.len_utf8() + more)?;
            }
            if depth == 0 {
                return Ok(());
            }
        }
    }

    /// Reads a `StringLiteral` (production 74).
    fn string_literal(&mut self) -> Result<Token<'e>, Fault> {
        let quote = self.take(1);
        let mut end = 0;
        loop {
            let rest = self.rest.split_at(end).1;
            end += rest.find(quote).ok_or(Fault {
                position: self.position + self.rest.len(),
                rule: StaticRule::StringLiteral,
            })?;
            // A doubled quotation mark does not end the literal.
            if self.rest.split_at(end + 1).1.starts_with(quote) {
                end += 2;
            } else {
                break;
            }
        }
        let content = self.checked_text(end)?;
        self.take(1);
        Ok(Token::Text {
            content,
            quote: if quote == "'" { '\'' } else { '"' },
        })
    }

    /// Reads a numeric literal (productions 71 to 73).
    fn numeric_literal(&mut self) -> Result<Token<'e>, Fault> {
        let bytes = self.rest.as_bytes();
        let digits_from = |start: usize| {
            let digits = bytes.iter().skip(start).take_while(|byte| byte.is_ascii_digit());
            start + digits.count()
        };
        let integer = digits_from(0);
        let has_point = bytes.get(integer) == Some(&b'.');
        let number = if has_point { digits_from(integer + 1) } else { integer };
        let exponent = if matches!(bytes.get(number), Some(b'e' | b'E')) {
            let sign = usize::from(matches!(bytes.get(number + 1), Some(b'+' | b'-')));
            Some(digits_from(number + 1 + sign)).filter(|end| *end > number + 1 + sign)
        } else {
            None
        };
        let literal = self.take(exponent.unwrap_or(number));
        // A name or another point directly after the number is an error, because a reader could take it for a part of the
        // number.
        if self.rest.starts_with(|next: char| next == '.' || next != ':' && is_name_start_char(next)) {
            return Err(self.fault(StaticRule::NumberEnd));
        }
        Ok(match (exponent, has_point) {
            (Some(_), _) => Token::Double(literal),
            (None, true) => Token::Decimal(literal),
            (None, false) => Token::Integer(literal),
        })
    }

    /// Reads a name, a name with a prefix, or the wildcard `prefix:*`. The grammar allows no whitespace inside them.
    fn name(&mut self) -> Token<'e> {
        let first = self.take(leading_name(self.rest));
        match self.rest.strip_prefix(':') {
            Some(after) if after.starts_with('*') => {
                self.take(2);
                Token::AnyLocalName(first)
            }
            Some(after) if leading_name(after) > 0 => {
                self.take(1);
                Token::PrefixedName(first, self.take(leading_name(after)))
            }
            Some(_) | None => Token::Name(first),
        }
    }

    /// Reads a symbol, or the wildcard `*:name`.
    fn symbol(&mut self) -> Result<Token<'e>, Fault> {
        if let Some(local_part) = self.rest.strip_prefix("*:").filter(|after| leading_name(after) > 0) {
            self.take(2);
            return Ok(Token::AnyNamespace(self.take(leading_name(local_part))));
        }
        let symbol = Symbol::ALL.iter().find(|symbol| self.rest.starts_with(symbol.text()));
        let symbol = symbol.ok_or(self.fault(StaticRule::Token))?;
        self.take(symbol.text().len());
        Ok(Token::Symbol(*symbol))
    }

    /// Reads this many bytes, and reports the first character that XML does not allow.
    fn checked_text(&mut self, length: usize) -> Result<&'e str, Fault> {
        let start = self.position;
        let text = self.take(length);
        xml_chars::string(text).map(|()| text).map_err(|fault| Fault {
            position: start + fault.position,
            rule: StaticRule::XmlCharacter,
        })
    }

    /// Reads this many bytes and returns them. They have to end at a character boundary.
    fn take(&mut self, length: usize) -> &'e str {
        #[cfg(test)]
        BYTES_READ.set(BYTES_READ.get() + length);
        let (text, rest) = self.rest.split_at(length);
        self.position += length;
        self.rest = rest;
        text
    }

    /// An error at the next character.
    fn fault(&self, rule: StaticRule) -> Fault {
        Fault { position: self.position, rule }
    }
}

/// The length of the longest `NCName` at the start of a text, or 0.
fn leading_name(text: &str) -> usize {
    match names::nc_name(text) {
        Ok(()) => text.len(),
        Err(fault) => fault.position,
    }
}
