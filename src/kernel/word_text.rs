//! Texts of ASCII characters that are made in words of eight.

use crate::kernel::ascii::{Room, Written, append_written};
use alloc::string::String;

/// A text of ASCII characters while it is written. It has at most `ROOM` characters, and at most `ROOM - 8` before its last word.
///
/// Nothing is reported when a word has no room, and the word is then left out.
pub(crate) struct WordText<'a, const ROOM: usize> {
    /// The place for the characters.
    room: Room<'a, ROOM>,
    /// The number of characters.
    length: usize,
}

impl<'a, const ROOM: usize> WordText<'a, ROOM> {
    /// The text that `write` makes of the empty one in this room, as its length.
    #[inline]
    fn write(room: Room<'a, ROOM>, write: impl FnOnce(&mut WordText<'a, ROOM>)) -> usize {
        let mut text = WordText { room, length: 0 };
        write(&mut text);
        text.length
    }

    /// Adds the first `count` characters of a word, whose lowest byte is the first one. A byte that is not ASCII loses its high
    /// bit.
    #[inline]
    pub(crate) fn push(&mut self, word: u64, count: usize) {
        self.room.put_word(self.length, word);
        self.length += count;
    }
}

/// The text that `write` makes of the empty one.
#[inline]
pub(crate) fn written<const ROOM: usize>(write: impl FnOnce(&mut WordText<'_, ROOM>)) -> Written<ROOM> {
    Written::new(|room| WordText::write(room, write))
}

/// Appends the text that `write` makes of the empty one. It is written where it belongs when the other text has the room.
#[inline]
pub(crate) fn append<const ROOM: usize>(text: &mut String, write: impl FnOnce(&mut WordText<'_, ROOM>)) {
    append_written(text, |room| WordText::write(room, write));
}

#[cfg(test)]
mod tests {
    use crate::kernel::word_text::{append, written};
    use alloc::string::String;

    #[test]
    fn a_text_is_made_of_the_first_characters_of_each_word() {
        assert_eq!(written::<16>(|_| {}).as_str(), "");
        let text = written::<16>(|text| {
            text.push(u64::from_le_bytes(*b"2002-10-"), 5);
            text.push(u64::from_le_bytes(*b"10......"), 2);
            text.push(0, 0);
        });
        assert_eq!(text.as_str(), "2002-10");
    }

    #[test]
    fn a_byte_outside_ascii_becomes_a_character_of_it() {
        let text = written::<16>(|text| text.push(u64::from_le_bytes([0xC1, 0x80, 0xFF, b'a', 0, 0, 0, 0]), 4));
        assert_eq!(text.as_str(), "A\0\x7Fa");
    }

    #[test]
    fn a_text_ends_where_its_room_does() {
        for count in [6, 7] {
            let text = written::<48>(|text| (0..count).for_each(|_| text.push(u64::from_le_bytes(*b"01234567"), 8)));
            assert_eq!(text.as_str(), "01234567".repeat(6));
        }
    }

    #[test]
    fn a_text_is_appended_with_room_and_without() {
        for capacity in 0..120 {
            let mut text = String::with_capacity(capacity);
            text.push('\u{E9}');
            for _ in 0..2 {
                append::<48>(&mut text, |text| {
                    text.push(u64::from_le_bytes(*b"2002-10-"), 8);
                    text.push(u64::from_le_bytes(*b"10Z....."), 3);
                });
            }
            assert_eq!(text, "\u{E9}2002-10-10Z2002-10-10Z");
        }
    }
}
