//! Short texts as numbers, so that comparing two of them is one step.

use crate::kernel::padding::padded;

/// The longest text that has a number.
const LONGEST: usize = 15;

/// The number of a text of up to fifteen bytes, which no other text has. `None` for a longer one.
#[inline]
pub(crate) fn short_key(text: &[u8]) -> Option<u128> {
    if text.len() > LONGEST {
        return None;
    }
    let (first, second) = padded(text);
    // The last byte of the block is free for the length, which tells a text from the same one with zero bytes behind it.
    let length = (text.len() as u64) << 56;
    Some(u128::from(first) | u128::from(second | length) << 64)
}

#[cfg(test)]
mod tests {
    use crate::kernel::short_key::short_key;
    use alloc::collections::BTreeSet;

    #[test]
    fn each_short_text_has_a_number_of_its_own() {
        let mut keys = BTreeSet::new();
        let mut count = 0;
        for length in 0..=15 {
            for filler in [0, b'a', 0xFF] {
                for place in 0..=length {
                    let mut text = [filler; 16];
                    text[place] ^= u8::from(place < length);
                    keys.insert((short_key(&text[..length]).unwrap(), text[..length].to_vec()));
                    count += 1;
                }
            }
        }
        // The empty text came three times.
        assert_eq!(keys.len(), count - 2);
        assert_eq!(keys.iter().map(|(key, _)| key).collect::<BTreeSet<_>>().len(), keys.len());
        assert_eq!(short_key(&[b'a'; 16]), None);
    }
}
