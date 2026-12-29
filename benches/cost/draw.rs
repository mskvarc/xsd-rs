//! Choices that are the same in every run.

use crate::random::random;

/// A source of choices.
pub(crate) struct Draw(u64);

impl Draw {
    /// The source for the input with this name. A new input therefore leaves the literals of all others as they are.
    pub(crate) fn of(input: &str) -> Draw {
        Draw(
            input
                .bytes()
                .fold(0xCBF2_9CE4_8422_2325, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)),
        )
    }

    /// A number in `low..=high`.
    pub(crate) fn number(&mut self, low: u64, high: u64) -> u64 {
        low + random(&mut self.0) % (high - low).saturating_add(1)
    }

    /// True in `percent` of 100 cases.
    pub(crate) fn chance(&mut self, percent: u64) -> bool {
        self.number(1, 100) <= percent
    }

    /// An index below `bound`, which is above 0 and at most 65,536.
    pub(crate) fn index(&mut self, bound: usize) -> usize {
        let [low, high, ..] = random(&mut self.0).to_le_bytes();
        usize::from(u16::from_le_bytes([low, high])) % bound
    }

    /// One of `texts`, which has at least one.
    pub(crate) fn pick<'t>(&mut self, texts: &[&'t str]) -> &'t str {
        let index = self.index(texts.len());
        texts.get(index).copied().unwrap_or_default()
    }

    /// `length` characters of `alphabet`, which is ASCII.
    pub(crate) fn text(&mut self, alphabet: &str, length: u64) -> String {
        (0..length)
            .filter_map(|_| {
                let index = self.index(alphabet.len());
                alphabet.as_bytes().get(index).copied().map(char::from)
            })
            .collect()
    }

    /// Puts `items` in another order.
    pub(crate) fn shuffle<T>(&mut self, items: &mut [T]) {
        for last in (1..items.len()).rev() {
            items.swap(last, self.index(last + 1));
        }
    }
}
