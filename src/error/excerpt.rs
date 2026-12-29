//! The texts of a definition inside a message, which stays short however long they are.

use core::fmt::{self, Write};

/// The most characters that a message takes from one text, or from several together.
const LONGEST: usize = 100;

/// The start of a text, up to [`LONGEST`] characters, and a `…` behind it when that is not all.
///
/// A line break or another control character is written as an escape such as `\n`, so a message stays one line.
pub(super) struct Excerpt<T>(pub(super) T);

/// The same between backticks. The `…` stands behind them, because it is not a part of the text.
pub(super) struct Quoted<T>(pub(super) T);

/// Several texts between backticks, as in "`S`, `M` and `L`".
pub(super) struct Listed<I>(pub(super) I);

/// The writer that ends a text where a message has no room left for it.
struct Room<'a, W> {
    /// Where the text goes.
    out: &'a mut W,
    /// The number of characters that still fit.
    left: usize,
}

/// A writer that keeps nothing, for a text whose length alone is asked for.
struct Nowhere;

/// Whether the texts are short enough together for all of them to stand in a message. Each counts one character more, so that
/// the number of empty ones has an end too.
pub(super) fn are_short<T: fmt::Display>(mut texts: impl Iterator<Item = T>) -> bool {
    let mut room = Room {
        out: &mut Nowhere,
        left: LONGEST,
    };
    texts.all(|text| write!(room, "{text} ").is_ok())
}

/// Writes the start of a text, and returns what stands behind it, which is empty for a whole text.
fn write_start(text: &impl fmt::Display, f: &mut fmt::Formatter<'_>) -> Result<&'static str, fmt::Error> {
    let mut room = Room { out: f, left: LONGEST };
    match write!(room, "{text}") {
        Ok(()) => Ok(""),
        // The writer has refused a character, because there was no room for it.
        Err(fmt::Error) if room.left == 0 => Ok("…"),
        Err(error) => Err(error),
    }
}

impl<W: Write> Write for Room<'_, W> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        text.chars().try_for_each(|character| {
            self.left = self.left.checked_sub(1).ok_or(fmt::Error)?;
            if character.is_control() {
                write!(self.out, "{}", character.escape_default())
            } else {
                self.out.write_char(character)
            }
        })
    }
}

impl Write for Nowhere {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        Ok(())
    }
}

impl<T: fmt::Display> fmt::Display for Excerpt<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = write_start(&self.0, f)?;
        f.write_str(mark)
    }
}

impl<T: fmt::Display> fmt::Display for Quoted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("`")?;
        let mark = write_start(&self.0, f)?;
        write!(f, "`{mark}")
    }
}

impl<T: fmt::Display, I: Iterator<Item = T> + Clone> fmt::Display for Listed<I> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut texts = self.0.clone();
        let mut separator = "";
        while let Some(text) = texts.next() {
            write!(f, "{separator}{}", Quoted(text))?;
            separator = if texts.clone().nth(1).is_some() { ", " } else { " and " };
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::error::excerpt::{Excerpt, LONGEST, Listed, Quoted, are_short};
    use alloc::{format, string::ToString};
    use core::fmt::{self, Write};

    /// A writer with room for so many bytes, which refuses a text that needs more.
    struct Bytes(usize);

    impl Write for Bytes {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            self.0 = self.0.checked_sub(text.len()).ok_or(fmt::Error)?;
            Ok(())
        }
    }

    #[test]
    fn a_long_text_is_cut_and_the_mark_shows_it() {
        let whole = "é".repeat(LONGEST);
        assert_eq!(Excerpt(&whole).to_string(), whole);
        assert_eq!(Quoted(&whole).to_string(), format!("`{whole}`"));
        let long = format!("{whole}x");
        assert_eq!(Excerpt(&long).to_string(), format!("{whole}…"));
        assert_eq!(Quoted(&long).to_string(), format!("`{whole}`…"));
    }

    #[test]
    fn a_text_that_the_writer_refuses_is_an_error_and_not_cut() {
        // The character needs four bytes, and the mark would need three.
        assert!(write!(Bytes(3), "{}", Excerpt("\u{10ffff}")).is_err());
        assert!(write!(Bytes(4), "{}", Excerpt("\u{10ffff}")).is_ok());
    }

    #[test]
    fn a_control_character_does_not_break_the_line() {
        assert_eq!(Quoted("a\n\tb\u{0}").to_string(), r"`a\n\tb\u{0}`");
    }

    #[test]
    fn several_texts_are_a_list() {
        for (texts, expected) in [
            (&["S"][..], "`S`"),
            (&["S", "M"][..], "`S` and `M`"),
            (&["S", "M", "L"][..], "`S`, `M` and `L`"),
        ] {
            assert_eq!(Listed(texts.iter()).to_string(), expected);
        }
    }

    #[test]
    fn texts_are_short_together() {
        assert!(are_short(["a".repeat(49), "a".repeat(49)].iter()));
        assert!(!are_short(["a".repeat(49), "a".repeat(50)].iter()));
        assert!(!are_short([""; LONGEST + 1].iter()));
    }
}
