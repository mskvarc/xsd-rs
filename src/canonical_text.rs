//! The writing of a canonical text, whole or in parts, and `Debug` by that text.

use alloc::{
    borrow::{Cow, ToOwned},
    string::{String, ToString},
};
use core::{
    fmt::{self, Write},
    str,
};

/// A short text of ASCII characters that is made without an allocation.
///
/// Nothing is reported when a character has no room. The length still counts it, and [`as_str`](AsciiText::as_str) fails.
pub(crate) struct AsciiText<const ROOM: usize> {
    /// The characters, with a `0` in each place behind them.
    pub(crate) characters: [u8; ROOM],
    /// The number of characters, those without room included.
    pub(crate) length: usize,
}

impl<const ROOM: usize> AsciiText<ROOM> {
    /// The text without any character.
    pub(crate) const EMPTY: AsciiText<ROOM> = AsciiText {
        characters: [b'0'; ROOM],
        length: 0,
    };

    /// Adds ASCII characters.
    #[inline]
    pub(crate) fn push(&mut self, characters: &[u8]) {
        let end = self.length + characters.len();
        if let Some(place) = self.characters.get_mut(self.length..end) {
            place.copy_from_slice(characters);
        }
        self.length = end;
    }

    /// The characters.
    ///
    /// # Errors
    ///
    /// Returns an error for a text with more characters than there is room for, and for one that is not UTF-8.
    pub(crate) fn as_str(&self) -> Result<&str, fmt::Error> {
        let text = self.characters.get(..self.length).ok_or(fmt::Error)?;
        str::from_utf8(text).map_err(|_| fmt::Error)
    }
}

impl<const ROOM: usize> Write for AsciiText<ROOM> {
    fn write_str(&mut self, part: &str) -> fmt::Result {
        self.push(part.as_bytes());
        Ok(())
    }
}

/// Writes a canonical text with the width and the fill of a format, as `str` does.
///
/// A precision has no effect. It would cut the text, and what is left is often the text of another value.
#[inline]
pub(crate) fn pad(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    match f.width() {
        None => f.write_str(text),
        Some(width) => pad_to(f, text, width),
    }
}

/// Writes a text with the fill of a format on the sides that its alignment names, up to `width` characters.
#[cold]
#[inline(never)]
fn pad_to(f: &mut fmt::Formatter<'_>, text: &str, width: usize) -> fmt::Result {
    let missing = width.saturating_sub(text.chars().count());
    let before = match f.align() {
        Some(fmt::Alignment::Right) => missing,
        Some(fmt::Alignment::Center) => missing / 2,
        Some(fmt::Alignment::Left) | None => 0,
    };
    let fill = f.fill();
    (0..before).try_for_each(|_| f.write_char(fill))?;
    f.write_str(text)?;
    (before..missing).try_for_each(|_| f.write_char(fill))
}

/// Writes the canonical text of a number, which starts with a `-` below zero.
///
/// A width, a fill, `+` and `0` in the format work as they do for the numbers of Rust.
#[inline]
pub(crate) fn write_number(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    // One call for the whole text makes one allocation of the right size in `to_string`.
    if f.width().is_none() && !f.sign_plus() {
        return f.write_str(text);
    }
    pad_number(f, text)
}

/// Writes the canonical text of a number as [`write_number`] does, for a format that asks for more than the text.
#[cold]
#[inline(never)]
fn pad_number(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    match text.strip_prefix('-') {
        Some(magnitude) => f.pad_integral(false, "", magnitude),
        None => f.pad_integral(true, "", text),
    }
}

/// Writes a canonical text that `write` gives in parts, as [`pad`] writes one in one piece.
///
/// Only a width needs the text in one piece, so without one the parts go to `f` one after the other.
pub(crate) fn write_in_parts(f: &mut fmt::Formatter<'_>, write: impl Fn(&mut dyn Write) -> fmt::Result) -> fmt::Result {
    if f.width().is_none() {
        return write(f);
    }
    let mut text = String::new();
    write(&mut text)?;
    pad(f, &text)
}

/// Appends the text of a value to another text.
pub(crate) fn append(value: &impl fmt::Display, text: &mut String) {
    let start = text.len();
    if write!(text, "{value}").is_err() {
        // No `Display` of the crate fails. What `to_string` does with one that fails is what the caller gets here too.
        text.truncate(start);
        text.push_str(&value.to_string());
    }
}

/// Writes the items of a list with one space between each two. A width and a fill apply to the whole.
pub(crate) fn write_items<T: fmt::Display>(f: &mut fmt::Formatter<'_>, items: &(impl Iterator<Item = T> + Clone)) -> fmt::Result {
    write_in_parts(f, |out| {
        items.clone().enumerate().try_for_each(|(index, item)| {
            let separator = if index == 0 { "" } else { " " };
            write!(out, "{separator}{item}")
        })
    })
}

/// The canonical representation of the value of a literal. It is the literal itself, borrowed, exactly when the literal is that
/// text.
pub(crate) fn canonical<'l>(literal: &'l str, value: &impl fmt::Display) -> Cow<'l, str> {
    let mut text = Rewritten::StartOf { literal, length: 0 };
    match (write!(text, "{value}"), text) {
        (Ok(()), Rewritten::StartOf { length, .. }) if length == literal.len() => Cow::Borrowed(literal),
        (Ok(()), Rewritten::StartOf { length, .. }) => Cow::Owned(literal.get(..length).unwrap_or(literal).to_owned()),
        (Ok(()), Rewritten::Other(text)) => Cow::Owned(text),
        // No `Display` of the crate fails. What `to_string` does with one that fails is what the caller gets here too.
        (Err(fmt::Error), _) => Cow::Owned(value.to_string()),
    }
}

/// A text that takes no memory as long as it is the start of a literal.
enum Rewritten<'l> {
    /// The start of the literal.
    StartOf {
        /// The whole literal.
        literal: &'l str,
        /// The number of bytes that the text has.
        length: usize,
    },
    /// A text that the literal does not start with.
    Other(String),
}

impl Write for Rewritten<'_> {
    fn write_str(&mut self, part: &str) -> fmt::Result {
        match self {
            Rewritten::Other(text) => text.push_str(part),
            Rewritten::StartOf { literal, length } => {
                let (start, rest) = literal.split_at_checked(*length).unwrap_or((literal, ""));
                if rest.starts_with(part) {
                    *length += part.len();
                } else {
                    let mut text = String::with_capacity(literal.len().max(start.len() + part.len()));
                    text.push_str(start);
                    text.push_str(part);
                    *self = Rewritten::Other(text);
                }
            }
        }
        Ok(())
    }
}

/// Writes `Debug` for each type as its name and the text of the value, as in `Date(2002-10-10)`.
///
/// A derive would show how the type holds the value.
macro_rules! debug_as_text {
    ($($type:ident),* $(,)?) => {
        $(
            impl core::fmt::Debug for $type {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    write!(f, "{}({self})", stringify!($type))
                }
            }
        )*
    };
}

pub(crate) use debug_as_text;

#[cfg(test)]
mod tests {
    use crate::canonical_text::{AsciiText, canonical};
    use alloc::borrow::Cow;
    use core::fmt::{self, Write};

    #[test]
    fn a_literal_is_borrowed_when_the_parts_of_the_text_make_it() {
        let parts = ["", "P", "1Y", "", "2\u{E9}M"];
        let value = fmt::from_fn(|f| parts.iter().try_for_each(|part| f.write_str(part)));
        let canonical_text = parts.concat();
        assert!(matches!(canonical(&canonical_text, &value), Cow::Borrowed(text) if text == canonical_text));
        for literal in [
            "",
            "P",
            "P1",
            "P1Y",
            "P1Y2",
            "P1Y2\u{E8}M",
            "P1Y2\u{E9}",
            "P1Y2\u{E9}M ",
            "PP1Y2\u{E9}M",
            "\u{E9}",
            "+P1Y2\u{E9}M",
        ] {
            assert!(matches!(canonical(literal, &value), Cow::Owned(text) if text == canonical_text), "{literal:?}");
        }
    }

    #[test]
    fn a_text_without_room_for_its_end_is_an_error() {
        let mut text = AsciiText::<6>::EMPTY;
        text.push(b"-14");
        assert_eq!(text.write_str(":00"), Ok(()));
        assert_eq!(text.as_str(), Ok("-14:00"));
        text.push(b"Z");
        assert_eq!(text.as_str(), Err(fmt::Error));
        text.push(b"");
        assert_eq!(text.as_str(), Err(fmt::Error));
    }
}
