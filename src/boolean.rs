//! `xs:boolean`, whose values are those of `bool`.

use crate::{
    Context,
    Datatype,
    Error,
    XsdType,
    scan::fault::{Expected, Fault},
    xsd_type::sealed::{Internal, LexicalMapping},
};
use alloc::string::String;
use core::{cmp::Ordering, slice};

/// The lexical mapping has four literals, `booleanRep` (XSD 1.1 Part 2 section 3.3.2.2).
impl LexicalMapping for bool {
    #[inline]
    fn check(literal: &str, _: Internal) -> Result<(), Error> {
        if value_of(literal).is_some() { Ok(()) } else { Err(refusal(literal)) }
    }

    #[inline]
    fn read(literal: &str, _: &Context<'_>, _: Internal) -> Result<bool, Error> {
        value_of(literal).ok_or_else(|| refusal(literal))
    }

    #[inline]
    fn is_canonical(literal: &str, _: Internal) -> bool {
        matches!(literal, "true" | "false")
    }
}

/// The value of one of the four literals. `None` for another text.
///
/// A document writes digits or words and seldom both, so a branch tells the two apart. Which of the two digits or words it is comes
/// in any order, and no branch asks for that.
#[inline]
fn value_of(literal: &str) -> Option<bool> {
    const TRUE: u32 = u32::from_le_bytes(*b"true");
    /// The start of `false`, whose last letter is that of `true`.
    const FALSE: u32 = u32::from_le_bytes(*b"fals");
    let text = literal.as_bytes();
    if let [digit] = text {
        let value = digit ^ b'0';
        return (value <= 1).then_some(value == 1);
    }
    if !(4..=5).contains(&text.len()) {
        return None;
    }
    let is_true = text.len() == 4;
    let start = u32::from_le_bytes(*text.first_chunk()?);
    (start == if is_true { TRUE } else { FALSE } && *text.last()? == b'e').then_some(is_true)
}

/// The error for another literal. Its place is behind the longest start that the literal shares with one of the four.
#[cold]
#[inline(never)]
fn refusal(literal: &str) -> Error {
    // The first characters differ, so one literal alone can share a start.
    let word: &[u8] = match literal.as_bytes() {
        [b't', ..] => b"true",
        [b'f', ..] => b"false",
        [digit @ (b'0' | b'1'), ..] => slice::from_ref(digit),
        _ => b"",
    };
    let position = word.iter().zip(literal.as_bytes()).take_while(|(expected, found)| expected == found).count();
    let is_whole = !word.is_empty() && position == word.len();
    let reason = if is_whole { Expected::End } else { Expected::Boolean };
    Error::lexical(Datatype::Boolean, Fault { position, reason }.within(literal))
}

/// The literals are `true`, `false`, `1` and `0`. `xs:boolean` has no order, and `false < true` is an order of Rust.
impl XsdType for bool {
    const DATATYPE: Datatype = Datatype::Boolean;

    fn total_cmp(&self, other: &bool) -> Ordering {
        self.cmp(other)
    }

    fn append_to(&self, text: &mut String) {
        text.push_str(if *self { "true" } else { "false" });
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Datatype,
        Error,
        scan::fault::{Expected, Fault},
    };
    use alloc::string::String;

    #[test]
    fn the_four_literals_are_read() {
        let read = ["true", "1", "false", "0"].map(crate::parse::<bool>);
        assert_eq!(read, [Ok(true), Ok(true), Ok(false), Ok(false)]);
    }

    #[test]
    fn no_other_text_is_a_literal() {
        for literal in ["true", "false", "1", "0"] {
            for place in 0..literal.len() {
                for byte in 0..=0x7F_u8 {
                    let mut text = literal.as_bytes().to_vec();
                    text[place] = byte;
                    let text = String::from_utf8(text).unwrap();
                    let is_literal = ["true", "false", "1", "0"].contains(&text.as_str());
                    assert_eq!(crate::parse::<bool>(&text).is_ok(), is_literal, "{text:?}");
                }
            }
            // Longer texts that start and end as the literal does, some of them with a length that differs in its high bits alone.
            let (start, last) = literal.split_at(literal.len() - 1);
            for missing in (1..600).chain([(1 << 16) - literal.len(), 1 << 16, 1 << 24]) {
                let text = [start, &"\0".repeat(missing), last].concat();
                assert!(crate::parse::<bool>(&text).is_err(), "{} characters", text.len());
            }
        }
        for text in ["", "t", "e", "\0", "tru", "11", "00", "10", "truee", "fals", "falsee", "TRUE", "\u{E9}"] {
            assert!(crate::parse::<bool>(text).is_err(), "{text:?}");
        }
    }

    #[test]
    fn a_fault_is_where_no_literal_goes_on() {
        let cases = [
            ("", 0, Expected::Boolean),
            ("TRUE", 0, Expected::Boolean),
            (" 1", 0, Expected::WhiteSpace),
            ("tru", 3, Expected::Boolean),
            ("fale", 3, Expected::Boolean),
            ("true ", 4, Expected::WhiteSpace),
            ("falsey", 5, Expected::End),
            ("10", 1, Expected::End),
        ];
        for (literal, position, reason) in cases {
            let error = Error::lexical(Datatype::Boolean, Fault { position, reason });
            assert_eq!(crate::parse::<bool>(literal), Err(error), "{literal:?}");
        }
    }
}
