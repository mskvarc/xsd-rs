//! Blocks of ASCII characters that are made in registers.

use alloc::string::String;
use core::str;

/// The bits that a character of ASCII can have, in each of sixteen bytes.
const ASCII: u128 = u128::from_le_bytes([0x7F; 16]);

/// A block of `N` characters, all of them ASCII. A text is the start of one.
pub(super) struct Ascii<const N: usize>(
    /// The characters. Only the functions of this module write them.
    [u8; N],
);

impl Ascii<16> {
    /// The bytes of a number, the lowest one first. One that is not ASCII loses its high bit.
    #[inline]
    pub(super) fn of_block(characters: u128) -> Ascii<16> {
        Ascii((characters & ASCII).to_le_bytes())
    }
}

impl<const N: usize> Ascii<N> {
    /// The first `length` characters, or all of a shorter block.
    #[inline]
    #[expect(unsafe_code, reason = "the check of a text that is made here costs a third of making it")]
    pub(super) fn start(&self, length: usize) -> &str {
        // The bytes are cut and not the text, which would read a byte to see that a character starts there.
        let characters = self.0.get(..length).unwrap_or(&self.0);
        // SAFETY: the field is private to this module, and each function that fills it takes the high bit from every byte. So each
        // byte is one character of ASCII, and any part of them is UTF-8.
        unsafe { str::from_utf8_unchecked(characters) }
    }

    /// Appends the first `length` characters to a text.
    ///
    /// Where the text has room for the whole block, it is copied whole and cut behind. A copy of a size that the compiler knows is
    /// one or two instructions, and one of any size is a call that asks for the size with branches.
    #[inline]
    pub(super) fn append_start(&self, length: usize, text: &mut String) {
        let end = text.len() + length;
        if text.capacity() - text.len() >= N {
            text.push_str(self.start(N));
            text.truncate(end);
        } else {
            text.push_str(self.start(length));
        }
    }
}

/// The characters that are in a [`Room`] of `N` before a text is written over them.
const fn blank<const N: usize>() -> &'static str {
    match str::from_utf8(const { &[b'0'; N] }) {
        Ok(characters) => characters,
        Err(_) => "",
    }
}

/// A place for a text of at most `N` characters, which is written in parts that can overlap.
///
/// No part is read again. So a later one never waits for those before it, as a copy out of a block does that was written in
/// parts.
pub(super) struct Room<'a, const N: usize>(
    /// The characters, all of them ASCII before and after every write.
    &'a mut [u8; N],
);

impl<const N: usize> Room<'_, N> {
    /// Writes sixteen characters from `place` on, the first one in the lowest byte. A byte that is not ASCII loses its high bit.
    #[inline]
    pub(super) fn put_block(&mut self, place: usize, characters: u128) {
        self.put(place, (characters & ASCII).to_le_bytes());
    }

    /// Writes eight characters, as [`put_block`](Room::put_block) writes sixteen.
    #[inline]
    pub(super) fn put_word(&mut self, place: usize, characters: u64) {
        self.put(place, (characters & u64::from_le_bytes([0x7F; 8])).to_le_bytes());
    }

    /// Writes two characters, as [`put_block`](Room::put_block) writes sixteen.
    #[inline]
    pub(super) fn put_two(&mut self, place: usize, first: u8, second: u8) {
        self.put(place, [first & 0x7F, second & 0x7F]);
    }

    /// Writes characters of ASCII where there is room for all of them.
    #[inline]
    fn put<const COUNT: usize>(&mut self, place: usize, characters: [u8; COUNT]) {
        if let Some(room) = self.0.get_mut(place..).and_then(<[u8]>::first_chunk_mut) {
            *room = characters;
        }
    }
}

/// A text of at most `N` ASCII characters.
pub(crate) struct Written<const N: usize> {
    /// The characters with others behind them.
    characters: Ascii<N>,
    /// The number of characters.
    length: usize,
}

impl<const N: usize> Written<N> {
    /// The text that `write` puts into its room, and whose length it returns.
    #[inline]
    pub(super) fn new(write: impl FnOnce(Room<'_, N>) -> usize) -> Written<N> {
        let mut characters = [b'0'; N];
        let length = write(Room(&mut characters));
        Written {
            characters: Ascii(characters),
            length,
        }
    }

    /// The characters.
    #[inline]
    pub(crate) fn as_str(&self) -> &str {
        self.characters.start(self.length)
    }
}

/// Appends the text that `write` puts into its room, and whose length it returns.
#[inline]
pub(super) fn append_written<const N: usize>(text: &mut String, write: impl FnOnce(Room<'_, N>) -> usize) {
    const { assert!(blank::<N>().len() == N, "the room is that of the blank characters and no others") };
    let start = text.len();
    if text.capacity() - start < N {
        text.push_str(Written::new(write).as_str());
        return;
    }
    // In a block of its own, or the check of these characters runs with every call.
    text.push_str(const { blank::<N>() });
    // SAFETY: the last characters of the text are the ones of `blank`, and `Room` writes nothing but characters of ASCII over
    // them. So the text is UTF-8 when the reference ends.
    #[expect(unsafe_code, reason = "a text that is written apart is copied after a wait for its last part")]
    let characters = unsafe { text.as_bytes_mut() };
    let length = characters.last_chunk_mut().map_or(0, |room| write(Room(room)));
    text.truncate(start + length);
}

#[cfg(test)]
mod tests {
    use crate::kernel::ascii::{Ascii, Written, append_written};
    use alloc::string::String;

    #[test]
    fn a_byte_outside_ascii_becomes_a_character_of_it() {
        let all = u128::MAX;
        assert_eq!(Ascii::of_block(all).start(16), "\u{7F}".repeat(16));
        assert_eq!(Ascii::of_block(0xC1_80_62_61).start(4), "ab\0A");
    }

    #[test]
    fn a_text_is_the_start_of_a_block() {
        let block = Ascii::of_block(u128::from_le_bytes(*b"0123456789abcdef"));
        assert_eq!((block.start(0), block.start(3)), ("", "012"));
        assert_eq!(block.start(17), "0123456789abcdef");
    }

    #[test]
    fn the_start_of_a_block_is_appended_with_room_and_without() {
        let block = Ascii::of_block(u128::from_le_bytes(*b"0123456789abcdef"));
        for capacity in 0..60 {
            for length in 0..=16 {
                let mut text = String::with_capacity(capacity);
                text.push('\u{E9}');
                block.append_start(length, &mut text);
                block.append_start(length, &mut text);
                assert_eq!(text, ["\u{E9}", block.start(length), block.start(length)].concat());
            }
        }
    }

    #[test]
    fn a_text_is_written_in_parts_over_each_other() {
        let mut appended = String::from("\u{E9}");
        for capacity in [0, 100] {
            appended.reserve(capacity);
            append_written::<32>(&mut appended, |mut room| {
                room.put_block(1, u128::from_le_bytes(*b"0123456789abcdef"));
                room.put_two(0, b'x', b'y');
                room.put_word(9, u64::from_le_bytes([0xFF, 0x80, 0xC1, b'z', 0, 0, 0, 0]));
                13
            });
        }
        assert_eq!(appended, "\u{E9}xy1234567\u{7F}\0Azxy1234567\u{7F}\0Az");
    }

    #[test]
    fn a_part_without_room_is_not_written() {
        let text = Written::<32>::new(|mut room| {
            room.put_block(17, u128::MAX);
            room.put_word(25, u64::MAX);
            room.put_two(31, b'x', b'x');
            room.put_two(usize::MAX, b'x', b'x');
            33
        });
        assert_eq!(text.as_str(), "0".repeat(32));
    }
}
