//! How often a byte stands in a text.

/// The number of times that `wanted` stands in the text.
///
/// It is plain Rust for every target. A sum in one byte lets the compiler add many of them at once.
pub(crate) fn byte_count(text: &[u8], wanted: u8) -> usize {
    let count = |part: &[u8]| part.iter().fold(0_u8, |sum, byte| sum + u8::from(*byte == wanted));
    text.chunks(255).map(|part| usize::from(count(part))).sum()
}

#[cfg(test)]
mod tests {
    use crate::kernel::byte_count::byte_count;

    #[test]
    fn a_long_text_has_more_of_a_byte_than_a_byte_can_count() {
        for count in [0, 1, 254, 255, 256, 1000] {
            assert_eq!(byte_count(&b" ".repeat(count), b' '), count);
            assert_eq!(byte_count(&b"a ".repeat(count), b' '), count);
        }
    }
}
