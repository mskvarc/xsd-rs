//! `xs:string`, `xs:normalizedString` and `xs:token`.

use crate::{
    kernel::byte_class::ByteClass,
    scan::fault::{Expected, Fault},
    text_value::text_type,
    xml_chars::{self, LAST_OF_PLANE, NO_CONTROLS, NoControls, TextKind},
    xsd_type::total_cmp,
};
use alloc::string::String;

/// A value of `xs:string`, a string of the characters that XML 1.0 allows (XSD 1.1 Part 2 section 3.3.1).
///
/// A `String` can hold characters that XML forbids, such as U+0000, so the conversion checks them.
///
/// ```
/// use xsd_rs::text::XmlString;
///
/// let title: XmlString = xsd_rs::parse("  Moby\nDick ")?;
/// assert_eq!(title, "  Moby\nDick ");
/// assert!(title.starts_with(' '));
///
/// let rejected = XmlString::try_from(String::from("\u{0}")).unwrap_err();
/// assert_eq!(rejected.into_input(), "\u{0}");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
///
/// You can call the methods of `str` on this type and on every other type that holds a text. `cmp` orders by code
/// point, which isn't an order of XSD. `len` counts bytes, and the length that the facets mean is `chars().count()`.
#[doc(alias("String", "str"))]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct XmlString(String);

/// A value of `xs:normalizedString`, a string without a tab, a line feed or a carriage return (XSD 1.1 Part 2 section
/// 3.4.1).
///
/// ```
/// use xsd_rs::{Datatype, text::NormalizedString};
///
/// let line: NormalizedString = xsd_rs::parse(" two  spaces ")?;
/// assert_eq!(line, " two  spaces ");
/// assert!(xsd_rs::parse::<NormalizedString>("a\tb").is_err());
/// assert_eq!(
///     Datatype::NormalizedString.normalize_white_space("a\tb"),
///     "a b"
/// );
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct NormalizedString(String);

/// A value of `xs:token`, a string with single spaces between its words and none at either end (XSD 1.1 Part 2 section
/// 3.4.2).
///
/// The empty string is a valid token.
///
/// ```
/// use xsd_rs::{Datatype, text::Token};
///
/// let city: Token = xsd_rs::parse("New York")?;
/// assert_eq!(city.split(' ').count(), 2);
///
/// let attribute = " New\n  York ";
/// assert!(Token::try_from(attribute).is_err());
/// assert_eq!(
///     Token::try_from(Datatype::Token.normalize_white_space(attribute))?,
///     city
/// );
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Token(String);

/// A text without a tab, a line feed and a carriage return (XSD 1.1 Part 2 section 3.4.1).
struct NoLineBreaks;

impl TextKind for NoLineBreaks {
    type Usual = NoControls;
    type Most = NoControlsAtAll;

    fn check(_: &str, position: usize, character: char) -> Result<(), Fault> {
        match character {
            '\t' | '\n' | '\r' => Err(Fault {
                position,
                reason: Expected::LineBreak,
            }),
            other => xml_chars::character(position, other),
        }
    }
}

/// Everything but the control characters of ASCII, with a look at the last characters of the plane.
struct NoControlsAtAll;

impl ByteClass for NoControlsAtAll {
    const RANGES: &'static [(u8, u8)] = &[(b' ', 0xFF)];
    const PAIRS: &'static [(u8, (u8, u8))] = &[LAST_OF_PLANE];
}

/// Words with a single space between each two (XSD 1.1 Part 2 section 3.4.2).
struct Words;

impl TextKind for Words {
    type Usual = UsualWords;
    type Most = MostWords;

    fn check(text: &str, position: usize, character: char) -> Result<(), Fault> {
        if character == ' ' && text.split_at(position).0.ends_with(' ') {
            Err(no_word(position))
        } else {
            NoLineBreaks::check(text, position, character)
        }
    }
}

/// The class [`NoControls`] without two spaces in a row.
struct UsualWords;

impl ByteClass for UsualWords {
    const RANGES: &'static [(u8, u8)] = NO_CONTROLS;
    const PAIRS: &'static [(u8, (u8, u8))] = &[(b' ', (b' ', b' '))];
}

/// The class [`NoControlsAtAll`] without two spaces in a row.
struct MostWords;

impl ByteClass for MostWords {
    const RANGES: &'static [(u8, u8)] = NoControlsAtAll::RANGES;
    const PAIRS: &'static [(u8, (u8, u8))] = &[(b' ', (b' ', b' ')), LAST_OF_PLANE];
}

/// Checks a `normalizedString`, a string without a tab, a line feed and a carriage return.
#[inline]
fn normalized_string(literal: &str) -> Result<(), Fault> {
    xml_chars::characters::<NoLineBreaks>(literal)
}

/// Checks a `token`, a `normalizedString` whose spaces stand alone and between two words.
#[inline]
fn token(literal: &str) -> Result<(), Fault> {
    if literal.starts_with(' ') {
        return Err(no_word(0));
    }
    xml_chars::characters::<Words>(literal)?;
    if literal.ends_with(' ') { Err(no_word(literal.len())) } else { Ok(()) }
}

/// The fault of a place where a word has to start.
#[cold]
fn no_word(position: usize) -> Fault {
    Fault {
        position,
        reason: Expected::Word,
    }
}

text_type! {
    XmlString as String, xml_chars::string, from [], into [];
    NormalizedString as NormalizedString, normalized_string, from [XmlString], into [XmlString];
    Token as Token, token, from [XmlString, NormalizedString], into [NormalizedString, XmlString];
}

total_cmp! {
    text::XmlString: "pear", "apple";
    text::NormalizedString: "pear", "apple";
    text::Token: "pear", "apple";
}

#[cfg(test)]
mod tests;
